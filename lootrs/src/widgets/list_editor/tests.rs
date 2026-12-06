use ratatui::buffer::Buffer;

use super::*;

#[test]
fn an_empty_list_says_how_to_add() {
    let props = Props {
        label: "args",
        map: false,
        items: vec![],
        selected: 0,
        input: Some(("-x".into(), 2)),
        error: Some("bad".into()),
    };
    let mut buf = Buffer::empty(Rect::new(0, 0, 70, 16));
    render(&props, buf.area, &mut buf);
    let text: String = (0..16)
        .map(|y| (0..70).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
        .collect();
    assert!(text.contains("args (one entry per line)"), "{text}");
    assert!(text.contains("(empty) press a to add"), "{text}");
    assert!(text.contains("> -x"), "{text}");
    assert!(text.contains("bad"), "{text}");
}
