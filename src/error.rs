use std::error::Error;
use std::fmt;

/// Errors mapped to exit code 2.
#[derive(Debug)]
pub enum LeakguardError {
    Io(std::io::Error),
    Git(String),
    NotAGitRepo,
    Regex(regex::Error),
    Ignore(String),
}

impl fmt::Display for LeakguardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Git(msg) => write!(f, "Git error: {msg}"),
            Self::NotAGitRepo => write!(f, "Not inside a Git repository"),
            Self::Regex(err) => write!(f, "Regex error: {err}"),
            Self::Ignore(msg) => write!(f, "Ignore file error: {msg}"),
        }
    }
}

impl Error for LeakguardError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Regex(err) => Some(err),
            Self::Git(_) | Self::NotAGitRepo | Self::Ignore(_) => None,
        }
    }
}

impl From<std::io::Error> for LeakguardError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<regex::Error> for LeakguardError {
    fn from(err: regex::Error) -> Self {
        Self::Regex(err)
    }
}
