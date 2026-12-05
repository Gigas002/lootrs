//! Top line: app name, tabs, and what is running.

use lootrs_tui_ui::molecules::header::Header;
use ratatui::{Frame, layout::Rect};

use crate::app::tui::Tui;

pub fn render(frame: &mut Frame, area: Rect, tui: &Tui) {
    let mut parts = Vec::new();
    if !tui.running.is_empty() {
        parts.push(format!("● {} running", tui.running.len()));
    }
    if tui.jobs > 0 {
        parts.push("working…".to_owned());
    }
    frame.render_widget(
        Header {
            name: "lootrs".into(),
            tabs: vec!["1 Games".into(), "2 Profiles".into()],
            selected: tui.tab as usize,
            activity: parts.join("  "),
        },
        area,
    );
}
