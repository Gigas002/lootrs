//! The real [`Terminal`]: crossterm on the alternate screen, in raw mode, drawing the
//! library's view and turning key events into [`Key`]s.

use std::{io, time::Duration};

use ratatui::{
    DefaultTerminal,
    crossterm::{
        event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
        execute,
        terminal::{Clear, ClearType, EnterAlternateScreen, enable_raw_mode},
    },
};

use crate::{
    screens::library::{Key, LibraryScreen, view, view_model::LibraryVm},
    ui::Terminal,
};

#[cfg(test)]
mod tests;

/// The terminal in raw mode on the alternate screen; restored on drop.
pub struct Crossterm {
    inner: DefaultTerminal,
}

impl Crossterm {
    /// Takes over the terminal.
    pub fn enter() -> io::Result<Self> {
        Ok(Self {
            inner: ratatui::try_init()?,
        })
    }
}

impl Terminal for Crossterm {
    fn draw(&mut self, screen: &LibraryScreen) -> io::Result<()> {
        self.inner
            .draw(|frame| view::draw(frame, &LibraryVm::new(screen)))
            .map(drop)
    }

    fn poll_key(&mut self, timeout: Duration) -> io::Result<Option<Key>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        Ok(match event::read()? {
            Event::Key(event) if event.kind == KeyEventKind::Press => key(event),
            _ => None,
        })
    }

    fn suspend(&mut self, run: &mut dyn FnMut() -> io::Result<()>) -> io::Result<()> {
        ratatui::restore();
        let result = run();
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, Clear(ClearType::All))?;
        // Reset both buffers so the next draw repaints everything. Not
        // `Terminal::clear`: it asks the terminal for the cursor position.
        self.inner.swap_buffers();
        self.inner.swap_buffers();
        result
    }
}

impl Drop for Crossterm {
    fn drop(&mut self) {
        ratatui::restore();
    }
}

/// Maps a crossterm key event; `None` for keys lootrs doesn't use.
pub fn key(event: KeyEvent) -> Option<Key> {
    let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
    Some(match event.code {
        KeyCode::Char(c) if ctrl => Key::Ctrl(c.to_ascii_lowercase()),
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        _ => return None,
    })
}
