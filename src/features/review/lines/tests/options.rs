use super::super::options::parse;

#[test]
fn parses_options() {
    let options = parse(&[
        "src".to_string(),
        "--json".to_string(),
        "--limit".to_string(),
        "5".to_string(),
    ])
    .unwrap()
    .unwrap();
    assert_eq!(options.path.as_deref(), Some("src"));
    assert!(!options.all);
    assert!(options.json);
    assert_eq!(options.limit, Some(5));

    let options = parse(&["--all".to_string()]).unwrap().unwrap();
    assert!(options.all);
    assert!(options.path.is_none());

    let options = parse(&["--limit=9999".to_string()]).unwrap().unwrap();
    assert_eq!(options.limit, Some(9999));

    assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
    assert!(parse(&["--all".to_string(), "src".to_string()]).is_err());
    assert!(parse(&["--unknown".to_string()]).is_err());
    assert!(parse(&["--limit".to_string()]).is_err());
}
