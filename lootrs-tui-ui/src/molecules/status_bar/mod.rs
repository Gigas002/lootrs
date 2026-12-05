//! The bottom lines: the last message, and the keys of the current screen.

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::Widget,
};

use crate::{atoms::hints::hint_line, tokens::theme::Tone};

#[cfg(test)]
mod tests;

/// What the status lines show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusBar {
    /// The message and its tone; `None` leaves the line empty.
    pub message: Option<(String, Tone)>,
    /// The key hints.
    pub hints: String,
}

impl Widget for StatusBar {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [message, keys] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);
        if let Some((text, tone)) = self.message {
            Line::styled(format!(" {text}"), tone.style()).render(message, buf);
        }
        hint_line(self.hints).render(keys, buf);
    }
}
