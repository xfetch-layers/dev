use super::language::Language;

impl Language {
    pub(super) fn glyph(self) -> char {
        match self {
            Self::Rust => '\u{e7a8}',
            Self::Python => '\u{e73c}',
            Self::JavaScript => '\u{e74e}',
            Self::TypeScript => '\u{e628}',
            Self::Go => '\u{e724}',
            Self::C => '\u{e61e}',
            Self::Cpp => '\u{e61d}',
            Self::CSharp => '\u{f81a}',
            Self::Java => '\u{e738}',
            Self::Kotlin => '\u{e634}',
            Self::Swift => '\u{e755}',
            Self::Ruby => '\u{e739}',
            Self::Php => '\u{e73d}',
            Self::Shell => '\u{f489}',
            Self::Html => '\u{e736}',
            Self::Css => '\u{e749}',
            Self::Lua => '\u{e620}',
            Self::Haskell => '\u{e777}',
            Self::Zig => '\u{e6a9}',
            Self::Elixir => '\u{e62d}',
            Self::Dart => '\u{e798}',
            Self::Scala => '\u{e737}',
            Self::Json => '\u{e60b}',
            Self::Markdown => '\u{e73e}',
            Self::Sql => '\u{e706}',
            Self::Dockerfile => '\u{f395}',
            Self::R | Self::Yaml | Self::Toml | Self::Xml | Self::Makefile | Self::CMake => {
                '\u{f121}'
            }
        }
    }
}
