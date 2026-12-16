use super::*;

#[test]
fn parses_requirement_formats() {
    assert_eq!(
        parse_requirement("fastapi[all]>=0.115"),
        Some(("fastapi".to_string(), Some("0.115".to_string())))
    );
    assert_eq!(
        parse_requirement("Django==5.0"),
        Some(("django".to_string(), Some("5.0".to_string())))
    );
    assert_eq!(parse_requirement("# comment"), None);
    assert_eq!(parse_requirement("-r other.txt"), None);
}
