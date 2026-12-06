//! The lootrs command: parses the command line, resolves the settings, sets up logging and runs the app.

use std::process::ExitCode;

use clap::Parser;
use lootrs::{app, cli::Cli, logger, settings::Settings};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let settings = match Settings::resolve(cli.into(), |key| std::env::var_os(key)) {
        Ok(settings) => settings,
        Err(err) => {
            eprintln!("lootrs: {err}");
            return ExitCode::from(2);
        }
    };

    let _guard = match logger::init(&settings) {
        Ok(guard) => guard,
        Err(err) => {
            eprintln!("lootrs: failed to initialize logging: {err}");
            return ExitCode::FAILURE;
        }
    };

    for warning in &settings.warnings {
        tracing::warn!("{warning}");
    }

    match app::run(&settings) {
        Ok(code) => ExitCode::from(code),
        Err(err) if err.is_broken_pipe() => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!("{err}");
            // The stderr log layer is off while the TUI owns the terminal.
            if !settings.logging.stderr {
                eprintln!("lootrs: {err}");
            }
            ExitCode::from(err.exit_code())
        }
    }
}
