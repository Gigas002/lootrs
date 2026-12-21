//! The TUI's loop: [`run`] drives the library screen from two ports, the [`Terminal`]
//! (draws, reads keys, hands itself to a foreground command) and the [`Work`] done
//! elsewhere (jobs, process scans, foreground commands), so it is tested without a
//! terminal, processes or waiting.
//!
//! Each turn draws the screen, waits up to [`INPUT_POLL`] for a key and acts on it, then
//! applies what background work has reported meanwhile.

use std::{collections::BTreeMap, io, time::Duration};

use lootrs_core::process::Owner;

use crate::screens::library::{Effect, Foreground, Job, Key, LibraryScreen, Running};

#[cfg(test)]
mod tests;

/// How long a turn waits for a key before it looks at background work.
pub const INPUT_POLL: Duration = Duration::from_millis(100);

/// What background work reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    /// A process scan: what runs, by owner.
    Scan(BTreeMap<Owner, Running>),
    /// A job finished: its message, or its error.
    JobDone(Result<String, String>),
}

/// The terminal the screen is drawn on.
pub trait Terminal {
    /// Draws `screen`.
    ///
    /// # Errors
    ///
    /// When the terminal can't be written.
    fn draw(&mut self, screen: &LibraryScreen) -> io::Result<()>;

    /// The next key pressed within `timeout`, if any.
    ///
    /// # Errors
    ///
    /// When the input can't be read.
    fn poll_key(&mut self, timeout: Duration) -> io::Result<Option<Key>>;

    /// Hands the plain terminal to `run`, then takes it back.
    ///
    /// # Errors
    ///
    /// The terminal's when it can't be taken back, else `run`'s.
    fn suspend(&mut self, run: &mut dyn FnMut() -> io::Result<()>) -> io::Result<()>;
}

/// The work done outside the loop.
pub trait Work {
    /// Starts `job`; its result comes back as an [`Update::JobDone`].
    fn start(&mut self, job: Job);

    /// What was reported since the last call, oldest first.
    fn updates(&mut self) -> Vec<Update>;

    /// Runs `command` in the plain terminal, until the user is back.
    ///
    /// # Errors
    ///
    /// When the terminal can't be used.
    fn foreground(&mut self, command: &Foreground) -> io::Result<()>;
}

/// The loop's ports.
pub struct Ports<'a> {
    /// Draws and reads keys.
    pub terminal: &'a mut dyn Terminal,
    /// Jobs, scans and foreground commands.
    pub work: &'a mut dyn Work,
}

/// Runs until the user quits.
///
/// # Errors
///
/// The terminal's, when it can't be drawn, read or taken back.
pub fn run(screen: &mut LibraryScreen, ports: Ports<'_>) -> io::Result<()> {
    let Ports { terminal, work } = ports;
    loop {
        terminal.draw(screen)?;
        if let Some(key) = terminal.poll_key(INPUT_POLL)? {
            match screen.handle_key(key) {
                None => {}
                Some(Effect::Quit) => return Ok(()),
                Some(Effect::Job(job)) => work.start(job),
                Some(Effect::Foreground(command)) => {
                    terminal.suspend(&mut || work.foreground(&command))?;
                    screen.reload();
                }
            }
        }
        for update in work.updates() {
            match update {
                Update::Scan(running) => screen.on_scan(running),
                Update::JobDone(result) => screen.on_job_done(result),
            }
        }
    }
}
