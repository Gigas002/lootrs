use super::*;
use crate::{screens::library::Key, testing::screen};

#[test]
fn the_tab_picks_the_list() {
    let (_dir, mut screen) = screen();
    assert!(matches!(LibraryVm::new(&screen).list, List::Games(_)));
    screen.handle_key(Key::Char('2'));
    assert!(matches!(LibraryVm::new(&screen).list, List::Profiles(_)));
}

#[test]
fn dialogs_and_the_form_come_from_the_state() {
    let (_dir, mut screen) = screen();
    let vm = LibraryVm::new(&screen);
    assert_eq!((vm.overlay, vm.form, vm.log), (None, None, None));

    screen.handle_key(Key::Char('?'));
    assert_eq!(LibraryVm::new(&screen).overlay, Some(Overlay::Help));
    screen.handle_key(Key::Esc);

    screen.handle_key(Key::Char('d'));
    assert_eq!(
        LibraryVm::new(&screen).overlay,
        Some(Overlay::Confirm(confirm::Props {
            message: "Delete game `a`? (its logs and files are kept)".into()
        }))
    );
    screen.handle_key(Key::Char('n'));

    screen.handle_key(Key::Char('l'));
    assert!(LibraryVm::new(&screen).log.is_some());

    screen.handle_key(Key::Char('e'));
    let vm = LibraryVm::new(&screen);
    assert_eq!(vm.form.map(|form| form.title), Some("edit game `a`".into()));
    assert_eq!(vm.editor, None);
}
