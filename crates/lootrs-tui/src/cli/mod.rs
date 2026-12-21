//! Command-line definitions: the CLI's global flags, no subcommands. Parsed only in `main`,
//! then converted into [`Overrides`] so no `clap` type crosses the settings boundary.

use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueEnum};
use lootrs_app::{config::LogLevel, settings::Overrides};

#[cfg(test)]
mod tests;

/// Terminal UI for lootrs: games and profiles, running, stopping, logs.
#[derive(Debug, Parser)]
#[command(name = "lootrs-tui", version, about)]
pub struct Cli {
    /// Directory with config.toml, games.toml and profiles/ [default: $XDG_CONFIG_HOME/lootrs].
    #[arg(long, value_name = "DIR")]
    pub config_dir: Option<PathBuf>,

    /// Directory for logs [default: $XDG_STATE_HOME/lootrs/logs].
    #[arg(long, value_name = "DIR")]
    pub log_dir: Option<PathBuf>,

    /// Log level for lootrs's own log.
    #[arg(long, value_enum, conflicts_with_all = ["verbose", "quiet"])]
    pub log_level: Option<Level>,

    /// Log more: -v debug, -vv trace.
    #[arg(short, long, action = ArgAction::Count, conflicts_with = "quiet")]
    pub verbose: u8,

    /// Log errors only.
    #[arg(short, long)]
    pub quiet: bool,
}

/// `--log-level`'s values: [`LogLevel`] as `clap` lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Level {
    /// Errors only.
    Error,
    /// Warnings and errors.
    Warn,
    /// What happens, warnings and errors.
    Info,
    /// Details for debugging too.
    Debug,
    /// Everything.
    Trace,
}

impl From<Level> for LogLevel {
    fn from(level: Level) -> Self {
        match level {
            Level::Error => Self::Error,
            Level::Warn => Self::Warn,
            Level::Info => Self::Info,
            Level::Debug => Self::Debug,
            Level::Trace => Self::Trace,
        }
    }
}

impl Cli {
    fn log_level(&self) -> Option<LogLevel> {
        match (self.log_level, self.verbose, self.quiet) {
            (Some(level), ..) => Some(level.into()),
            (None, _, true) => Some(LogLevel::Error),
            (None, 0, false) => None,
            (None, 1, false) => Some(LogLevel::Debug),
            (None, _, false) => Some(LogLevel::Trace),
        }
    }
}

impl From<Cli> for Overrides {
    fn from(cli: Cli) -> Self {
        Self {
            log_level: cli.log_level(),
            config_dir: cli.config_dir,
            log_dir: cli.log_dir,
            // The TUI owns the terminal.
            stderr: false,
        }
    }
}
