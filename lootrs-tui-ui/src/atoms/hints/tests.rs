use ratatui::style::Modifier;

use super::*;

#[test]
fn hints_are_dim() {
    let line = hint_line("q quit");
    assert_eq!(line.to_string(), "q quit");
    assert!(line.style.add_modifier.contains(Modifier::DIM));
}
