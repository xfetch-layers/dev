use reviewers::CommentSyntax;

use crate::features::project::languages::language::Language;

pub(super) fn syntax_for(language: Language) -> CommentSyntax<'static> {
    match language {
        Language::Rust => CommentSyntax::C_NESTED,
        Language::Python
        | Language::Shell
        | Language::Elixir
        | Language::R
        | Language::Toml
        | Language::Yaml
        | Language::Dockerfile
        | Language::Makefile => CommentSyntax::HASH,
        Language::Ruby => CommentSyntax::new(&["#"], Some(("=begin", "=end"))),
        Language::JavaScript
        | Language::TypeScript
        | Language::Go
        | Language::C
        | Language::Cpp
        | Language::CSharp
        | Language::Java
        | Language::Kotlin
        | Language::Swift
        | Language::Dart
        | Language::Scala
        | Language::Css
        | Language::Json => CommentSyntax::C_STYLE,
        Language::Zig => CommentSyntax::SLASH,
        Language::Php => CommentSyntax::PHP,
        Language::Html | Language::Xml | Language::Markdown => CommentSyntax::HTML,
        Language::Lua => CommentSyntax::LUA,
        Language::Haskell => CommentSyntax::HASKELL,
        Language::Sql => CommentSyntax::new(&["--"], Some(("/*", "*/"))),
        Language::CMake => CommentSyntax::CMAKE,
    }
}
