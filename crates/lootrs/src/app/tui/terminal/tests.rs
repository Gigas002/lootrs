use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;

#[test]
fn key_mapping() {
    let event = |code, modifiers| KeyEvent::new(code, modifiers);

    assert_eq!(
        key(event(KeyCode::Char('a'), KeyModifiers::NONE)),
        Some(Key::Char('a'))
    );
    assert_eq!(
        key(event(KeyCode::Char('S'), KeyModifiers::CONTROL)),
        Some(Key::Ctrl('s'))
    );
    assert_eq!(
        key(event(KeyCode::Enter, KeyModifiers::NONE)),
        Some(Key::Enter)
    );
    assert_eq!(key(event(KeyCode::F(1), KeyModifiers::NONE)), None);
}
