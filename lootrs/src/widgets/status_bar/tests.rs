use super::*;
use crate::{screens::library::Key, testing::screen};

#[test]
fn hints_follow_the_screen() {
    let (_dir, mut screen) = screen();
    assert!(props(&screen).hints.contains("⏎ run"));
    screen.handle_key(Key::Tab);
    assert!(props(&screen).hints.contains("i init"));
    screen.handle_key(Key::Char('e'));
    assert!(props(&screen).hints.contains("Ctrl-S save"));
}

#[test]
fn an_error_is_flagged() {
    let (_dir, mut screen) = screen();
    screen.handle_key(Key::Char('s'));
    assert_eq!(
        props(&screen).message,
        Some(("`a` is not running".into(), true))
    );
}
