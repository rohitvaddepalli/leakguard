use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "leakguard",
    version,
    about = "Offline Git pre-commit hook that blocks commits containing API keys, tokens, or passwords."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Scan files or staged changes.
    Scan {
        /// Scan staged Git index.
        #[arg(long)]
        staged: bool,

        /// File or directory path.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Install Git pre-commit hook.
    Install,
}
