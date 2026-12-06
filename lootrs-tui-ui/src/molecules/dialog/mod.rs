//! A dialog: a bordered box of lines in the middle of the screen, over what's there.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Clear, Paragraph, Widget, Wrap},
};

use crate::atoms::popup::centered;

#[cfg(test)]
mod tests;

/// What a dialog shows, and how big it wants to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Dialog<'a> {
    /// In the top border.
    pub title: String,
    /// The width wanted, borders included; clamped to the screen.
    pub width: u16,
    /// The height wanted, borders included; clamped to the screen.
    pub height: u16,
    /// The content.
    pub lines: Vec<Line<'a>>,
    /// Bold, frame and content: a question that needs an answer.
    pub strong: bool,
    /// Long lines wrap, trimmed, instead of being cut.
    pub wrap: bool,
}

impl<'a> Dialog<'a> {
    /// A plain dialog, `width` by `height`, whose lines are cut at the border.
    pub fn new(title: impl Into<String>, width: u16, height: u16, lines: Vec<Line<'a>>) -> Self {
        Self {
            title: title.into(),
            width,
            height,
            lines,
            strong: false,
            wrap: false,
        }
    }
}

/// Drawn on the whole screen: `area` is the screen, the dialog takes its middle.
impl Widget for Dialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = centered(area, self.width, self.height);
        let mut block = Block::bordered().title(format!(" {} ", self.title));
        if self.strong {
            block = block.bold();
        }
        let mut paragraph = Paragraph::new(self.lines);
        if self.wrap {
            paragraph = paragraph.wrap(Wrap { trim: true });
        }
        Clear.render(area, buf);
        paragraph.block(block).render(area, buf);
    }
}
