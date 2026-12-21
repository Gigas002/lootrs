//! lootrs's use cases, shared by its frontends: the settings (`config.toml`, the
//! directories), the commands, and launching and supervising games and programs.

use std::{io, path::PathBuf};

use lootrs_core::{
    launch::{LaunchContext, LaunchError},
    model::ValidationContext,
    prefix::PrefixError,
    store::Catalog,
};

use crate::settings::Settings;

pub mod commands;
pub mod config;
pub mod settings;
pub mod supervisor;
pub mod utils;

#[cfg(test)]
mod tests;

/// Why a command failed; each maps to an exit code.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// No game by that name.
    #[error("no game named `{0}` in games.toml")]
    UnknownGame(String),

    /// No profile by that name.
    #[error("no profile named `{0}`")]
    UnknownProfile(String),

    /// `lootrs check` found errors; the count.
    #[error("check found {0}")]
    CheckFailed(String),

    /// The game or profile has errors; one per line.
    #[error("not launching:\n{0}")]
    Invalid(String),

    /// The launch can't be built.
    #[error("not launching:\n{0}")]
    Preflight(LaunchError),

    /// The process didn't start.
    #[error("failed to start {}: {source}", program.display())]
    Spawn {
        /// The program.
        program: PathBuf,
        /// Why it didn't start.
        source: io::Error,
    },

    /// The run log couldn't be written.
    #[error("failed to write the run log: {0}")]
    RunLog(io::Error),

    /// The launch lock couldn't be taken.
    #[error("failed to take the launch lock: {0}")]
    Lock(io::Error),

    /// The detached supervisor didn't start.
    #[error("failed to start the supervisor: {0}")]
    Detach(io::Error),

    /// No `lootrs` command to start the detached supervisor with.
    #[error(
        "no `lootrs` command next to {} or on PATH; it starts games in the background",
        exe.display()
    )]
    NoLootrs {
        /// This executable.
        exe: PathBuf,
    },

    /// An error reported by the detached supervisor.
    #[error("{message}")]
    Supervisor {
        /// The exit code to pass on.
        code: u8,
        /// What it reported.
        message: String,
    },

    /// The game has no run logs yet.
    #[error("no run logs for `{0}` yet")]
    NoLogs(String),

    /// The game isn't running.
    #[error("`{0}` is not running")]
    NotRunning(String),

    /// The game is already running.
    #[error("`{0}` is already running; stop it first with `lootrs stop {0}`")]
    AlreadyRunning(String),

    /// The user said no.
    #[error("cancelled")]
    Cancelled,

    /// The prefix couldn't be set up.
    #[error(transparent)]
    Prefix(PrefixError),

    /// Writing to stdout failed.
    #[error("failed to write output: {0}")]
    Output(#[from] io::Error),
}

impl AppError {
    /// Stdout was closed early (`lootrs list | head`); not worth reporting.
    pub fn is_broken_pipe(&self) -> bool {
        matches!(self, Self::Output(err) if err.kind() == io::ErrorKind::BrokenPipe)
    }

    /// Process exit code: 1 runtime failure, 2 validation/usage,
    /// 3 not running, 4 already running.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Spawn { .. }
            | Self::RunLog(_)
            | Self::Detach(_)
            | Self::NoLootrs { .. }
            | Self::Lock(_)
            | Self::NoLogs(_)
            | Self::Cancelled
            | Self::Output(_) => 1,
            Self::UnknownGame(_)
            | Self::UnknownProfile(_)
            | Self::CheckFailed(_)
            | Self::Invalid(_)
            | Self::Preflight(_) => 2,
            Self::Prefix(PrefixError::Busy { .. }) => 4,
            Self::Prefix(_) => 1,
            Self::NotRunning(_) => 3,
            Self::AlreadyRunning(_) => 4,
            Self::Supervisor { code, .. } => *code,
        }
    }
}

/// Loads the catalog, logging files that failed to load (`check` reports them itself).
pub fn load_catalog(settings: &Settings) -> Catalog {
    let catalog = Catalog::load(&settings.dirs.config);
    for err in &catalog.load_errors {
        tracing::warn!("{err}");
    }
    catalog
}

/// Launch context for preflight checks (nothing is launched, so no run directory).
pub fn launch_context(settings: &Settings) -> LaunchContext<'_> {
    LaunchContext {
        home: &settings.dirs.home,
        search_path: &settings.search_path,
        debug: false,
        extra_args: &[],
        artifacts_dir: &settings.logging.dir,
        battleye_runtime: settings.anticheat.battleye.as_deref(),
        eac_runtime: settings.anticheat.eac.as_deref(),
        umu_runtime_update: settings.umu_runtime_update,
        umu_folders: settings.umu_folders.as_deref(),
    }
}

/// What validation needs from the settings.
pub fn validation_context(settings: &Settings) -> ValidationContext<'_> {
    ValidationContext {
        home: &settings.dirs.home,
        battleye_runtime: settings.anticheat.battleye.is_some(),
        eac_runtime: settings.anticheat.eac.is_some(),
        umu_folders: settings.umu_folders.as_deref(),
    }
}
