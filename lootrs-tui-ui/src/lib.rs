//! lootrs's terminal design system, on `ratatui`: the look and the reusable pieces, taking
//! plain values (text, a cursor position, a few flags). It knows nothing of games.
//!
//! Three levels, each built from those below: [`tokens`] (the theme), [`atoms`] (spans and
//! lines: a text input, a marker, key hints, a centred area), [`molecules`] (the header,
//! the status lines, a panel, a dialog, the key reference).

pub mod atoms;
pub mod molecules;
pub mod tokens;
