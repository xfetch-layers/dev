use super::*;

#[test]
fn finds_markers() {
    assert_eq!(marker("// TODO: fix this"), Some("TODO"));
    assert_eq!(marker("// FIXME later"), Some("FIXME"));
    assert_eq!(marker("nottodo"), None);
    assert_eq!(marker("clean line"), None);
}
