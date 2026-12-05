//! A one-line text input, drawn with a block cursor.

use ratatui::text::Span;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// `text` with a block cursor at char `cursor` (a space past the end).
pub fn input_spans(text: &str, cursor: usize) -> Vec<Span<'static>> {
    let before: String = text.chars().take(cursor).collect();
    let at: String = text.chars().nth(cursor).map_or(" ".into(), String::from);
    let after: String = text.chars().skip(cursor + 1).collect();
    vec![
        Span::raw(before),
        Span::styled(at, theme::highlight()),
        Span::raw(after),
    ]
}
