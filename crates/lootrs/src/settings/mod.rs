//! What the command line asks for: the overrides and the subcommand, resolved into the
//! use cases' [`Settings`] and an [`Action`].

use std::{ffi::OsString, path::PathBuf};

use lootrs_app::{
    config::LogLevel,
    settings::{self, CheckTarget, LaunchMode, Overrides, Settings, SettingsError},
};

#[cfg(test)]
mod tests;

/// Values taken from the command line, already converted from `clap` types.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliOverrides {
    /// `--config-dir`.
    pub config_dir: Option<PathBuf>,
    /// `--log-dir`.
    pub log_dir: Option<PathBuf>,
    /// `--log-level`, `-v` or `-q`.
    pub log_level: Option<LogLevel>,
    /// The subcommand.
    pub action: Action,
}

/// What this invocation should do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Action {
    /// Open the TUI (only reachable with the `tui` feature).
    #[default]
    Tui,
    /// `run`: launch a game.
    Run {
        /// The game.
        game: String,
        /// Detached, waiting, or the supervisor itself.
        mode: LaunchMode,
        /// Verbose runner logging.
        debug: bool,
        /// Appended to the game's arguments.
        args: Vec<String>,
    },
    /// `stop`: stop a game.
    Stop {
        /// The game.
        game: String,
    },
    /// `killall`: kill what lootrs started.
    Killall {
        /// Any wine or Proton process of the user too.
        everything: bool,
        /// Don't ask first.
        yes: bool,
    },
    /// `init`: create or update a prefix.
    Init {
        /// The profile.
        profile: String,
    },
    /// `tricks`: winetricks in a prefix.
    Tricks {
        /// The profile.
        profile: String,
        /// The verbs; none opens the GUI.
        verbs: Vec<String>,
    },
    /// `execute`: run a program once with a profile.
    Execute {
        /// The profile.
        profile: String,
        /// Absolute when given as a path; bare names (`winecfg`) stay as they are.
        target: PathBuf,
        /// Detached, waiting, or the supervisor itself.
        mode: LaunchMode,
        /// Verbose runner logging.
        debug: bool,
        /// The program's arguments.
        args: Vec<String>,
    },
    /// `list`: the games.
    List {
        /// Print JSON.
        json: bool,
    },
    /// `profiles`: the profiles.
    Profiles {
        /// Print JSON.
        json: bool,
    },
    /// `status`: what is running.
    Status {
        /// Print JSON.
        json: bool,
    },
    /// `check`: validate without launching.
    Check {
        /// What to check.
        target: CheckTarget,
    },
    /// `logs`: a game's latest run log.
    Logs {
        /// The game.
        game: String,
        /// Print its path instead of opening it.
        path_only: bool,
    },
}

impl Action {
    /// Subcommand name, for logs and messages.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Tui => "tui",
            Self::Run { .. } => "run",
            Self::Stop { .. } => "stop",
            Self::Killall { .. } => "killall",
            Self::Init { .. } => "init",
            Self::Tricks { .. } => "tricks",
            Self::Execute { .. } => "execute",
            Self::List { .. } => "list",
            Self::Profiles { .. } => "profiles",
            Self::Status { .. } => "status",
            Self::Check { .. } => "check",
            Self::Logs { .. } => "logs",
        }
    }
}

impl CliOverrides {
    /// Resolves the settings and the action; `execute`'s target becomes absolute when it
    /// is a path (`lookup` is typically `std::env::var_os`).
    pub fn resolve<F>(self, lookup: F) -> Result<(Settings, Action), SettingsError>
    where
        F: Fn(&str) -> Option<OsString>,
    {
        // The TUI and the detached supervisor own no terminal to log to.
        let stderr = !matches!(
            self.action,
            Action::Tui
                | Action::Run {
                    mode: LaunchMode::Supervised,
                    ..
                }
                | Action::Execute {
                    mode: LaunchMode::Supervised,
                    ..
                }
        );
        let overrides = Overrides {
            config_dir: self.config_dir,
            log_dir: self.log_dir,
            log_level: self.log_level,
            stderr,
        };
        let settings = Settings::resolve(overrides, lookup)?;
        let action = match self.action {
            Action::Execute {
                profile,
                target,
                mode,
                debug,
                args,
            } => Action::Execute {
                profile,
                target: if target.components().count() > 1 {
                    settings::absolute(target)?
                } else {
                    target
                },
                mode,
                debug,
                args,
            },
            action => action,
        };
        Ok((settings, action))
    }
}
