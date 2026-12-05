//! Yes/no dialog.

use lootrs_tui_ui::{atoms::hints::hint_line, molecules::dialog::Dialog};
use ratatui::{Frame, layout::Rect, text::Line};

pub fn render(frame: &mut Frame, area: Rect, message: &str) {
    let width = u16::try_from(message.chars().count() + 6)
        .unwrap_or(u16::MAX)
        .clamp(30, 70);
    let mut dialog = Dialog::new(
        "confirm",
        width,
        6,
        vec![
            Line::raw(message),
            Line::raw(""),
            hint_line("y yes   n/Esc no"),
        ],
    );
    dialog.strong = true;
    dialog.wrap = true;
    frame.render_widget(dialog, area);
}
