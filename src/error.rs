use thiserror::Error;

/// Errors mapped to exit code 2.
#[derive(Error, Debug)]
pub enum LeakguardError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Git error: {0}")]
    Git(String),

    #[error("Not inside a Git repository")]
    NotAGitRepo,

    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("Ignore file error: {0}")]
    Ignore(String),
}
