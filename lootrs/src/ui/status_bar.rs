//! Bottom lines: the last message and the keys for the current screen.

use lootrs_tui_ui::{molecules::status_bar::StatusBar, tokens::theme::Tone};
use ratatui::{Frame, layout::Rect};

use crate::app::tui::{Tab, Tui};

pub fn render(frame: &mut Frame, area: Rect, tui: &Tui) {
    let message = tui.status.as_ref().map(|status| {
        let tone = if status.error {
            Tone::Error
        } else {
            Tone::Plain
        };
        (status.text.clone(), tone)
    });
    frame.render_widget(
        StatusBar {
            message,
            hints: hints(tui).to_owned(),
        },
        area,
    );
}

fn hints(tui: &Tui) -> &'static str {
    match (&tui.form, tui.tab) {
        (Some(form), _) if form.editor.is_some() => {
            " a add  ⏎ edit  d delete  J/K reorder  Esc done"
        }
        (Some(_), _) => " ↑↓ field  ←→/space change  ⏎ edit list  Ctrl-S save  Esc cancel",
        (None, Tab::Games) => {
            " ⏎ run  D debug run  s stop  a add  e edit  d delete  l log  K killall  ? help  q quit"
        }
        (None, Tab::Profiles) => {
            " i init  t tricks  x execute  a add  e edit  d delete  l log  ? help  q quit"
        }
    }
}
