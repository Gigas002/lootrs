//! Key reference.

use lootrs_tui_ui::molecules::help::Help;
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

#[cfg(test)]
mod tests;

/// Every key, by section.
pub const KEYS: &[(&str, &str)] = &[
    ("Tab, 1, 2", "switch between games and profiles"),
    ("↑↓ j k, g G", "move"),
    ("l / L", "toggle the log pane / open the log in $PAGER"),
    ("a e d", "add / edit / delete"),
    ("R", "reload games and profiles from disk"),
    ("K", "kill everything lootrs started"),
    ("q, Ctrl-C", "quit (running games keep running)"),
    ("", ""),
    ("Games", ""),
    ("⏎ / D", "run / run with debug logging"),
    ("s", "stop"),
    ("", ""),
    ("Profiles", ""),
    ("i", "create or update the prefix"),
    ("t", "winetricks"),
    ("x", "execute a program in the prefix"),
    ("", ""),
    ("Forms", ""),
    ("↑↓ Tab", "move between fields"),
    ("←→ space", "change a choice or toggle"),
    ("⏎", "edit a list (a add, d delete, J/K reorder)"),
    ("Ctrl-S / Esc", "save / cancel"),
];

/// Draws the key reference over the screen `area`.
pub fn render(area: Rect, buf: &mut Buffer) {
    Help {
        rows: KEYS,
        footer: "any key closes; files can also be edited by hand",
        width: 64,
    }
    .render(area, buf);
}
