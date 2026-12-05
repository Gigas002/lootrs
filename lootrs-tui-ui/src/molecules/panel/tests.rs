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
fn a_table_highlights_its_selected_row() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 6));
    Panel {
        title: "things".into(),
        warning: Some("bad file".into()),
        content: Content::Table {
            header: vec!["NAME", "N"],
            widths: vec![Constraint::Fill(1), Constraint::Length(3)],
            rows: vec![vec!["a".into(), "1".into()], vec!["b".into(), "2".into()]],
            selected: 1,
        },
    }
    .render(buf.area, &mut buf);
    assert!(row(&buf, 0).contains(" things "));
    assert!(row(&buf, 1).contains("NAME"));
    assert!(
        buf[(1, 3)].modifier.contains(Modifier::REVERSED),
        "row b is selected"
    );
    assert!(!buf[(1, 2)].modifier.contains(Modifier::REVERSED));
    assert!(row(&buf, 5).contains("⚠ bad file"));
}

#[test]
fn a_placeholder_is_dim() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 3));
    Panel {
        title: "log".into(),
        warning: None,
        content: Content::Placeholder(" nothing".into()),
    }
    .render(buf.area, &mut buf);
    assert_eq!(row(&buf, 1), "│ nothing                    │");
    assert!(buf[(2, 1)].modifier.contains(Modifier::DIM));
}

#[test]
fn lines_show_top_to_bottom() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 10, 4));
    Panel {
        title: "l".into(),
        warning: None,
        content: Content::Lines(vec!["one".into(), "two".into()]),
    }
    .render(buf.area, &mut buf);
    assert_eq!(row(&buf, 1), "│one     │");
    assert_eq!(row(&buf, 2), "│two     │");
}
