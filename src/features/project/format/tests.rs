use super::*;

#[test]
fn formats_bytes() {
    assert_eq!(human_bytes(2048), "2.0 KiB");
}
