use super::*;

#[test]
fn builds_toc_and_unique_slugs() {
    let headings = headings("# Title\n## One\n## One\n");
    assert_eq!(headings.len(), 3);
    assert_eq!(headings[1].2, "one");
    assert_eq!(headings[2].2, "one-1");
    assert!(render(&headings).contains("- [One](#one)"));
}
