//! A row's marker column and its note, in a tone.

use ratatui::text::Span;

use crate::tokens::theme::Tone;

#[cfg(test)]
mod tests;

/// The marker column: `●` for something running, `⚠` for an error or a warning, a space
/// otherwise; in the tone's color.
pub fn marker(tone: Tone) -> Span<'static> {
    match tone {
        Tone::Plain => Span::raw(" "),
        Tone::Running => Span::styled("●", tone.style()),
        Tone::Error | Tone::Warning => Span::styled("⚠", tone.style()),
    }
}

/// `text` in the tone's color.
pub fn note(text: impl Into<String>, tone: Tone) -> Span<'static> {
    match tone {
        Tone::Plain => Span::raw(text.into()),
        _ => Span::styled(text.into(), tone.style()),
    }
}
