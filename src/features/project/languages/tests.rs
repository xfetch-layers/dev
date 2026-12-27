use super::*;

#[test]
fn parses_options() {
    let options = parse(&[
        "site".to_string(),
        "--no-glyphs".to_string(),
        "--primary".to_string(),
        "--limit".to_string(),
        "5".to_string(),
    ])
    .unwrap()
    .unwrap();
    assert_eq!(options.path.as_deref(), Some("site"));
    assert!(!options.glyphs);
    assert!(options.primary);
    assert_eq!(options.limit, Some(5));

    assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
    assert!(parse(&["--unknown".to_string()]).is_err());
}
