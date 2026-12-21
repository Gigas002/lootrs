use super::*;

fn texts(spans: &[Span]) -> Vec<String> {
    spans.iter().map(|span| span.content.to_string()).collect()
}

#[test]
fn the_cursor_highlights_its_char() {
    let spans = input_spans("héllo", 1);
    assert_eq!(texts(&spans), ["h", "é", "llo"]);
    assert_eq!(spans[1].style, theme::highlight());
}

#[test]
fn past_the_end_the_cursor_is_a_space() {
    assert_eq!(texts(&input_spans("ab", 2)), ["ab", " ", ""]);
    assert_eq!(texts(&input_spans("", 0)), ["", " ", ""]);
}
