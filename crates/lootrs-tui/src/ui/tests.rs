use std::collections::BTreeMap;

use lootrs_core::process::Owner;

use super::*;
use crate::testing::{FakeWork, ScriptedTerminal, screen};

fn running(game: &str) -> BTreeMap<Owner, Running> {
    BTreeMap::from([(
        Owner::Game(game.into()),
        Running {
            procs: 1,
            commands: vec!["game.exe".into()],
        },
    )])
}

#[test]
fn it_draws_each_turn_and_quits_on_q() {
    let (_dir, mut screen) = screen();
    let mut terminal = ScriptedTerminal::new([Key::Char('j'), Key::Char('q')]);
    let mut work = FakeWork::default();
    run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )
    .unwrap();
    assert_eq!(terminal.frames.len(), 2, "a draw before each key");
    assert_eq!(screen.selected(), 1);
    assert!(work.started.is_empty());
}

#[test]
fn jobs_start_and_their_results_come_back() {
    let (_dir, mut screen) = screen();
    let mut terminal = ScriptedTerminal::new([Key::Enter, Key::Char('q')]);
    let mut work = FakeWork {
        replies: vec![Update::JobDone(Ok("started `a`".into()))],
        ..FakeWork::default()
    };
    run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )
    .unwrap();
    assert_eq!(
        work.started,
        [Job::Run {
            game: "a".into(),
            debug: false
        }]
    );
    assert!(terminal.frames[0].contains("1 Games"));
    assert!(
        terminal.frames[1].contains("started `a`"),
        "{}",
        terminal.frames[1]
    );
    assert_eq!(screen.jobs, 0);
}

#[test]
fn scans_show_what_runs() {
    let (_dir, mut screen) = screen();
    let mut terminal = ScriptedTerminal::new([Key::Char('j'), Key::Char('q')]);
    let mut work = FakeWork {
        replies: vec![Update::Scan(running("a"))],
        ..FakeWork::default()
    };
    run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )
    .unwrap();
    assert!(terminal.frames[1].contains("running: game.exe (1 procs)"));
}

#[test]
fn foreground_commands_run_with_the_terminal_handed_over() {
    let (_dir, mut screen) = screen();
    let keys = [Key::Tab, Key::Char('j'), Key::Char('i'), Key::Char('q')];
    let mut terminal = ScriptedTerminal::new(keys);
    let mut work = FakeWork::default();
    run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )
    .unwrap();
    assert_eq!(
        work.foreground,
        [Foreground::Init {
            profile: "w".into()
        }]
    );
    assert_eq!(terminal.suspended, 1);
}

#[test]
fn a_broken_terminal_ends_the_loop() {
    let (_dir, mut screen) = screen();
    let mut terminal = ScriptedTerminal::new([Key::Char('j')]);
    let mut work = FakeWork::default();
    let err = run(
        &mut screen,
        Ports {
            terminal: &mut terminal,
            work: &mut work,
        },
    )
    .unwrap_err();
    assert_eq!(err.to_string(), "no more keys");
}
