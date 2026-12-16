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
