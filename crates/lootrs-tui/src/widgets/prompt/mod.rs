//! One-line text prompt (tricks verbs, execute path).

use lootrs_tui_ui::{
    atoms::{hints::hint_line, input::input_spans},
    molecules::dialog::Dialog,
};
use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

#[cfg(test)]
mod tests;

/// What the prompt shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Its title.
    pub title: String,
    /// What to type.
    pub hint: String,
    /// What was typed.
    pub text: String,
    /// The cursor, in chars.
    pub cursor: usize,
}

/// Draws `props` over the screen `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    Dialog::new(
        props.title.clone(),
        76,
        6,
        vec![
            hint_line(props.hint.clone()),
            Line::from(input_spans(&props.text, props.cursor)),
            Line::raw(""),
            hint_line("⏎ ok   Esc cancel"),
        ],
    )
    .render(area, buf);
}
