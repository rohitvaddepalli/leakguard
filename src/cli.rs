use std::ffi::OsString;
use std::path::PathBuf;
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const MAIN_HELP: &str = "\
Offline Git pre-commit hook that blocks commits containing API keys, tokens, or passwords.

Usage: leakguard <COMMAND>

Commands:
  scan     Scan files or staged changes
  install  Install Git pre-commit hook
  help     Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version";

const SCAN_HELP: &str = "\
Scan files or staged changes

Usage: leakguard scan [OPTIONS] [PATH]

Arguments:
  [PATH]  File or directory path [default: .]

Options:
      --staged  Scan staged Git index
  -h, --help    Print help";

const INSTALL_HELP: &str = "\
Install Git pre-commit hook

Usage: leakguard install

Options:
  -h, --help  Print help";

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub command: Command,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Scan files or staged changes.
    Scan {
        /// Scan staged Git index.
        staged: bool,

        /// File or directory path.
        path: PathBuf,
    },
    /// Install Git pre-commit hook.
    Install,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseOutcome {
    Command(Cli),
    Help(&'static str),
    Version,
}

impl Cli {
    /// Parse CLI arguments from the environment, exiting on help, version, or usage errors.
    pub fn parse() -> Self {
        match Self::parse_from_outcome(std::env::args_os()) {
            Ok(ParseOutcome::Command(cli)) => cli,
            Ok(ParseOutcome::Help(text)) => {
                println!("{text}");
                process::exit(0);
            }
            Ok(ParseOutcome::Version) => {
                println!("leakguard {VERSION}");
                process::exit(0);
            }
            Err(err) => {
                eprintln!("error: {err}\n\nUsage: leakguard <COMMAND>\n\nFor more information, try '--help'.");
                process::exit(2);
            }
        }
    }

    /// Parse CLI arguments from an iterator (first item is the program name).
    pub fn try_parse_from<I, T>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        match Self::parse_from_outcome(args)? {
            ParseOutcome::Command(cli) => Ok(cli),
            ParseOutcome::Help(text) => Err(text.to_string()),
            ParseOutcome::Version => Err(format!("leakguard {VERSION}")),
        }
    }

    fn parse_from_outcome<I, T>(args: I) -> Result<ParseOutcome, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut iter = args.into_iter().skip(1).map(Into::into);
        let Some(first) = iter.next() else {
            return Ok(ParseOutcome::Help(MAIN_HELP));
        };

        let first_str = first.to_string_lossy();
        match first_str.as_ref() {
            "-h" | "--help" => Ok(ParseOutcome::Help(MAIN_HELP)),
            "-V" | "--version" => Ok(ParseOutcome::Version),
            "help" => match iter.next().as_deref().and_then(|s| s.to_str()) {
                None => Ok(ParseOutcome::Help(MAIN_HELP)),
                Some("scan") => Ok(ParseOutcome::Help(SCAN_HELP)),
                Some("install") => Ok(ParseOutcome::Help(INSTALL_HELP)),
                Some(other) => Err(format!("unrecognized subcommand '{other}'")),
            },
            "scan" => parse_scan(iter),
            "install" => parse_install(iter),
            other if other.starts_with('-') => Err(format!("unexpected argument '{other}' found")),
            other => Err(format!("unrecognized subcommand '{other}'")),
        }
    }
}

fn parse_scan(args: impl Iterator<Item = OsString>) -> Result<ParseOutcome, String> {
    let mut staged = false;
    let mut path: Option<PathBuf> = None;

    for arg in args {
        let s = arg.to_string_lossy();
        match s.as_ref() {
            "-h" | "--help" => return Ok(ParseOutcome::Help(SCAN_HELP)),
            "--staged" => staged = true,
            other if other.starts_with('-') => {
                return Err(format!("unexpected argument '{other}' found"));
            }
            _ => {
                if path.is_some() {
                    return Err(format!("unexpected argument '{s}' found"));
                }
                path = Some(PathBuf::from(arg));
            }
        }
    }

    Ok(ParseOutcome::Command(Cli {
        command: Command::Scan {
            staged,
            path: path.unwrap_or_else(|| PathBuf::from(".")),
        },
    }))
}

fn parse_install(args: impl Iterator<Item = OsString>) -> Result<ParseOutcome, String> {
    for arg in args {
        let s = arg.to_string_lossy();
        match s.as_ref() {
            "-h" | "--help" => return Ok(ParseOutcome::Help(INSTALL_HELP)),
            other => return Err(format!("unexpected argument '{other}' found")),
        }
    }

    Ok(ParseOutcome::Command(Cli {
        command: Command::Install,
    }))
}
