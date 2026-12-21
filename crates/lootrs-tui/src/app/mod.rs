//! The TUI's start-up: the real ports (the terminal, background threads) around the
//! library screen and the loop (`ui::run`).

use lootrs_app::{AppError, settings::Settings};

use crate::{
    screens::library::LibraryScreen,
    ui::{self, Ports},
};

mod terminal;
mod work;

/// Runs the TUI until the user quits.
///
/// # Errors
///
/// When the terminal can't be set up, drawn, read or taken back.
pub fn run(settings: &Settings) -> Result<u8, AppError> {
    let _span = tracing::info_span!("command", name = "tui").entered();
    tracing::debug!(?settings, "resolved settings");

    let mut work = work::Threads::start(settings.clone());
    let mut terminal = terminal::Crossterm::enter()?;
    let mut screen = LibraryScreen::new(settings.clone());
    tracing::info!("TUI started");
    ui::run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )?;
    tracing::info!("TUI closed");
    Ok(0)
}
