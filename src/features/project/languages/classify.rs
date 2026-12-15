use std::path::Path;

use super::language::Language;

impl Language {
    fn from_extension(extension: &str) -> Option<Self> {
        Some(match extension {
            "rs" => Self::Rust,
            "py" | "pyw" | "pyi" => Self::Python,
            "js" | "mjs" | "cjs" | "jsx" => Self::JavaScript,
            "ts" | "mts" | "cts" | "tsx" => Self::TypeScript,
            "go" => Self::Go,
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "h++" | "c++" => Self::Cpp,
            "cs" => Self::CSharp,
            "java" => Self::Java,
            "kt" | "kts" => Self::Kotlin,
            "swift" => Self::Swift,
            "rb" | "rake" | "gemspec" => Self::Ruby,
            "php" => Self::Php,
            "sh" | "bash" | "zsh" | "fish" | "ksh" | "dash" | "csh" | "tcsh" => Self::Shell,
            "html" | "htm" | "xhtml" => Self::Html,
            "css" | "scss" | "sass" | "less" | "styl" | "stylus" => Self::Css,
            "lua" => Self::Lua,
            "hs" | "lhs" => Self::Haskell,
            "zig" => Self::Zig,
            "ex" | "exs" => Self::Elixir,
            "dart" => Self::Dart,
            "r" | "rmd" => Self::R,
            "scala" | "sc" => Self::Scala,
            "json" | "jsonc" | "json5" => Self::Json,
            "yml" | "yaml" => Self::Yaml,
            "toml" => Self::Toml,
            "md" | "mdx" | "markdown" => Self::Markdown,
            "xml" | "xsd" | "xsl" | "xslt" | "svg" => Self::Xml,
            "sql" => Self::Sql,
            "dockerfile" => Self::Dockerfile,
            "mk" => Self::Makefile,
            "cmake" => Self::CMake,
            _ => return None,
        })
    }

    fn from_filename(filename: &str) -> Option<Self> {
        let lower = filename.to_ascii_lowercase();
        if lower == "dockerfile"
            || lower.starts_with("dockerfile.")
            || lower.starts_with("dockerfile-")
        {
            return Some(Self::Dockerfile);
        }
        if lower == "cmakelists.txt" {
            return Some(Self::CMake);
        }
        match lower.as_str() {
            "makefile" | "gnumakefile" | "bsdmakefile" => Some(Self::Makefile),
            "rakefile" | "gemfile" | "vagrantfile" | "fastfile" | "podfile" => Some(Self::Ruby),
            ".bashrc" | ".bash_profile" | ".bash_login" | ".profile" | ".zshrc" | ".zshenv"
            | ".zprofile" | ".kshrc" => Some(Self::Shell),
            _ => None,
        }
    }
}

pub(super) fn language_for(path: &Path) -> Option<Language> {
    let name = path.file_name()?.to_str()?;
    if let Some(language) = Language::from_filename(name) {
        return Some(language);
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())?
        .to_ascii_lowercase();
    Language::from_extension(&extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_extensions_and_filenames() {
        assert_eq!(language_for(Path::new("src/main.rs")), Some(Language::Rust));
        assert_eq!(
            language_for(Path::new("web/app.tsx")),
            Some(Language::TypeScript)
        );
        assert_eq!(language_for(Path::new("README.md")), Some(Language::Markdown));
        assert_eq!(
            language_for(Path::new("Dockerfile.dev")),
            Some(Language::Dockerfile)
        );
        assert_eq!(language_for(Path::new("Makefile")), Some(Language::Makefile));
        assert_eq!(language_for(Path::new(".bashrc")), Some(Language::Shell));
        assert_eq!(language_for(Path::new("notes.txt")), None);
    }
}
