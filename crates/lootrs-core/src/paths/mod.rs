//! XDG Base Directory resolution for lootrs.
//!
//! Everything here is pure: environment values come in through a lookup
//! function, so callers decide where they are read from.

use std::{ffi::OsString, path::PathBuf};

#[cfg(test)]
mod tests;

/// Directory name used under every XDG base directory.
pub const APP_NAME: &str = "lootrs";

/// Why the directories can't be resolved.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PathsError {
    /// No usable `HOME`.
    #[error("HOME is not set or is not an absolute path")]
    NoHome,
}

/// XDG base directories, with the spec's fallbacks applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XdgDirs {
    /// `$HOME`.
    pub home: PathBuf,
    /// `$XDG_CONFIG_HOME`, fallback `~/.config`.
    pub config_home: PathBuf,
    /// `$XDG_STATE_HOME`, fallback `~/.local/state`.
    pub state_home: PathBuf,
    /// `$XDG_DATA_HOME`, fallback `~/.local/share`.
    pub data_home: PathBuf,
    /// `$XDG_RUNTIME_DIR`; the spec defines no fallback.
    pub runtime_dir: Option<PathBuf>,
}

impl XdgDirs {
    /// Resolves base directories from an environment lookup, e.g. `std::env::var_os`.
    ///
    /// Per the spec, empty or relative values are ignored and the fallback is used.
    pub fn from_lookup<F>(lookup: F) -> Result<Self, PathsError>
    where
        F: Fn(&str) -> Option<OsString>,
    {
        let home = absolute_var(&lookup, "HOME").ok_or(PathsError::NoHome)?;
        let base = |var, fallback: &str| absolute_var(&lookup, var).unwrap_or(home.join(fallback));

        Ok(Self {
            config_home: base("XDG_CONFIG_HOME", ".config"),
            state_home: base("XDG_STATE_HOME", ".local/state"),
            data_home: base("XDG_DATA_HOME", ".local/share"),
            runtime_dir: absolute_var(&lookup, "XDG_RUNTIME_DIR"),
            home,
        })
    }
}

/// Default lootrs directories derived from [`XdgDirs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    /// `config.toml`, `games.toml` and `profiles/`.
    pub config: PathBuf,
    /// App log and per-run logs.
    pub logs: PathBuf,
    /// Locks; falls back to the state directory without `$XDG_RUNTIME_DIR`.
    pub runtime: PathBuf,
    /// Suggested root for new profile prefixes.
    pub prefixes: PathBuf,
}

impl AppDirs {
    /// lootrs's directories under the XDG ones.
    pub fn new(xdg: &XdgDirs) -> Self {
        let state = xdg.state_home.join(APP_NAME);

        Self {
            config: xdg.config_home.join(APP_NAME),
            logs: state.join("logs"),
            runtime: xdg
                .runtime_dir
                .as_ref()
                .map_or_else(|| state.join("run"), |dir| dir.join(APP_NAME)),
            prefixes: xdg.data_home.join(APP_NAME).join("prefixes"),
        }
    }
}

pub use libgameprofiles::expand_tilde;

fn absolute_var<F>(lookup: &F, var: &str) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<OsString>,
{
    lookup(var)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}
