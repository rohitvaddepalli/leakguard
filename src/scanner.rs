use std::fs;
use std::path::Path;

use ignore::WalkBuilder;

use crate::error::LeakguardError;
use crate::git;
use crate::ignore::IgnoreMatcher;
use crate::rules::RuleSet;

const BINARY_SNIFF_LEN: usize = 8192;
const ALLOW_MARKER: &str = "leakguard:allow";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub rule_name: &'static str,
    pub masked_value: String,
}

/// Detect binary file content.
pub fn is_binary(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(BINARY_SNIFF_LEN);
    bytes[..sample_len].contains(&0)
}

/// Scan bytes for secrets.
pub fn scan_bytes(path: &str, bytes: &[u8], rules: &RuleSet) -> Vec<Finding> {
    if is_binary(bytes) {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(bytes);
    let mut findings = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        if line.contains(ALLOW_MARKER) {
            continue;
        }
        for m in rules.check_line(line) {
            findings.push(Finding {
                path: path.to_string(),
                line: idx + 1,
                rule_name: m.rule_name,
                masked_value: m.masked_value,
            });
        }
    }

    findings
}

/// Scan staged Git files.
pub fn scan_staged(rules: &RuleSet) -> Result<Vec<Finding>, LeakguardError> {
    let root = git::repo_root()?;
    let matcher = IgnoreMatcher::from_dir(&root)?;
    let paths = git::staged_files(&root)?;
    let mut findings = Vec::new();

    for rel_path in paths {
        if matcher.is_ignored(&root.join(&rel_path), false) {
            continue;
        }
        let bytes = git::read_staged_blob(&root, &rel_path)?;
        findings.extend(scan_bytes(&rel_path, &bytes, rules));
    }

    Ok(findings)
}

/// Scan file or directory.
pub fn scan_path(target: &Path, rules: &RuleSet) -> Result<Vec<Finding>, LeakguardError> {
    if !target.exists() {
        return Err(LeakguardError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("path not found: {}", target.display()),
        )));
    }

    if target.is_file() {
        let bytes = fs::read(target)?;
        let display_path = target.to_string_lossy().into_owned();
        return Ok(scan_bytes(&display_path, &bytes, rules));
    }

    let matcher = IgnoreMatcher::from_dir(target)?;
    let mut findings = Vec::new();
    let walker = WalkBuilder::new(target).hidden(false).build();
    for entry in walker {
        let entry = entry.map_err(|err| LeakguardError::Ignore(err.to_string()))?;
        let path = entry.path();
        if path.components().any(|c| c.as_os_str() == ".git") {
            continue;
        }
        let is_dir = entry.file_type().is_some_and(|ft| ft.is_dir());
        if matcher.is_ignored(path, is_dir) {
            continue;
        }
        if entry.file_type().is_some_and(|ft| ft.is_file()) {
            let bytes = fs::read(path)?;
            let display_path = path
                .strip_prefix(target)
                .unwrap_or(path)
                .to_string_lossy()
                .into_owned();
            findings.extend(scan_bytes(&display_path, &bytes, rules));
        }
    }

    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_binary_buffers() {
        let rules = RuleSet::new().expect("rules compile");
        let fake_key = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let mut bytes = vec![0u8, 1u8, 2u8];
        bytes.extend_from_slice(fake_key.as_bytes());

        assert!(scan_bytes("image.png", &bytes, &rules).is_empty());
    }

    #[test]
    fn scans_lines_and_reports_1_indexed_line_numbers() {
        let rules = RuleSet::new().expect("rules compile");
        let fake_key = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let content = format!("line 1\nkey = {fake_key}\nline 3\n");

        let findings = scan_bytes("config with spaces.env", content.as_bytes(), &rules);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "config with spaces.env");
        assert_eq!(findings[0].line, 2);
        assert_eq!(findings[0].rule_name, "aws-access-key");
    }

    #[test]
    fn respects_inline_leakguard_allow_comment() {
        let rules = RuleSet::new().expect("rules compile");
        let fake_key = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let content =
            format!("allowed = \"{fake_key}\" # leakguard:allow\nblocked = \"{fake_key}\"\n");

        let findings = scan_bytes("app.py", content.as_bytes(), &rules);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].line, 2);
    }
}
