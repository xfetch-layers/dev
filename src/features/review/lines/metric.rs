#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Metric {
    Default,
    Code,
    CodeComments,
    Blank,
    All,
}

impl Metric {
    pub(super) fn parse(value: &str) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "code" => Self::Code,
            "code-comments" | "code+comments" | "code_comments" => Self::CodeComments,
            "blank" => Self::Blank,
            "all" | "lines" => Self::All,
            _ => return None,
        })
    }

}
