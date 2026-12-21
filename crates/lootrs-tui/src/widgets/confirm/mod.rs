//! Yes/no dialog.

use lootrs_tui_ui::{atoms::hints::hint_line, molecules::dialog::Dialog};
use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

#[cfg(test)]
mod tests;

/// What the dialog asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The question.
    pub message: String,
}

/// The dialog for `message`: as wide as the question, 30 to 70 columns.
pub fn dialog(props: &Props) -> Dialog<'static> {
    let width = u16::try_from(props.message.chars().count() + 6)
        .unwrap_or(u16::MAX)
        .clamp(30, 70);
    let mut dialog = Dialog::new(
        "confirm",
        width,
        6,
        vec![
            Line::raw(props.message.clone()),
            Line::raw(""),
            hint_line("y yes   n/Esc no"),
        ],
    );
    dialog.strong = true;
    dialog.wrap = true;
    dialog
}

/// Draws `props` over the screen `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    dialog(props).render(area, buf);
}
