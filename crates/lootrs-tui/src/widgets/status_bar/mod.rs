//! Bottom lines: the last message and the keys for the current screen.

use lootrs_tui_ui::{molecules::status_bar::StatusBar, tokens::theme::Tone};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::screens::library::{LibraryScreen, Tab};

#[cfg(test)]
mod tests;

/// What the status lines show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The last message, and whether it reports a failure.
    pub message: Option<(String, bool)>,
    /// The keys of the current screen.
    pub hints: &'static str,
}

/// What `screen`'s status lines show.
pub fn props(screen: &LibraryScreen) -> Props {
    Props {
        message: screen
            .status
            .as_ref()
            .map(|status| (status.text.clone(), status.error)),
        hints: hints(screen),
    }
}

/// Draws `props` in `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    StatusBar {
        message: props.message.as_ref().map(|(text, error)| {
            let tone = if *error { Tone::Error } else { Tone::Plain };
            (text.clone(), tone)
        }),
        hints: props.hints.to_owned(),
    }
    .render(area, buf);
}

fn hints(screen: &LibraryScreen) -> &'static str {
    match (&screen.form, screen.tab) {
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
