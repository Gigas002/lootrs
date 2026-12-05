use super::*;

#[test]
fn markers_follow_the_tone() {
    assert_eq!(marker(Tone::Plain), Span::raw(" "));
    assert_eq!(
        marker(Tone::Running),
        Span::styled("●", Tone::Running.style())
    );
    assert_eq!(marker(Tone::Error), Span::styled("⚠", Tone::Error.style()));
    assert_eq!(
        marker(Tone::Warning),
        Span::styled("⚠", Tone::Warning.style())
    );
}

#[test]
fn notes_take_the_tone_color() {
    assert_eq!(note("ok", Tone::Plain), Span::raw("ok"));
    assert_eq!(
        note("bad", Tone::Error),
        Span::styled("bad", Tone::Error.style())
    );
}
