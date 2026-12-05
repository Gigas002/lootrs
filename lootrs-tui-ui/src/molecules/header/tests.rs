use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use super::*;

fn row(buf: &Buffer) -> String {
    (0..buf.area.width).map(|x| buf[(x, 0)].symbol()).collect()
}

#[test]
fn it_shows_the_name_the_tabs_and_the_activity() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 60, 1));
    Header {
        name: "app".into(),
        tabs: vec!["1 One".into(), "2 Two".into()],
        selected: 1,
        activity: "busy".into(),
    }
    .render(buf.area, &mut buf);
    let text = row(&buf);
    assert!(text.starts_with(" app "), "{text}");
    assert!(text.contains("1 One │ 2 Two"), "{text}");
    assert!(text.trim_end().ends_with("busy"), "{text}");
    assert!(
        buf[(0, 0)]
            .modifier
            .contains(ratatui::style::Modifier::REVERSED)
    );
}
