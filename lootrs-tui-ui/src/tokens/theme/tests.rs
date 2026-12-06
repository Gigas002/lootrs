use ratatui::style::{Color, Modifier};

use super::*;

#[test]
fn tones_have_their_colors() {
    assert_eq!(Tone::Plain.style(), Style::new());
    assert_eq!(Tone::Running.style().fg, Some(Color::Green));
    assert_eq!(Tone::Error.style().fg, Some(Color::Red));
    assert_eq!(Tone::Warning.style().fg, Some(Color::Yellow));
}

#[test]
fn styles_carry_their_modifiers() {
    assert_eq!(accent().fg, Some(ACCENT));
    assert!(dim().add_modifier.contains(Modifier::DIM));
    assert!(
        placeholder()
            .add_modifier
            .contains(Modifier::DIM | Modifier::ITALIC)
    );
    assert!(strong().add_modifier.contains(Modifier::BOLD));
    assert!(highlight().add_modifier.contains(Modifier::REVERSED));
}
