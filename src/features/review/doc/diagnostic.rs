use serde_json::{Value, json};

use reviewers::formats::Diagnostic as ReviewDiagnostic;

#[derive(Debug, Clone)]
pub(super) struct Diagnostic {
    pub(super) message: String,
    pub(super) line: Option<usize>,
    pub(super) source: Option<String>,
    pub(super) context: Vec<ContextLine>,
}

#[derive(Debug, Clone)]
pub(super) struct ContextLine {
    pub(super) line: usize,
    pub(super) text: String,
}

impl Diagnostic {
    pub(super) fn from_review(diagnostic: ReviewDiagnostic, text: &str) -> Self {
        let lines: Vec<&str> = text.lines().collect();
        let (source, context) = match diagnostic.line {
            Some(number) if number >= 1 && number <= lines.len() => {
                let source = lines[number - 1].to_string();
                let start = number.saturating_sub(1).max(1);
                let end = (number + 1).min(lines.len());
                let context = (start..=end)
                    .map(|line| ContextLine {
                        line,
                        text: lines[line - 1].to_string(),
                    })
                    .collect();
                (Some(source), context)
            }
            _ => (None, Vec::new()),
        };
        Self {
            message: diagnostic.message,
            line: diagnostic.line,
            source,
            context,
        }
    }

    pub(super) fn json(&self) -> Value {
        json!({
            "message": self.message,
            "line": self.line,
            "source": self.source,
            "context": self.context.iter().map(|entry| json!({
                "line": entry.line,
                "text": entry.text,
            })).collect::<Vec<_>>(),
        })
    }
}
