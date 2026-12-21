//! Games tab: one row per game with its profile, runner and state.

use lootrs_core::{model::Severity, process::Owner, store};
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

/// One game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its name.
    pub name: String,
    /// Its profile.
    pub profile: String,
    /// The profile's runner; `?` for a missing profile.
    pub runner: String,
    /// What runs, or its first error; empty when neither.
    pub state: String,
    /// Running, an error, or plain.
    pub tone: Tone,
}

/// What the games tab shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Why `games.toml` didn't load.
    pub warning: Option<String>,
    /// The games; none shows how to add one.
    pub rows: Vec<Row>,
    /// The selected row.
    pub selected: usize,
}

/// What `screen`'s games tab shows.
pub fn props(screen: &LibraryScreen) -> Props {
    let games_path = store::games_path(&screen.settings.dirs.config);
    let warning = screen
        .catalog
        .load_errors
        .iter()
        .find(|err| err.path() == Some(games_path.as_path()))
        .map(|err| format!("games.toml: {}", err.detail()));
    let rows = screen
        .catalog
        .games
        .iter()
        .map(|game| {
            let runner = screen
                .catalog
                .profile(&game.profile)
                .map_or("?", |profile| profile.runner.as_str());
            let error = screen
                .game_issues
                .get(&game.name)
                .into_iter()
                .flatten()
                .chain(
                    screen
                        .profile_issues
                        .get(&game.profile)
                        .into_iter()
                        .flatten(),
                )
                .find(|issue| issue.severity == Severity::Error);
            let (tone, state) = match (screen.running.get(&Owner::Game(game.name.clone())), error) {
                (Some(running), _) => (
                    Tone::Running,
                    format!(
                        "running: {} ({} procs)",
                        running.commands.join(", "),
                        running.procs
                    ),
                ),
                (None, Some(issue)) => (Tone::Error, issue.message.clone()),
                (None, None) => (Tone::Plain, String::new()),
            };
            Row {
                name: game.name.clone(),
                profile: game.profile.clone(),
                runner: runner.to_owned(),
                state,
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
        Content::Placeholder(" no games — press a to add one".into())
    } else {
        Content::Table {
            header: vec!["", "NAME", "PROFILE", "RUNNER", "STATE"],
            widths: vec![
                Constraint::Length(1),
                Constraint::Fill(2),
                Constraint::Fill(1),
                Constraint::Length(6),
                Constraint::Fill(4),
            ],
            rows: props
                .rows
                .iter()
                .map(|row| {
                    vec![
                        marker(row.tone),
                        Span::raw(row.name.clone()),
                        Span::raw(row.profile.clone()),
                        Span::raw(row.runner.clone()),
                        note(row.state.clone(), row.tone),
                    ]
                })
                .collect(),
            selected: props.selected,
        }
    };
    Panel {
        title: "games".into(),
        warning: props.warning.clone(),
        content,
    }
    .render(area, buf);
}
