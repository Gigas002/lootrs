//! A bordered panel: a table with a selected row, lines, or a placeholder, with a
//! warning in its bottom border.

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, Cell, Paragraph, Row, StatefulWidget, Table, TableState, Widget},
};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// What a panel holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Content<'a> {
    /// A dim line, when there is nothing to show.
    Placeholder(String),
    /// Lines, top to bottom.
    Lines(Vec<Line<'a>>),
    /// A table.
    Table {
        /// The column titles, bold.
        header: Vec<&'static str>,
        /// The column widths.
        widths: Vec<Constraint>,
        /// The rows, a span per cell.
        rows: Vec<Vec<Span<'a>>>,
        /// The highlighted row.
        selected: usize,
    },
}

/// What a panel shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel<'a> {
    /// In the top border.
    pub title: String,
    /// In the bottom border, in the error color.
    pub warning: Option<String>,
    /// Inside.
    pub content: Content<'a>,
}

impl Widget for Panel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut block = Block::bordered().title(format!(" {} ", self.title));
        if let Some(warning) = self.warning {
            block = block.title_bottom(Line::from(format!(" ⚠ {warning} ")).red());
        }
        match self.content {
            Content::Placeholder(text) => Paragraph::new(text.dim()).block(block).render(area, buf),
            Content::Lines(lines) => Paragraph::new(lines).block(block).render(area, buf),
            Content::Table {
                header,
                widths,
                rows,
                selected,
            } => {
                let rows = rows
                    .into_iter()
                    .map(|cells| Row::new(cells.into_iter().map(Cell::from)));
                let table = Table::new(rows, widths)
                    .header(Row::new(header).bold())
                    .row_highlight_style(theme::highlight())
                    .block(block);
                let mut state = TableState::default().with_selected(Some(selected));
                StatefulWidget::render(table, area, buf, &mut state);
            }
        }
    }
}
