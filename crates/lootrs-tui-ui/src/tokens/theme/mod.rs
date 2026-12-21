//! The colors and styles every view uses.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// What runs: a running game, the activity in the header.
pub const RUNNING: Color = Color::Green;
/// What failed: an error message, a broken file, an invalid game.
pub const ERROR: Color = Color::Red;
/// What may be wrong: a profile's warning.
pub const WARNING: Color = Color::Yellow;
/// What can be changed: a focused choice, a list field's edit hint.
pub const ACCENT: Color = Color::Cyan;

/// What a piece of text reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Nothing special.
    #[default]
    Plain,
    /// Something runs.
    Running,
    /// Something failed.
    Error,
    /// Something may be wrong.
    Warning,
}

impl Tone {
    /// Its style: plain, or the tone's color.
    pub fn style(self) -> Style {
        match self {
            Self::Plain => Style::new(),
            Self::Running => Style::new().fg(RUNNING),
            Self::Error => Style::new().fg(ERROR),
            Self::Warning => Style::new().fg(WARNING),
        }
    }
}

/// Something that can be changed.
pub fn accent() -> Style {
    Style::new().fg(ACCENT)
}

/// Secondary text: hints, placeholders, what doesn't apply.
pub fn dim() -> Style {
    Style::new().add_modifier(Modifier::DIM)
}

/// An empty field's placeholder.
pub fn placeholder() -> Style {
    Style::new().add_modifier(Modifier::DIM | Modifier::ITALIC)
}

/// A heading, a focused label, a dialog's frame.
pub fn strong() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

/// The selected row, and a text cursor.
pub fn highlight() -> Style {
    Style::new().add_modifier(Modifier::REVERSED)
}
