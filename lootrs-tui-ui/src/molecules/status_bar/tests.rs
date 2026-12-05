use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

use super::*;

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width)
        .map(|x| buf[(x, y)].symbol())
        .collect::<String>()
        .trim_end()
        .into()
}

#[test]
fn it_shows_the_message_and_the_keys() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 2));
    StatusBar {
        message: Some(("failed".into(), Tone::Error)),
        hints: " q quit".into(),
    }
    .render(buf.area, &mut buf);
    assert_eq!(row(&buf, 0), " failed");
    assert_eq!(buf[(1, 0)].fg, Color::Red);
    assert_eq!(row(&buf, 1), " q quit");
}

#[test]
fn without_a_message_the_line_stays_empty() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 2));
    StatusBar {
        message: None,
        hints: "k".into(),
    }
    .render(buf.area, &mut buf);
    assert_eq!(row(&buf, 0), "");
}
