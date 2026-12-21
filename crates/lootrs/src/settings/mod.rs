//! Unified resolver: CLI > `config.toml` > built-in defaults.
//!
//! [`Settings`] is the only configuration type passed below `main`.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};

use lootrs_core::paths::{self, AppDirs, PathsError, XdgDirs};

use crate::config::{self, ConfigError, LogLevel};

#[cfg(test)]
mod tests;

/// Logs kept per game or profile, and daily app logs, by default.
pub const DEFAULT_LOG_KEEP: usize = 10;
/// Seconds `stop` waits before killing, by default.
pub const DEFAULT_STOP_TIMEOUT_SECS: u64 = 5;
/// The pager without `$PAGER`.
pub const DEFAULT_PAGER: &str = "less";

/// What a command line overrides in the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overrides {
    /// `--config-dir`.
    pub config_dir: Option<PathBuf>,
    /// `--log-dir`.
    pub log_dir: Option<PathBuf>,
    /// `--log-level`, `-v` or `-q`.
    pub log_level: Option<LogLevel>,
    /// Mirror the app log to stderr.
    pub stderr: bool,
}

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

/// How `run` and `execute` relate to the launched process.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LaunchMode {
    /// Hand off to a detached supervisor and return once the game started.
    #[default]
    Detach,
    /// Supervise in the foreground, mirroring output to the terminal.
    Wait,
    /// This process is the detached supervisor (hidden `--supervised` flag).
    Supervised,
}

/// What `check` validates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CheckTarget {
    /// Everything in `games.toml` and `profiles/`.
    #[default]
    All,
    /// One game, by name.
    Game(String),
    /// One profile, by name.
    Profile(String),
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

/// Everything an invocation needs, resolved once in `main`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The directories.
    pub dirs: Dirs,
    /// Absolute directories from `PATH`, for resolving runners and wrappers.
    pub search_path: Vec<PathBuf>,
    /// The app log.
    pub logging: Logging,
    /// How long `stop` waits before killing.
    pub stop_timeout: Duration,
    /// Let umu update its Steam Runtime.
    pub umu_runtime_update: bool,
    /// `UMU_FOLDERS_PATH` for umu profiles: where umu finds its runtime.
    pub umu_folders: Option<PathBuf>,
    /// The anti-cheat runtimes.
    pub anticheat: AnticheatRuntimes,
    /// `$PAGER` (may include arguments), `less` by default; the TUI opens logs with it.
    pub pager: String,
    /// Problems in `config.toml` that didn't stop it from loading; `main`
    /// logs them once logging is set up.
    pub warnings: Vec<String>,
}

/// The directories lootrs uses, absolute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    /// `$HOME`.
    pub home: PathBuf,
    /// Holds `config.toml`, `games.toml` and `profiles/`.
    pub config: PathBuf,
    /// Locks.
    pub runtime: PathBuf,
    /// Where new prefixes are suggested.
    pub prefix_root: PathBuf,
}

/// The app log's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logging {
    /// How much it records.
    pub level: LogLevel,
    /// Where app and run logs go.
    pub dir: PathBuf,
    /// Run logs per game/profile, and daily app logs, to keep.
    pub keep: usize,
    /// Mirror the app log to stderr (off for the TUI and the detached supervisor).
    pub stderr: bool,
}

/// Anti-cheat runtime directories from `config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnticheatRuntimes {
    /// BattlEye's.
    pub battleye: Option<PathBuf>,
    /// Easy Anti-Cheat's.
    pub eac: Option<PathBuf>,
}

/// Why the settings couldn't be resolved.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The XDG directories couldn't be resolved.
    #[error(transparent)]
    Paths(#[from] PathsError),

    /// `config.toml` couldn't be loaded.
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// A path couldn't be made absolute.
    #[error("failed to resolve {}: {source}", path.display())]
    Absolute {
        /// The path.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },

    /// A path in `config.toml` is relative.
    #[error("config.toml: `{key}` must be an absolute path (or start with `~`), got {}", path.display())]
    RelativePath {
        /// The key.
        key: &'static str,
        /// The value given.
        path: PathBuf,
    },

    /// `log_keep` is 0.
    #[error("config.toml: `log_keep` must be at least 1")]
    LogKeep,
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
                    absolute(target)?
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

impl Settings {
    /// Resolves settings from command-line overrides, `config.toml` and the environment
    /// (`lookup` is typically `std::env::var_os`).
    pub fn resolve<F>(overrides: Overrides, lookup: F) -> Result<Self, SettingsError>
    where
        F: Fn(&str) -> Option<OsString>,
    {
        let search_path = lookup("PATH")
            .map(|path| {
                std::env::split_paths(&path)
                    .filter(|dir| dir.is_absolute())
                    .collect()
            })
            .unwrap_or_default();
        let pager = lookup("PAGER")
            .map(|pager| pager.to_string_lossy().trim().to_owned())
            .filter(|pager| !pager.is_empty())
            .unwrap_or_else(|| DEFAULT_PAGER.to_owned());
        let xdg = XdgDirs::from_lookup(lookup)?;
        let defaults = AppDirs::new(&xdg);

        let config_dir = match overrides.config_dir {
            Some(dir) => absolute(dir)?,
            None => defaults.config,
        };
        let config::Loaded {
            config: file,
            warnings,
        } = config::load(&config_dir)?.unwrap_or_default();
        let from_config = |key, path| config_path(key, path, &xdg.home);

        let log_dir = match overrides.log_dir {
            Some(dir) => absolute(dir)?,
            None => from_config("log_dir", file.log_dir)?.unwrap_or(defaults.logs),
        };
        let keep = file.log_keep.unwrap_or(DEFAULT_LOG_KEEP);
        if keep == 0 {
            return Err(SettingsError::LogKeep);
        }

        Ok(Self {
            dirs: Dirs {
                config: config_dir,
                runtime: defaults.runtime,
                prefix_root: from_config("prefix_root", file.prefix_root)?
                    .unwrap_or(defaults.prefixes),
                home: xdg.home.clone(),
            },
            search_path,
            logging: Logging {
                level: overrides.log_level.or(file.log_level).unwrap_or_default(),
                dir: log_dir,
                keep,
                stderr: overrides.stderr,
            },
            stop_timeout: Duration::from_secs(
                file.stop_timeout_secs.unwrap_or(DEFAULT_STOP_TIMEOUT_SECS),
            ),
            umu_runtime_update: file.umu_runtime_update.unwrap_or(false),
            umu_folders: from_config("umu_folders", file.umu_folders)?,
            anticheat: AnticheatRuntimes {
                battleye: from_config("battleye_runtime", file.battleye_runtime)?,
                eac: from_config("eac_runtime", file.eac_runtime)?,
            },
            pager,
            warnings,
        })
    }
}

/// CLI paths are relative to the working directory.
fn absolute(path: PathBuf) -> Result<PathBuf, SettingsError> {
    std::path::absolute(&path).map_err(|source| SettingsError::Absolute { path, source })
}

/// Config paths expand `~` and must then be absolute; empty means unset.
fn config_path(
    key: &'static str,
    path: Option<PathBuf>,
    home: &Path,
) -> Result<Option<PathBuf>, SettingsError> {
    let Some(path) = path.filter(|path| !path.as_os_str().is_empty()) else {
        return Ok(None);
    };

    let expanded = paths::expand_tilde(&path, home);
    if expanded.is_absolute() {
        Ok(Some(expanded))
    } else {
        Err(SettingsError::RelativePath { key, path })
    }
}
