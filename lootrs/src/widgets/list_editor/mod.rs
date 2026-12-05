//! Editor for list and `KEY=VALUE` fields, on top of the form.

use lootrs_tui_ui::{
    atoms::{hints::hint_line, input::input_spans, popup::centered},
    tokens::theme::{self, Tone},
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Clear, List, ListState, Paragraph, StatefulWidget, Widget},
};

use crate::screens::library::form::{Form, ListEditor, Value};

#[cfg(test)]
mod tests;

/// What the list editor shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The field's label.
    pub label: &'static str,
    /// Entries are `KEY=VALUE`.
    pub map: bool,
    /// The entries.
    pub items: Vec<String>,
    /// The selected entry.
    pub selected: usize,
    /// The entry being typed, and its cursor in chars.
    pub input: Option<(String, usize)>,
    /// Why the last entry was refused.
    pub error: Option<String>,
}

/// What `editor` shows for `form`'s focused field.
pub fn props(form: &Form, editor: &ListEditor) -> Props {
    let field = &form.fields[form.focus];
    let items = match &field.value {
        Value::List(items) | Value::Map(items) => items.clone(),
        _ => Vec::new(),
    };
    Props {
        label: field.label,
        map: editor.map,
        items,
        selected: editor.selected,
        input: editor
            .input
            .as_ref()
            .map(|input| (input.text().to_owned(), input.cursor())),
        error: editor.error.clone(),
    }
}

/// Draws `props` in the middle of `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let area = centered(area, 70, 16);
    let hint = if props.map { "KEY=VALUE" } else { "one entry" };
    let block = Block::bordered().title(format!(" {} ({hint} per line) ", props.label));
    let inner = block.inner(area);
    Clear.render(area, buf);
    block.render(area, buf);

    let [list_area, input_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(2)]).areas(inner);
    if props.items.is_empty() {
        hint_line("(empty) press a to add").render(list_area, buf);
    } else {
        let list = List::new(props.items.iter().map(String::as_str))
            .highlight_style(theme::highlight())
            .highlight_symbol("› ");
        let mut state = ListState::default().with_selected(Some(props.selected));
        StatefulWidget::render(list, list_area, buf, &mut state);
    }

    let mut lines = Vec::new();
    if let Some((text, cursor)) = &props.input {
        let mut spans = vec![Span::styled("> ", theme::strong())];
        spans.extend(input_spans(text, *cursor));
        lines.push(Line::from(spans));
    }
    if let Some(error) = &props.error {
        lines.push(Line::from(error.clone()).style(Tone::Error.style()));
    }
    Paragraph::new(lines).render(input_area, buf);
}
