//! One-line text prompt (tricks verbs, execute path).

use lootrs_tui_ui::{
    atoms::{hints::hint_line, input::input_spans},
    molecules::dialog::Dialog,
};
use ratatui::{Frame, layout::Rect, text::Line};

use crate::app::tui::form::Input;

pub fn render(frame: &mut Frame, area: Rect, title: &str, hint: &str, input: &Input) {
    frame.render_widget(
        Dialog::new(
            title,
            76,
            6,
            vec![
                hint_line(hint),
                Line::from(input_spans(input.text(), input.cursor())),
                Line::raw(""),
                hint_line("⏎ ok   Esc cancel"),
            ],
        ),
        area,
    );
}
