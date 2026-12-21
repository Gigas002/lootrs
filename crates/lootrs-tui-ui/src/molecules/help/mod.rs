//! The key reference: keys and what they do, under section headings.

use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

use crate::{atoms::hints::hint_line, molecules::dialog::Dialog, tokens::theme};

#[cfg(test)]
mod tests;

/// Columns the keys take before what they do.
pub const KEY_WIDTH: usize = 14;

/// What the key reference shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Help<'a> {
    /// `(keys, what)` rows; a row with an empty `what` is a bold heading, and an empty row a
    /// gap.
    pub rows: &'a [(&'a str, &'a str)],
    /// A dim line under the rows.
    pub footer: &'a str,
    /// The dialog's width.
    pub width: u16,
}

/// Drawn on the whole screen, like a [`Dialog`].
impl Widget for Help<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let height = u16::try_from(self.rows.len() + 4).unwrap_or(u16::MAX);
        let mut lines: Vec<Line> = self
            .rows
            .iter()
            .map(|(keys, what)| match what.is_empty() {
                true => Line::from(*keys).style(theme::strong()),
                false => Line::from(format!("  {keys:<KEY_WIDTH$} {what}")),
            })
            .collect();
        lines.push(Line::raw(""));
        lines.push(hint_line(self.footer));
        Dialog::new("help", self.width, height, lines).render(area, buf);
    }
}
