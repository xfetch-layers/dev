use super::*;

#[test]
fn validates_editorconfig_values() {
    let (sections, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
    assert_eq!(sections, 1);
    assert!(errors.is_empty());
}

#[test]
fn flags_bad_editorconfig() {
    let (_, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = tabs\nend_of_line = mac\n");
    assert_eq!(errors.len(), 2);
}
