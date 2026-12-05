//! Profiles tab: one row per profile with its runner, games and prefix.

use liblootrs::{model::Severity, store};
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
    let profiles_dir = store::profiles_dir(&tui.settings.dirs.config);
    let broken: Vec<_> = tui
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

    let content = if tui.catalog.profiles.is_empty() {
        Content::Placeholder(" no profiles — press a to add one".into())
    } else {
        let rows = tui.catalog.profiles.iter().map(|profile| {
            let games = tui
                .catalog
                .games
                .iter()
                .filter(|game| game.profile == profile.name)
                .count();
            let issues = tui.profile_issues.get(&profile.name);
            let worst = issues
                .into_iter()
                .flatten()
                .min_by_key(|issue| match issue.severity {
                    Severity::Error => 0,
                    Severity::Warning => 1,
                });
            let (tone, text) = match worst {
                Some(issue) if issue.severity == Severity::Error => {
                    (Tone::Error, issue.message.clone())
                }
                Some(issue) => (Tone::Warning, issue.message.clone()),
                None => (Tone::Plain, String::new()),
            };
            let prefix = profile
                .prefix
                .as_deref()
                .map_or("-".into(), |prefix| prefix.display().to_string());
            vec![
                marker(tone),
                Span::raw(profile.name.clone()),
                Span::raw(profile.runner.as_str()),
                Span::raw(games.to_string()),
                Span::raw(prefix),
                note(text, tone),
            ]
        });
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
            rows: rows.collect(),
            selected: tui.selected(),
        }
    };
    frame.render_widget(
        Panel {
            title: "profiles".into(),
            warning,
            content,
        },
        area,
    );
}
