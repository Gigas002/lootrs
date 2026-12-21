//! `config.toml` discovery, reading and deserialization.
//!
//! Every field is optional; precedence and defaults are applied in `settings`.

use std::{
    io,
    path::{Path, PathBuf},
};

use serde::Deserialize;

#[cfg(test)]
mod tests;

/// The settings file in the config directory.
pub const FILE_NAME: &str = "config.toml";

/// Raw contents of `config.toml`. Unknown keys are ignored, and reported by
/// [`load`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct FileConfig {
    /// `log_level`.
    pub log_level: Option<LogLevel>,
    /// `log_dir`.
    pub log_dir: Option<PathBuf>,
    /// `log_keep`.
    pub log_keep: Option<usize>,
    /// `stop_timeout_secs`.
    pub stop_timeout_secs: Option<u64>,
    /// `prefix_root`.
    pub prefix_root: Option<PathBuf>,
    /// `umu_runtime_update`.
    pub umu_runtime_update: Option<bool>,
    /// `umu_folders`.
    pub umu_folders: Option<PathBuf>,
    /// `battleye_runtime`.
    pub battleye_runtime: Option<PathBuf>,
    /// `eac_runtime`.
    pub eac_runtime: Option<PathBuf>,
}

/// How much the app log records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// Errors only.
    Error,
    /// Warnings and errors.
    Warn,
    /// What happens, warnings and errors.
    #[default]
    Info,
    /// Details for debugging too.
    Debug,
    /// Everything.
    Trace,
}

impl LogLevel {
    /// The name used in `config.toml` and `--log-level`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }
}

/// Why `config.toml` couldn't be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// It couldn't be read.
    #[error("failed to read {}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// Why it couldn't be read.
        source: io::Error,
    },

    /// It isn't valid TOML for these settings.
    #[error("invalid {}: {source}", path.display())]
    Parse {
        /// The file.
        path: PathBuf,
        /// What is wrong.
        source: toml::de::Error,
    },
}

/// Every key [`FileConfig`] reads.
pub const KEYS: &[&str] = &[
    "log_level",
    "log_dir",
    "log_keep",
    "stop_timeout_secs",
    "prefix_root",
    "umu_runtime_update",
    "umu_folders",
    "battleye_runtime",
    "eac_runtime",
];

/// `config.toml` as loaded: its settings, and a warning per unknown key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loaded {
    /// The settings.
    pub config: FileConfig,
    /// One per unknown key.
    pub warnings: Vec<String>,
}

/// Loads `config.toml` from `config_dir`; a missing file is `Ok(None)`.
pub fn load(config_dir: &Path) -> Result<Option<Loaded>, ConfigError> {
    let path = config_dir.join(FILE_NAME);
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(ConfigError::Io { path, source }),
    };

    let config = parse(&content).map_err(|source| ConfigError::Parse {
        path: path.clone(),
        source,
    })?;
    let warnings = unknown_keys(&content)
        .into_iter()
        .map(|key| format!("{}: unknown key `{key}` is ignored", path.display()))
        .collect();
    Ok(Some(Loaded { config, warnings }))
}

/// Top-level keys of `content` that [`FileConfig`] doesn't read. A typo such
/// as `log_kep` would otherwise fall back to the default without a word.
pub fn unknown_keys(content: &str) -> Vec<String> {
    toml::from_str::<toml::Table>(content)
        .map(|table| {
            table
                .keys()
                .filter(|key| !KEYS.contains(&key.as_str()))
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Parses `config.toml` contents.
pub fn parse(content: &str) -> Result<FileConfig, toml::de::Error> {
    toml::from_str(content)
}
