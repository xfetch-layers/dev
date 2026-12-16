use super::*;

#[test]
fn rounds_percentages() {
    assert_eq!(percent(0, 0), 0.0);
    assert_eq!(percent(3, 4), 75.0);
    assert_eq!(percent(1, 3), 33.3);
}
