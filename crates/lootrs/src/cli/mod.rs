//! Command-line definitions. Parsed only in `main`, then converted into
//! [`CliOverrides`] so no `clap` type crosses the settings boundary.

use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use lootrs_app::{
    config::LogLevel,
    settings::{CheckTarget, LaunchMode},
};

use crate::settings::{Action, CliOverrides};

#[cfg(test)]
mod tests;

/// Minimal launcher for Windows games through wine, Proton (umu) or natively.
#[derive(Debug, Parser)]
#[command(
    name = "lootrs",
    version,
    about,
    subcommand_required = !cfg!(feature = "tui"),
    arg_required_else_help = !cfg!(feature = "tui"),
)]
pub struct Cli {
    /// Directory with config.toml, games.toml and profiles/ [default: $XDG_CONFIG_HOME/lootrs].
    #[arg(long, global = true, value_name = "DIR")]
    pub config_dir: Option<PathBuf>,

    /// Directory for logs [default: $XDG_STATE_HOME/lootrs/logs].
    #[arg(long, global = true, value_name = "DIR")]
    pub log_dir: Option<PathBuf>,

    /// Log level for lootrs's own log.
    #[arg(long, global = true, value_enum, conflicts_with_all = ["verbose", "quiet"])]
    pub log_level: Option<Level>,

    /// Log more: -v debug, -vv trace.
    #[arg(short, long, global = true, action = ArgAction::Count, conflicts_with = "quiet")]
    pub verbose: u8,

    /// Log errors only.
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// What to do; none opens the TUI.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// The subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Launch a game from games.toml.
    Run {
        /// Game name from games.toml.
        game: String,
        /// Stay attached: stream output and exit with the game's exit code.
        #[arg(long)]
        wait: bool,
        /// Internal: act as the detached supervisor.
        #[arg(long, hide = true, conflicts_with = "wait")]
        supervised: bool,
        /// Verbose runner logging for this run.
        #[arg(long)]
        debug: bool,
        /// Extra arguments appended to the game's own.
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Stop a running game.
    Stop {
        /// Game name from games.toml.
        game: String,
    },
    /// Kill every process lootrs started.
    Killall {
        /// Also kill any wine/Proton process of this user, even ones lootrs didn't start.
        #[arg(long)]
        everything: bool,
        /// Don't ask for confirmation.
        #[arg(short, long)]
        yes: bool,
    },
    /// Create or update a profile's prefix.
    Init {
        /// The profile.
        #[arg(short, long)]
        profile: String,
    },
    /// Run winetricks in a profile's prefix.
    Tricks {
        /// The profile.
        #[arg(short, long)]
        profile: String,
        /// Winetricks verbs; none opens the winetricks GUI (wine only).
        #[arg(last = true)]
        verbs: Vec<String>,
    },
    /// Run an executable once with a profile, e.g. an installer or `winecfg`.
    Execute {
        /// The profile.
        #[arg(short, long)]
        profile: String,
        /// Executable path, or a wine program name like `winecfg`.
        target: PathBuf,
        /// Stay attached: stream output and exit with the program's exit code.
        #[arg(long)]
        wait: bool,
        /// Internal: act as the detached supervisor.
        #[arg(long, hide = true, conflicts_with = "wait")]
        supervised: bool,
        /// Verbose runner logging for this run.
        #[arg(long)]
        debug: bool,
        /// Arguments passed to the executable.
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// List games.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// List profiles.
    Profiles {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Show running games and sessions.
    Status {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Validate games and profiles without launching anything.
    Check {
        /// Check only this game.
        game: Option<String>,
        /// Check only this profile.
        #[arg(short, long, conflicts_with = "game")]
        profile: Option<String>,
    },
    /// Print a game's latest run log.
    Logs {
        /// Game name from games.toml.
        game: String,
        /// Print the log file path instead of its contents.
        #[arg(long)]
        path: bool,
    },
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

impl From<Cli> for CliOverrides {
    fn from(cli: Cli) -> Self {
        let log_level = cli.log_level();
        let action = cli.command.map_or(Action::Tui, Action::from);

        Self {
            config_dir: cli.config_dir,
            log_dir: cli.log_dir,
            log_level,
            action,
        }
    }
}

impl From<Command> for Action {
    fn from(command: Command) -> Self {
        match command {
            Command::Run {
                game,
                wait,
                supervised,
                debug,
                args,
            } => Self::Run {
                game,
                mode: launch_mode(wait, supervised),
                debug,
                args,
            },
            Command::Stop { game } => Self::Stop { game },
            Command::Killall { everything, yes } => Self::Killall { everything, yes },
            Command::Init { profile } => Self::Init { profile },
            Command::Tricks { profile, verbs } => Self::Tricks { profile, verbs },
            Command::Execute {
                profile,
                target,
                wait,
                supervised,
                debug,
                args,
            } => Self::Execute {
                profile,
                target,
                mode: launch_mode(wait, supervised),
                debug,
                args,
            },
            Command::List { json } => Self::List { json },
            Command::Profiles { json } => Self::Profiles { json },
            Command::Status { json } => Self::Status { json },
            Command::Check { game, profile } => Self::Check {
                target: match (game, profile) {
                    (Some(game), _) => CheckTarget::Game(game),
                    (None, Some(profile)) => CheckTarget::Profile(profile),
                    (None, None) => CheckTarget::All,
                },
            },
            Command::Logs { game, path } => Self::Logs {
                game,
                path_only: path,
            },
        }
    }
}

fn launch_mode(wait: bool, supervised: bool) -> LaunchMode {
    match (wait, supervised) {
        (_, true) => LaunchMode::Supervised,
        (true, false) => LaunchMode::Wait,
        (false, false) => LaunchMode::Detach,
    }
}
