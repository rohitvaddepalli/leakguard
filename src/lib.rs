pub mod cli;
pub mod error;
pub mod git;
pub mod hook;
pub mod ignore;
pub mod rules;
pub mod scanner;

use cli::{Cli, Command};
use error::LeakguardError;
use hook::InstallResult;
use rules::RuleSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    SecretFound,
}

/// Run the CLI command.
pub fn run(cli: Cli) -> Result<Outcome, LeakguardError> {
    match cli.command {
        Command::Scan { staged, path } => {
            let rules = RuleSet::new()?;
            let findings = if staged {
                scanner::scan_staged(&rules)?
            } else {
                scanner::scan_path(&path, &rules)?
            };

            if findings.is_empty() {
                Ok(Outcome::Clean)
            } else {
                for f in &findings {
                    println!("{}:{} [{}] {}", f.path, f.line, f.rule_name, f.masked_value);
                }
                eprintln!(
                    "leakguard: blocked — found {} potential secret(s). \
                     Use `leakguard:allow` on a line or `.leakguardignore` for false positives.",
                    findings.len()
                );
                Ok(Outcome::SecretFound)
            }
        }
        Command::Install => match hook::install_pre_commit_hook()? {
            InstallResult::Installed(path) => {
                println!("Installed leakguard pre-commit hook at {}", path.display());
                Ok(Outcome::Clean)
            }
            InstallResult::AlreadyExists(path) => {
                println!(
                    "A pre-commit hook already exists at {}.\n\
                     leakguard did not overwrite it. Add this line to enable it:\n\n  \
                     leakguard scan --staged",
                    path.display()
                );
                Ok(Outcome::Clean)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn parses_scan_staged_and_install() {
        let staged = Cli::try_parse_from(["leakguard", "scan", "--staged"]);
        assert_eq!(
            staged,
            Ok(Cli {
                command: Command::Scan {
                    staged: true,
                    path: PathBuf::from("."),
                }
            })
        );

        let scan_dir = Cli::try_parse_from(["leakguard", "scan", "src"]);
        assert_eq!(
            scan_dir,
            Ok(Cli {
                command: Command::Scan {
                    staged: false,
                    path: PathBuf::from("src"),
                }
            })
        );

        let install = Cli::try_parse_from(["leakguard", "install"]);
        assert_eq!(
            install,
            Ok(Cli {
                command: Command::Install,
            })
        );
    }
}
