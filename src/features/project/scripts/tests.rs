use super::*;

#[test]
fn parses_path_argument() {
    let options = parse(&["site".to_string(), "--no-glyphs".to_string()])
        .unwrap()
        .unwrap();
    assert_eq!(options.path.as_deref(), Some("site"));
    assert!(!options.glyphs);

    assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
    assert!(parse(&["--unknown".to_string()]).is_err());
}
