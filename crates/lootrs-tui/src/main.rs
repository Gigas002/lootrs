//! The lootrs terminal UI: parses the command line, resolves the settings, sets up logging and runs the TUI.

use std::process::ExitCode;

use clap::Parser;
use lootrs_app::settings::Settings;
use lootrs_tui::{app, cli::Cli, logger};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let settings = match Settings::resolve(cli.into(), |key| std::env::var_os(key)) {
        Ok(settings) => settings,
        Err(err) => {
            eprintln!("lootrs-tui: {err}");
            return ExitCode::from(2);
        }
    };

    let _guard = match logger::init(&settings) {
        Ok(guard) => guard,
        Err(err) => {
            eprintln!("lootrs-tui: failed to initialize logging: {err}");
            return ExitCode::FAILURE;
        }
    };

    for warning in &settings.warnings {
        tracing::warn!("{warning}");
    }

    match app::run(&settings) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            tracing::error!("{err}");
            // Nothing logs to stderr while the TUI owns the terminal.
            eprintln!("lootrs-tui: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}
