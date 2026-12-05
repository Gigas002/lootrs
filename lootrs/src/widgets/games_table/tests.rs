use super::*;
use crate::testing::screen;

#[test]
fn rows_carry_runner_and_problems() {
    let (_dir, screen) = screen();
    let props = props(&screen);
    assert_eq!(props.warning, None);
    let names: Vec<_> = props.rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(props.rows[0].runner, "native");
    assert_eq!(props.rows[0].tone, Tone::Plain);
}
