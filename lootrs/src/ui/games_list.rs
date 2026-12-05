//! Games tab: one row per game with its profile, runner and state.

use liblootrs::{model::Severity, process::Owner, store};
use lootrs_tui_ui::{
    atoms::marker::{marker, note},
    molecules::panel::{Content, Panel},
    tokens::theme::Tone,
};
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    text::Span,
};

use crate::app::tui::Tui;

pub fn render(frame: &mut Frame, area: Rect, tui: &Tui) {
    let games_path = store::games_path(&tui.settings.dirs.config);
    let warning = tui
        .catalog
        .load_errors
        .iter()
        .find(|err| err.path() == Some(games_path.as_path()))
        .map(|err| format!("games.toml: {}", err.detail()));

    let content = if tui.catalog.games.is_empty() {
        Content::Placeholder(" no games — press a to add one".into())
    } else {
        let rows = tui.catalog.games.iter().map(|game| {
            let runner = tui
                .catalog
                .profile(&game.profile)
                .map_or("?", |profile| profile.runner.as_str());
            let issues = tui.game_issues.get(&game.name);
            let error = issues
                .into_iter()
                .flatten()
                .chain(tui.profile_issues.get(&game.profile).into_iter().flatten())
                .find(|issue| issue.severity == Severity::Error);

            let (tone, state) = match (tui.running.get(&Owner::Game(game.name.clone())), error) {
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
            vec![
                marker(tone),
                Span::raw(game.name.clone()),
                Span::raw(game.profile.clone()),
                Span::raw(runner),
                note(state, tone),
            ]
        });
        Content::Table {
            header: vec!["", "NAME", "PROFILE", "RUNNER", "STATE"],
            widths: vec![
                Constraint::Length(1),
                Constraint::Fill(2),
                Constraint::Fill(1),
                Constraint::Length(6),
                Constraint::Fill(4),
            ],
            rows: rows.collect(),
            selected: tui.selected(),
        }
    };
    frame.render_widget(
        Panel {
            title: "games".into(),
            warning,
            content,
        },
        area,
    );
}
