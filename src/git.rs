use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::LeakguardError;

/// Find Git repository root.
pub fn repo_root() -> Result<PathBuf, LeakguardError> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()?;

    if !output.status.success() {
        return Err(LeakguardError::NotAGitRepo);
    }

    let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if root.is_empty() {
        return Err(LeakguardError::NotAGitRepo);
    }

    Ok(PathBuf::from(root))
}

/// List staged file paths.
pub fn staged_files(repo_root: &Path) -> Result<Vec<String>, LeakguardError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["diff", "--cached", "--name-only", "--diff-filter=ACM", "-z"])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(LeakguardError::Git(format!(
            "failed to list staged files: {}",
            stderr.trim()
        )));
    }

    let paths = output
        .stdout
        .split(|&b| b == 0)
        .filter(|slice| !slice.is_empty())
        .map(|slice| String::from_utf8_lossy(slice).into_owned())
        .collect();

    Ok(paths)
}

/// Read blob from index.
pub fn read_staged_blob(repo_root: &Path, relative_path: &str) -> Result<Vec<u8>, LeakguardError> {
    let spec = format!(":0:{relative_path}");
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["show", &spec])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(LeakguardError::Git(format!(
            "failed to read staged file '{relative_path}': {}",
            stderr.trim()
        )));
    }

    Ok(output.stdout)
}

/// Locate Git hooks directory.
pub fn hooks_dir(repo_root: &Path) -> Result<PathBuf, LeakguardError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--git-path", "hooks"])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(LeakguardError::Git(format!(
            "failed to locate hooks directory: {}",
            stderr.trim()
        )));
    }

    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        Ok(path)
    } else {
        Ok(repo_root.join(path))
    }
}
