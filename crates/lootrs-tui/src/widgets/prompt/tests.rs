use ratatui::buffer::Buffer;

use super::*;

#[test]
fn it_shows_the_hint_and_the_text() {
    let props = Props {
        title: "tricks".into(),
        hint: "verbs".into(),
        text: "dxvk".into(),
        cursor: 4,
    };
    let mut buf = Buffer::empty(Rect::new(0, 0, 40, 6));
    render(&props, buf.area, &mut buf);
    let row = |y| -> String { (0..40).map(|x| buf[(x, y)].symbol()).collect() };
    assert!(row(0).contains(" tricks "));
    assert!(row(1).contains("verbs"));
    assert!(row(2).contains("dxvk"));
}
