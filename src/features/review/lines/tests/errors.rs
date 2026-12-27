use std::fs;

use super::super::run;
use super::super::syntax::syntax_for;
use super::fixtures::temp_dir;

#[test]
fn requires_path_or_all() {
    let dir = temp_dir("missing");
    assert!(run(&[], Some(dir.to_str().unwrap())).is_err());
    assert!(run(&["missing.rs".to_string()], Some(dir.to_str().unwrap())).is_err());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn maps_language_comment_syntax() {
    use reviewers::CommentSyntax;
    use crate::features::project::languages::language::Language;

    assert_eq!(
        syntax_for(Language::Rust),
        CommentSyntax::new(&["//"], Some(("/*", "*/"))).nested()
    );
    assert_eq!(syntax_for(Language::Python), CommentSyntax::lines(&["#"]));
    assert_eq!(
        syntax_for(Language::Html),
        CommentSyntax::block("<!--", "-->")
    );
    assert_eq!(syntax_for(Language::Zig), CommentSyntax::lines(&["//"]));
}
