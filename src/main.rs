use std::process::ExitCode;

use clap::Parser;

use leakguard::cli::Cli;
use leakguard::Outcome;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match leakguard::run(cli) {
        Ok(Outcome::Clean) => ExitCode::from(0),
        Ok(Outcome::SecretFound) => ExitCode::from(1),
        Err(err) => {
            eprintln!("leakguard error: {err}");
            ExitCode::from(2)
        }
    }
}
