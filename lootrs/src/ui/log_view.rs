//! Tail of the selected game's (or profile's) latest run log.

use lootrs_tui_ui::molecules::panel::{Content, Panel};
use ratatui::{Frame, layout::Rect, text::Line};

use crate::app::tui::LogPane;

pub fn render(frame: &mut Frame, area: Rect, pane: &LogPane) {
    let (title, content) = match &pane.path {
        Some(path) => {
            let visible = usize::from(area.height.saturating_sub(2));
            let skip = pane.lines.len().saturating_sub(visible);
            let lines: Vec<Line> = pane.lines[skip..]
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
    frame.render_widget(
        Panel {
            title,
            warning: None,
            content,
        },
        area,
    );
}
