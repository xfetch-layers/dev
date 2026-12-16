use super::*;

#[test]
fn counts_lines() {
    assert_eq!(count_lines(b""), 0);
    assert_eq!(count_lines(b"a\nb\n"), 2);
    assert_eq!(count_lines(b"a\nb"), 2);
    assert_eq!(count_lines(b"a"), 1);
}
