use std::collections::HashMap;

use regex::Regex;

use crate::error::LeakguardError;

const GENERIC_ENTROPY_THRESHOLD: f64 = 3.5;

#[derive(Debug)]
pub struct Rule {
    pub name: &'static str,
    regex: Regex,
    capture_group: usize,
    pub check_entropy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMatch {
    pub rule_name: &'static str,
    pub masked_value: String,
}

#[derive(Debug)]
pub struct RuleSet {
    rules: Vec<Rule>,
}

impl RuleSet {
    /// Compile built-in detection rules.
    pub fn new() -> Result<Self, LeakguardError> {
        let rules = vec![
            Rule {
                name: "aws-access-key",
                regex: Regex::new(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b")?,
                capture_group: 0,
                check_entropy: false,
            },
            Rule {
                name: "github-token",
                regex: Regex::new(
                    r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{36,}\b|\bgithub_pat_[A-Za-z0-9_]{22,}\b",
                )?,
                capture_group: 0,
                check_entropy: false,
            },
            Rule {
                name: "private-key-block",
                regex: Regex::new(r"-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----")?,
                capture_group: 0,
                check_entropy: false,
            },
            Rule {
                name: "generic-secret-assignment",
                regex: Regex::new(
                    r#"(?i)\b(?:password|passwd|pwd|api_?key|apikey|secret_?key|access_?token|auth_?token|secret|token)\b\s*[:=]\s*["']([^"'\s]{8,})["']"#,
                )?,
                capture_group: 1,
                check_entropy: true,
            },
        ];

        Ok(Self { rules })
    }

    /// Check one line for secrets.
    pub fn check_line(&self, line: &str) -> Vec<RuleMatch> {
        let mut matches = Vec::new();
        for rule in &self.rules {
            for caps in rule.regex.captures_iter(line) {
                if let Some(m) = caps.get(rule.capture_group) {
                    let raw = m.as_str();
                    if rule.check_entropy && shannon_entropy(raw) < GENERIC_ENTROPY_THRESHOLD {
                        continue;
                    }
                    matches.push(RuleMatch {
                        rule_name: rule.name,
                        masked_value: mask_secret(raw),
                    });
                }
            }
        }
        matches
    }
}

/// Calculate Shannon entropy bits.
pub fn shannon_entropy(input: &str) -> f64 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut total = 0usize;
    for ch in input.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }

    if total == 0 {
        return 0.0;
    }

    let total_f = total as f64;
    counts.values().fold(0.0, |acc, &count| {
        let p = count as f64 / total_f;
        acc - p * p.log2()
    })
}

/// Mask secret for display.
pub fn mask_secret(secret: &str) -> String {
    let char_count = secret.chars().count();
    if char_count <= 8 {
        return "[REDACTED]".to_string();
    }

    let prefix: String = secret.chars().take(4).collect();
    let suffix_rev: Vec<char> = secret.chars().rev().take(4).collect();
    let suffix: String = suffix_rev.into_iter().rev().collect();
    format!("{prefix}****{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_aws_access_key_and_masks_it() {
        let rules = RuleSet::new().expect("built-in rules should compile");
        let fake_key = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let line = format!("AWS_ACCESS_KEY_ID={fake_key}");

        let hits = rules.check_line(&line);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule_name, "aws-access-key");
        assert_eq!(hits[0].masked_value, "AKIA****MPLE");
        assert!(!hits[0].masked_value.contains(&fake_key));
    }

    #[test]
    fn detects_github_token_and_masks_it() {
        let rules = RuleSet::new().expect("built-in rules should compile");
        let fake_tok = ["ghp_", "aBcDeFgHiJkLmNoPqRsTuVwXyZ0123456789"].concat();
        let line = format!("token = \"{fake_tok}\"");

        let hits = rules.check_line(&line);
        assert!(hits.iter().any(|h| h.rule_name == "github-token"));
        for hit in hits {
            assert!(!hit.masked_value.contains(&fake_tok));
        }
    }

    #[test]
    fn detects_private_key_header() {
        let rules = RuleSet::new().expect("built-in rules should compile");
        let header = ["-----BEGIN ", "RSA PRIVATE KEY-----"].concat();

        let hits = rules.check_line(&header);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule_name, "private-key-block");
    }

    #[test]
    fn detects_generic_assignment() {
        let rules = RuleSet::new().expect("built-in rules should compile");
        let fake_val = ["x9K2mP", "8vLqR4zT1wY7nB"].concat();
        let line = format!("api_key = \"{fake_val}\"");

        let hits = rules.check_line(&line);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule_name, "generic-secret-assignment");
        assert_eq!(hits[0].masked_value, "x9K2****Y7nB");
    }

    #[test]
    fn masks_short_secrets_completely() {
        assert_eq!(mask_secret("12345678"), "[REDACTED]");
        assert_eq!(mask_secret("abc"), "[REDACTED]");
    }

    #[test]
    fn skips_low_entropy_generic_placeholders() {
        let rules = RuleSet::new().expect("built-in rules should compile");
        assert!(rules.check_line("password = \"changeme\"").is_empty());
        assert!(rules.check_line("api_key = \"12345678\"").is_empty());
        assert!(rules.check_line("secret = \"aaaaaaaaaa\"").is_empty());
    }

    #[test]
    fn shannon_entropy_orders_random_above_placeholder() {
        let low = shannon_entropy("changeme");
        let high = shannon_entropy(&["x9K2mP", "8vLqR4zT1wY7nB"].concat());
        assert!(low < GENERIC_ENTROPY_THRESHOLD);
        assert!(high >= GENERIC_ENTROPY_THRESHOLD);
    }
}
