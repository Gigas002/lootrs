//! Game and profile forms. Fields the selected runner ignores are dimmed, not hidden.

use lootrs_tui_ui::{
    atoms::input::input_spans,
    tokens::theme::{self, Tone},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Widget},
};

use crate::screens::library::form::{Field, Form, Value};

#[cfg(test)]
mod tests;

const LABEL_WIDTH: usize = 20;

/// A field's value as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shown {
    /// Text being typed, with its cursor.
    Input {
        /// The text.
        text: String,
        /// The cursor, in chars.
        cursor: usize,
    },
    /// An empty text's placeholder.
    Placeholder(String),
    /// Text.
    Text(String),
    /// A choice; focused, it shows its arrows.
    Choice {
        /// The chosen option.
        value: String,
        /// Whether the field has the focus.
        focused: bool,
    },
    /// A toggle.
    Toggle(bool),
    /// A list or map; focused, it shows how to edit it.
    List {
        /// The entries.
        items: Vec<String>,
        /// Whether the field has the focus.
        focused: bool,
    },
}

/// One field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its label.
    pub label: &'static str,
    /// Whether it has the focus.
    pub focused: bool,
    /// Its value.
    pub value: Shown,
    /// It can't be changed (a name when editing).
    pub read_only: bool,
    /// The runner that ignores it, when it does; the row is dimmed.
    pub ignored_for: Option<String>,
    /// Whether it applies to the runner (an unknown runner: yes).
    pub applies: bool,
}

/// What the form shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Its title.
    pub title: String,
    /// The fields.
    pub rows: Vec<Row>,
    /// Why the last save was refused.
    pub errors: Vec<String>,
    /// The focused field, kept in view.
    pub focus: usize,
}

/// What `form` shows.
pub fn props(form: &Form) -> Props {
    let runner = form.runner();
    let rows = form
        .fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let focused = index == form.focus;
            let applies = form.applies(field);
            Row {
                label: field.label,
                focused,
                value: shown(field, focused),
                read_only: field.read_only,
                ignored_for: runner.filter(|_| !applies).map(|runner| runner.to_string()),
                applies,
            }
        })
        .collect();
    Props {
        title: form.title(),
        rows,
        errors: form.errors.clone(),
        focus: form.focus,
    }
}

fn shown(field: &Field, focused: bool) -> Shown {
    match &field.value {
        Value::Text(input) if focused && !field.read_only => Shown::Input {
            text: input.text().to_owned(),
            cursor: input.cursor(),
        },
        Value::Text(input) if input.text().is_empty() => {
            Shown::Placeholder(field.placeholder.clone())
        }
        Value::Text(input) => Shown::Text(input.text().to_owned()),
        Value::Choice { options, selected } => Shown::Choice {
            value: options.get(*selected).cloned().unwrap_or_default(),
            focused,
        },
        Value::Toggle(on) => Shown::Toggle(*on),
        Value::List(items) | Value::Map(items) => Shown::List {
            items: items.clone(),
            focused,
        },
    }
}

/// Draws `props` over `area`, scrolled so the focused field shows.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let mut lines: Vec<Line> = Vec::new();
    for row in &props.rows {
        let mut spans = vec![Span::styled(
            format!(
                "{} {:<LABEL_WIDTH$}",
                if row.focused { "›" } else { " " },
                row.label
            ),
            if row.focused {
                theme::strong()
            } else {
                Style::new()
            },
        )];
        spans.extend(value_spans(&row.value));
        if row.read_only {
            spans.push(" (can't be renamed)".dim());
        }
        if let Some(runner) = &row.ignored_for {
            spans.push(format!("  (ignored for {runner})").dim());
        }
        let mut line = Line::from(spans);
        if !row.applies {
            line = line.patch_style(theme::dim());
        }
        lines.push(line);
    }

    if !props.errors.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::from("not saved:").style(Tone::Error.style()).bold());
        for error in &props.errors {
            lines.push(Line::from(format!("  {error}")).style(Tone::Error.style()));
        }
    }

    // Keep the focused field visible.
    let visible = area.height.saturating_sub(2);
    let focus = u16::try_from(props.focus).unwrap_or(u16::MAX);
    let scroll = (focus + 1).saturating_sub(visible);

    Clear.render(area, buf);
    Paragraph::new(lines)
        .scroll((scroll, 0))
        .block(Block::bordered().title(format!(" {} ", props.title)).bold())
        .render(area, buf);
}

fn value_spans(value: &Shown) -> Vec<Span<'static>> {
    match value {
        Shown::Input { text, cursor } => input_spans(text, *cursor),
        Shown::Placeholder(text) => vec![Span::styled(text.clone(), theme::placeholder())],
        Shown::Text(text) => vec![Span::raw(text.clone())],
        Shown::Choice { value, focused } => {
            if *focused {
                vec![Span::styled(format!("‹ {value} ›"), theme::accent())]
            } else {
                vec![Span::raw(value.clone())]
            }
        }
        Shown::Toggle(on) => vec![Span::raw(if *on { "[x]" } else { "[ ]" })],
        Shown::List { items, focused } => {
            let mut spans = if items.is_empty() {
                vec![Span::styled("(none)", theme::dim())]
            } else {
                vec![Span::raw(items.join("  "))]
            };
            if *focused {
                spans.push(Span::styled("  ⏎ edit", theme::accent()));
            }
            spans
        }
    }
}
