//! Top line: app name, tabs, and what is running.

use lootrs_tui_ui::molecules::header::Header;
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::screens::library::LibraryScreen;

#[cfg(test)]
mod tests;

/// What the header shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The selected tab: 0 games, 1 profiles.
    pub tab: usize,
    /// What is going on: games running, jobs working; empty for nothing.
    pub activity: String,
}

/// What `screen`'s header shows.
pub fn props(screen: &LibraryScreen) -> Props {
    let mut parts = Vec::new();
    if !screen.running.is_empty() {
        parts.push(format!("● {} running", screen.running.len()));
    }
    if screen.jobs > 0 {
        parts.push("working…".to_owned());
    }
    Props {
        tab: screen.tab as usize,
        activity: parts.join("  "),
    }
}

/// Draws `props` in `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    Header {
        name: "lootrs".into(),
        tabs: vec!["1 Games".into(), "2 Profiles".into()],
        selected: props.tab,
        activity: props.activity.clone(),
    }
    .render(area, buf);
}
