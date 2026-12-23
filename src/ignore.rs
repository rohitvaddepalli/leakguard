use std::path::Path;

use ignore::gitignore::{Gitignore, GitignoreBuilder};

use crate::error::LeakguardError;

pub const IGNORE_FILE_NAME: &str = ".leakguardignore";

#[derive(Debug)]
pub struct IgnoreMatcher {
    matcher: Gitignore,
}

impl IgnoreMatcher {
    /// Load `.leakguardignore` if present.
    pub fn from_dir(root: &Path) -> Result<Self, LeakguardError> {
        let ignore_path = root.join(IGNORE_FILE_NAME);
        if !ignore_path.exists() {
            return Ok(Self {
                matcher: Gitignore::empty(),
            });
        }

        let mut builder = GitignoreBuilder::new(root);
        if let Some(err) = builder.add(&ignore_path) {
            return Err(LeakguardError::Ignore(format!(
                "failed to read {}: {err}",
                ignore_path.display()
            )));
        }

        let matcher = builder
            .build()
            .map_err(|err| LeakguardError::Ignore(format!("invalid {IGNORE_FILE_NAME}: {err}")))?;

        Ok(Self { matcher })
    }

    /// Check if path ignored.
    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        self.matcher
            .matched_path_or_any_parents(path, is_dir)
            .is_ignore()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn matches_patterns_in_leakguardignore() {
        let dir = tempdir().expect("create temp dir");
        fs::write(
            dir.path().join(IGNORE_FILE_NAME),
            "*.sample\ntest_fixtures/\n",
        )
        .expect("write .leakguardignore");

        let matcher = IgnoreMatcher::from_dir(dir.path()).expect("load ignore file");
        assert!(matcher.is_ignored(&dir.path().join("keys.sample"), false));
        assert!(matcher.is_ignored(&dir.path().join("test_fixtures/dummy.txt"), false));
        assert!(!matcher.is_ignored(&dir.path().join("src/main.rs"), false));
    }
}
