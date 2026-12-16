use super::*;

#[test]
fn extracts_inline_and_reference_targets() {
    assert_eq!(extract_targets("see [x](doc.md)"), vec!["doc.md"]);
    assert_eq!(extract_targets("[id]: other.md"), vec!["other.md"]);
    assert_eq!(extract_targets("[x](<my file.md>)"), vec!["my file.md"]);
}
