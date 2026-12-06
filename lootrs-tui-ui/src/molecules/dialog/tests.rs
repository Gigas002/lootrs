use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, widgets::Widget};

use super::*;

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn it_sits_in_the_middle_over_what_is_there() {
    let mut buf = Buffer::filled(Rect::new(0, 0, 20, 7), ratatui::buffer::Cell::new("x"));
    Dialog::new("q", 10, 3, vec!["hi".into()]).render(buf.area, &mut buf);
    assert_eq!(row(&buf, 2), "xxxxx┌ q ─────┐xxxxx");
    assert_eq!(row(&buf, 3), "xxxxx│hi      │xxxxx");
    assert_eq!(row(&buf, 4), "xxxxx└────────┘xxxxx");
}

#[test]
fn a_strong_dialog_is_bold_and_wraps() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 10, 5));
    let mut dialog = Dialog::new("q", 10, 5, vec!["aaa bbb ccc".into()]);
    dialog.strong = true;
    dialog.wrap = true;
    dialog.render(buf.area, &mut buf);
    assert!(buf[(0, 0)].modifier.contains(Modifier::BOLD));
    assert_eq!(row(&buf, 1), "│aaa bbb │");
    assert_eq!(row(&buf, 2), "│ccc     │");
}
