mod json;
mod jsonc;
mod markdown;
mod toml;

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DocFormat {
    Json,
    Jsonc,
    Toml,
    Markdown,
}

impl DocFormat {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Jsonc => "jsonc",
            Self::Toml => "toml",
            Self::Markdown => "markdown",
        }
    }
}

pub(super) fn parse_format(value: &str) -> Option<DocFormat> {
    match value.to_ascii_lowercase().as_str() {
        "json" => Some(DocFormat::Json),
        "jsonc" => Some(DocFormat::Jsonc),
        "toml" => Some(DocFormat::Toml),
        "markdown" | "md" => Some(DocFormat::Markdown),
        _ => None,
    }
}

pub(super) fn detect_format(path: &Path) -> Option<DocFormat> {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("json") => Some(DocFormat::Json),
        Some("jsonc") => Some(DocFormat::Jsonc),
        Some("toml") => Some(DocFormat::Toml),
        Some("md") | Some("markdown") => Some(DocFormat::Markdown),
        _ => None,
    }
}

pub(super) fn validate(format: DocFormat, text: &str) -> Vec<String> {
    match format {
        DocFormat::Json => json::validate(text),
        DocFormat::Jsonc => jsonc::validate(text),
        DocFormat::Toml => toml::validate(text),
        DocFormat::Markdown => markdown::validate(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_format_from_extension() {
        assert_eq!(detect_format(Path::new("doc.json")), Some(DocFormat::Json));
        assert_eq!(
            detect_format(Path::new("doc.md")),
            Some(DocFormat::Markdown)
        );
        assert_eq!(detect_format(Path::new("doc.yaml")), None);
    }

    #[test]
    fn parses_format_names() {
        assert_eq!(parse_format("toml"), Some(DocFormat::Toml));
        assert_eq!(parse_format("MD"), Some(DocFormat::Markdown));
        assert_eq!(parse_format("yaml"), None);
    }
}
