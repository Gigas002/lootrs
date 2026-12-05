use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, widgets::Widget};

use super::*;

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width)
        .map(|x| buf[(x, y)].symbol())
        .collect::<String>()
        .trim_end()
        .into()
}

#[test]
fn it_lists_headings_and_keys() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 40, 7));
    Help {
        rows: &[("Moving", ""), ("j k", "down, up")],
        footer: "any key closes",
        width: 40,
    }
    .render(buf.area, &mut buf);
    assert_eq!(row(&buf, 0), "┌ help ────────────────────────────────┐");
    assert!(row(&buf, 1).starts_with("│Moving"));
    assert!(buf[(1, 1)].modifier.contains(Modifier::BOLD));
    assert!(row(&buf, 2).starts_with("│  j k            down, up"));
    assert!(row(&buf, 4).starts_with("│any key closes"));
    assert!(buf[(1, 4)].modifier.contains(Modifier::DIM));
}
