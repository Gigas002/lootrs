//! The top line: the app's name, the tabs, and what is going on.

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Tabs, Widget},
};

use crate::tokens::theme::Tone;

#[cfg(test)]
mod tests;

/// Columns the activity takes at the right.
pub const ACTIVITY_WIDTH: u16 = 30;

/// What the header shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// The app's name, reversed at the left.
    pub name: String,
    /// The tab titles.
    pub tabs: Vec<String>,
    /// The selected tab.
    pub selected: usize,
    /// What is going on, right-aligned in the running color; empty for nothing.
    pub activity: String,
}

impl Widget for Header {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let name = format!(" {} ", self.name);
        let width = u16::try_from(name.chars().count()).unwrap_or(u16::MAX);
        let [name_area, tabs_area, activity_area] = Layout::horizontal([
            Constraint::Length(width),
            Constraint::Fill(1),
            Constraint::Length(ACTIVITY_WIDTH),
        ])
        .areas(area);

        Line::from(name).bold().reversed().render(name_area, buf);
        Tabs::new(self.tabs)
            .select(self.selected)
            .highlight_style(Style::new().bold().underlined())
            .divider("│")
            .render(tabs_area, buf);
        Line::from(self.activity)
            .style(Tone::Running.style())
            .right_aligned()
            .render(activity_area, buf);
    }
}
