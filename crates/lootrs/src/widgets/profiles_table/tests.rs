use super::*;
use crate::testing::screen;

#[test]
fn rows_count_games_and_show_prefixes() {
    let (_dir, screen) = screen();
    let props = props(&screen);
    let rows: Vec<_> = props
        .rows
        .iter()
        .map(|row| (row.name.as_str(), row.games, row.prefix.as_str()))
        .collect();
    assert_eq!(rows, [("n", 2, "-"), ("w", 0, "/pfx/w")]);
}
