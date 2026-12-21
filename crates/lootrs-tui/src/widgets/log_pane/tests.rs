use ratatui::buffer::Buffer;

use super::*;

fn rows(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn only_the_tail_fits() {
    let props = Props {
        path: Some("/l/1.log".into()),
        lines: (0..10).map(|i| format!("line {i}")).collect(),
    };
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 5));
    render(&props, buf.area, &mut buf);
    let rows = rows(&buf);
    assert!(rows[0].contains("log: /l/1.log (L opens it)"), "{rows:?}");
    assert!(rows[1].contains("line 7"), "{rows:?}");
    assert!(rows[3].contains("line 9"), "{rows:?}");
}

#[test]
fn without_a_log_it_says_so() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 3));
    render(
        &Props {
            path: None,
            lines: vec![],
        },
        buf.area,
        &mut buf,
    );
    assert!(rows(&buf)[1].contains("no logs yet"));
}
