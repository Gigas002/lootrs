//! Per-run log files: layout, retention and the `latest.log` link.
//!
//! ```text
//! <logs>/games/<game>/<stamp>.log     # one per run
//! <logs>/games/<game>/<stamp>/        # runner-side logs (DXVK, VKD3D, Proton)
//! <logs>/games/<game>/latest.log      # symlink to the newest run log
//! <logs>/{execute,tricks,init}/<profile>/...
//! ```

use std::{
    fs::{DirBuilder, File, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(test)]
mod tests;

/// The symlink to the latest run log in each log directory.
pub const LATEST: &str = "latest.log";

/// What a run log is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunKind<'a> {
    /// A game, by name.
    Game(&'a str),
    /// A program executed in a profile, by profile name.
    Execute(&'a str),
    /// winetricks in a profile, by profile name.
    Tricks(&'a str),
    /// A prefix set up for a profile, by profile name.
    Init(&'a str),
}

impl RunKind<'_> {
    /// Directory holding this game's or profile's run logs.
    pub fn dir(&self, logs_dir: &Path) -> PathBuf {
        let (group, name) = match self {
            Self::Game(name) => ("games", name),
            Self::Execute(name) => ("execute", name),
            Self::Tricks(name) => ("tricks", name),
            Self::Init(name) => ("init", name),
        };
        logs_dir.join(group).join(name)
    }
}

/// A freshly created run log.
#[derive(Debug)]
pub struct RunLog {
    /// The open log, for the process's output.
    pub file: File,
    /// Where it is.
    pub path: PathBuf,
    /// Directory for runner-side logs; remove with [`remove_if_empty`] after the run.
    pub artifacts: PathBuf,
}

/// Creates `<stamp>.log` (adding `-2`, `-3`, ... on collisions), keeping at
/// most `keep` logs including the new one, and points `latest.log` at it.
///
/// The log is `0600` and its artifacts directory `0700`: the log holds the
/// environment lootrs set, tokens included.
pub fn create(logs_dir: &Path, kind: RunKind, stamp: &str, keep: usize) -> io::Result<RunLog> {
    let dir = kind.dir(logs_dir);
    std::fs::create_dir_all(&dir)?;
    prune(&dir, keep.saturating_sub(1))?;

    // After the newest log of this second, never in a gap left by pruning:
    // a reused name would look older than it is.
    let first = logs(&dir)?
        .iter()
        .map(|log| age(log))
        .filter(|(log_stamp, _)| *log_stamp == stamp)
        .map(|(_, n)| n.saturating_add(1))
        .max()
        .unwrap_or(1);
    let (file, path, stem) = (first..)
        .map(|n| match n {
            1 => stamp.to_owned(),
            n => format!("{stamp}-{n}"),
        })
        .find_map(|stem| {
            let path = dir.join(format!("{stem}.log"));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
            {
                Ok(file) => Some(Ok((file, path, stem))),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => None,
                Err(err) => Some(Err(err)),
            }
        })
        .expect("unbounded range")?;

    let artifacts = dir.join(&stem);
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&artifacts)?;
    link_latest(&dir, &path)?;

    Ok(RunLog {
        file,
        path,
        artifacts,
    })
}

/// The newest run log for `kind`, following `latest.log`.
pub fn latest(logs_dir: &Path, kind: RunKind) -> Option<PathBuf> {
    let link = kind.dir(logs_dir).join(LATEST);
    let target = std::fs::read_link(&link).ok()?;
    let path = link.parent()?.join(target);
    path.is_file().then_some(path)
}

/// The last `lines` lines of a log, reading at most the last 256 KiB.
pub fn tail(path: &Path, lines: usize) -> io::Result<Vec<String>> {
    use std::io::{Read, Seek, SeekFrom};

    const MAX_BYTES: u64 = 256 * 1024;
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(MAX_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;

    let text = String::from_utf8_lossy(&bytes);
    let mut all: Vec<&str> = text.lines().collect();
    // A partial first line when the file was cut.
    if start > 0 && !all.is_empty() {
        all.remove(0);
    }
    let skip = all.len().saturating_sub(lines);
    Ok(all[skip..].iter().map(|line| (*line).to_owned()).collect())
}

/// Removes the artifacts directory if the runner wrote nothing into it.
pub fn remove_if_empty(dir: &Path) {
    // Fails harmlessly when the directory is not empty.
    let _ = std::fs::remove_dir(dir);
}

/// Deletes the oldest logs (and their artifacts) until at most `keep` remain.
fn prune(dir: &Path, keep: usize) -> io::Result<()> {
    let logs = logs(dir)?;

    let excess = logs.len().saturating_sub(keep);
    for log in &logs[..excess] {
        std::fs::remove_file(log)?;
        let artifacts = log.with_extension("");
        if artifacts.is_dir() {
            std::fs::remove_dir_all(artifacts)?;
        }
    }
    Ok(())
}

/// The run logs in `dir`, oldest first.
fn logs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut logs: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "log")
                && path.file_name().is_some_and(|name| name != LATEST)
                && !path.is_symlink()
        })
        .collect();
    logs.sort_by(|a, b| age(a).cmp(&age(b)));
    Ok(logs)
}

/// Sort key for a run log, oldest first: its stamp, then the `-2`, `-3`, ...
/// a run started in the same second gets. Stamps (`YYYYMMDD-HHMMSS`) sort
/// chronologically as text; by name alone, `<stamp>-2.log` would sort before
/// `<stamp>.log` and `-10` before `-2`.
fn age(log: &Path) -> (&str, u32) {
    let stem = log
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    match stem.rsplit_once('-') {
        Some((stamp, n)) if stamp.contains('-') => match n.parse() {
            Ok(n) => (stamp, n),
            Err(_) => (stem, 1),
        },
        _ => (stem, 1),
    }
}

/// Atomically repoints `latest.log` (relative link) at `target`.
fn link_latest(dir: &Path, target: &Path) -> io::Result<()> {
    // Unique per process and call: runs starting at the same time (two
    // `execute` sessions of one profile) must not remove each other's link.
    static LINKS: AtomicU64 = AtomicU64::new(0);
    let name = target.file_name().expect("log file has a name");
    let tmp = dir.join(format!(
        ".latest.log.{}.{}.tmp",
        std::process::id(),
        LINKS.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&tmp);
    std::os::unix::fs::symlink(name, &tmp)?;
    std::fs::rename(&tmp, dir.join(LATEST)).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
