use super::*;

#[test]
fn the_width_follows_the_question() {
    let short = Props {
        message: "ok?".into(),
    };
    assert_eq!(dialog(&short).width, 30);
    let long = Props {
        message: "x".repeat(50),
    };
    assert_eq!(dialog(&long).width, 56);
    let huge = Props {
        message: "x".repeat(200),
    };
    assert_eq!(dialog(&huge).width, 70);
}
