use super::*;
use crate::{screens::library::Key, testing::screen};

#[test]
fn a_profile_form_marks_what_its_runner_ignores() {
    let (_dir, mut screen) = screen();
    screen.handle_key(Key::Tab);
    screen.handle_key(Key::Char('e'));
    let props = props(screen.form.as_ref().unwrap());
    assert_eq!(props.title, "edit profile `n`");
    let name = &props.rows[0];
    assert!(name.read_only);
    let ignored: Vec<_> = props
        .rows
        .iter()
        .filter(|row| row.ignored_for.as_deref() == Some("native"))
        .map(|row| row.label)
        .collect();
    assert!(ignored.contains(&"prefix"), "{ignored:?}");
    assert!(
        props
            .rows
            .iter()
            .all(|row| row.applies == row.ignored_for.is_none())
    );
}
