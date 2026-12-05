use super::*;

#[test]
fn it_sits_in_the_middle() {
    assert_eq!(
        centered(Rect::new(0, 0, 80, 24), 20, 6),
        Rect::new(30, 9, 20, 6)
    );
    assert_eq!(
        centered(Rect::new(10, 2, 20, 10), 10, 4),
        Rect::new(15, 5, 10, 4)
    );
}

#[test]
fn it_never_leaves_the_area() {
    assert_eq!(
        centered(Rect::new(0, 0, 10, 3), 64, 26),
        Rect::new(0, 0, 10, 3)
    );
}
