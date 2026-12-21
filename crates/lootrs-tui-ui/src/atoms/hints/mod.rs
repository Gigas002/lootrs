//! Key hints: a dim line.

use ratatui::{style::Stylize, text::Line};

#[cfg(test)]
mod tests;

/// `text` as a dim line, e.g. `"y yes   n/Esc no"`.
pub fn hint_line(text: impl Into<String>) -> Line<'static> {
    Line::from(text.into()).dim()
}
