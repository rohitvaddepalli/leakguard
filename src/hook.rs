use std::fs;
use std::path::{Path, PathBuf};

use crate::error::LeakguardError;
use crate::git;

const HOOK_SCRIPT: &str = "#!/bin/sh\n# Installed by leakguard\nexec leakguard scan --staged\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallResult {
    Installed(PathBuf),
    AlreadyExists(PathBuf),
}

/// Install Git pre-commit hook.
pub fn install_pre_commit_hook() -> Result<InstallResult, LeakguardError> {
    let root = git::repo_root()?;
    let hooks_dir = git::hooks_dir(&root)?;
    install_in_hooks_dir(&hooks_dir)
}

/// Write hook without overwriting.
pub fn install_in_hooks_dir(hooks_dir: &Path) -> Result<InstallResult, LeakguardError> {
    fs::create_dir_all(hooks_dir)?;
    let hook_path = hooks_dir.join("pre-commit");

    if hook_path.exists() {
        return Ok(InstallResult::AlreadyExists(hook_path));
    }

    fs::write(&hook_path, HOOK_SCRIPT)?;
    make_executable(&hook_path)?;

    Ok(InstallResult::Installed(hook_path))
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), LeakguardError> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms)?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), LeakguardError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn installs_hook_and_refuses_to_overwrite_existing() {
        let dir = tempdir().expect("create temp dir");
        let hooks = dir.path().join("hooks");

        let first = install_in_hooks_dir(&hooks).expect("fresh install should succeed");
        assert!(matches!(first, InstallResult::Installed(_)));

        let hook_path = hooks.join("pre-commit");
        let content = fs::read_to_string(&hook_path).expect("read hook");
        assert!(content.contains("leakguard scan --staged"));

        // Keep existing custom hook.
        fs::write(&hook_path, "#!/bin/sh\necho custom\n").expect("write custom hook");
        let second = install_in_hooks_dir(&hooks).expect("second install should not fail");
        assert_eq!(second, InstallResult::AlreadyExists(hook_path.clone()));

        let after = fs::read_to_string(&hook_path).expect("read hook after second install");
        assert_eq!(after, "#!/bin/sh\necho custom\n");
    }
}
