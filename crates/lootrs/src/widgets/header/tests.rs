use std::collections::BTreeMap;

use lootrs_core::process::Owner;

use super::*;
use crate::{screens::library::Running, testing::screen};

#[test]
fn activity_counts_running_games_and_jobs() {
    let (_dir, mut screen) = screen();
    assert_eq!(props(&screen).activity, "");
    screen.running = BTreeMap::from([(
        Owner::Game("a".into()),
        Running {
            procs: 1,
            commands: vec![],
        },
    )]);
    screen.jobs = 2;
    assert_eq!(props(&screen).activity, "● 1 running  working…");
}
