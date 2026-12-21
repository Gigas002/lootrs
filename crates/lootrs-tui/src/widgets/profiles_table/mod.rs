//! Profiles tab: one row per profile with its runner, games and prefix.

use lootrs_core::{model::Severity, store};
use lootrs_tui_ui::{
    atoms::marker::{marker, note},
    molecules::panel::{Content, Panel},
    tokens::theme::Tone,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    text::Span,
    widgets::Widget,
};

use crate::screens::library::LibraryScreen;

#[cfg(test)]
mod tests;

/// One profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its name.
    pub name: String,
    /// Its runner.
    pub runner: String,
    /// How many games use it.
    pub games: usize,
    /// Its prefix; `-` for none.
    pub prefix: String,
    /// Its worst issue; empty when none.
    pub note: String,
    /// An error, a warning, or plain.
    pub tone: Tone,
}

/// What the profiles tab shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The first profile file that didn't load, and how many more.
    pub warning: Option<String>,
    /// The profiles; none shows how to add one.
    pub rows: Vec<Row>,
    /// The selected row.
    pub selected: usize,
}

/// What `screen`'s profiles tab shows.
pub fn props(screen: &LibraryScreen) -> Props {
    let profiles_dir = store::profiles_dir(&screen.settings.dirs.config);
    let broken: Vec<_> = screen
        .catalog
        .load_errors
        .iter()
        .filter(|err| {
            err.path()
                .is_some_and(|path| path.starts_with(&profiles_dir))
        })
        .collect();
    let warning = broken.first().map(|first| {
        let file = first
            .path()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let more = match broken.len() {
            1 => String::new(),
            n => format!(" (+{} more)", n - 1),
        };
        format!("{file}: {}{more}", first.detail())
    });
    let rows = screen
        .catalog
        .profiles
        .iter()
        .map(|profile| {
            let games = screen
                .catalog
                .games
                .iter()
                .filter(|game| game.profile == profile.name)
                .count();
            let worst = screen
                .profile_issues
                .get(&profile.name)
                .into_iter()
                .flatten()
                .min_by_key(|issue| match issue.severity {
                    Severity::Error => 0,
                    Severity::Warning => 1,
                });
            let (tone, note) = match worst {
                Some(issue) if issue.severity == Severity::Error => {
                    (Tone::Error, issue.message.clone())
                }
                Some(issue) => (Tone::Warning, issue.message.clone()),
                None => (Tone::Plain, String::new()),
            };
            Row {
                name: profile.name.clone(),
                runner: profile.runner.as_str().to_owned(),
                games,
                prefix: profile
                    .prefix
                    .as_deref()
                    .map_or("-".into(), |prefix| prefix.display().to_string()),
                note,
                tone,
            }
        })
        .collect();
    Props {
        warning,
        rows,
        selected: screen.selected(),
    }
}

/// Draws `props` in `area`.
pub fn render(props: &Props, area: Rect, buf: &mut Buffer) {
    let content = if props.rows.is_empty() {
        Content::Placeholder(" no profiles — press a to add one".into())
    } else {
        Content::Table {
            header: vec!["", "NAME", "RUNNER", "GAMES", "PREFIX", "NOTES"],
            widths: vec![
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(6),
                Constraint::Length(5),
                Constraint::Fill(2),
                Constraint::Fill(2),
            ],
            rows: props
                .rows
                .iter()
                .map(|row| {
                    vec![
                        marker(row.tone),
                        Span::raw(row.name.clone()),
                        Span::raw(row.runner.clone()),
                        Span::raw(row.games.to_string()),
                        Span::raw(row.prefix.clone()),
                        note(row.note.clone(), row.tone),
                    ]
                })
                .collect(),
            selected: props.selected,
        }
    };
    Panel {
        title: "profiles".into(),
        warning: props.warning.clone(),
        content,
    }
    .render(area, buf);
}
