//! Tail of the selected game's (or profile's) latest run log.

use std::path::PathBuf;

use lootrs_tui_ui::molecules::panel::{Content, Panel};
use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

use crate::screens::library::LogPane;

#[cfg(test)]
mod tests;

/// What the log pane shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The log; `None` before any run.
    pub path: Option<PathBuf>,
    /// Its last lines; those that fit are drawn.
    pub lines: Vec<String>,
}

/// What `pane` shows.
pub fn props(pane: &LogPane) -> Props {
    Props {
        path: pane.path.clone(),
        lines: pane.lines.clone(),
    }
}

/// Draws `props` in `area`: the lines that fit, the last at the bottom.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let (title, content) = match &props.path {
        Some(path) => {
            let visible = usize::from(area.height.saturating_sub(2));
            let skip = props.lines.len().saturating_sub(visible);
            let lines: Vec<Line> = props.lines[skip..]
                .iter()
                .map(|line| Line::raw(line.as_str()))
                .collect();
            (
                format!("log: {} (L opens it)", path.display()),
                Content::Lines(lines),
            )
        }
        None => (
            "log".to_owned(),
            Content::Placeholder(" no logs yet".into()),
        ),
    };
    Panel {
        title,
        warning: None,
        content,
    }
    .render(area, buf);
}
