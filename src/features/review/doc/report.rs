use serde_json::{Value, json};

use reviewers::formats::Diagnostic as ReviewDiagnostic;

use super::diagnostic::Diagnostic;

#[derive(Debug, Clone)]
pub(super) struct FileReport {
    pub(super) path: String,
    pub(super) errors: Vec<String>,
    pub(super) diagnostics: Vec<Diagnostic>,
}

impl FileReport {
    pub(super) fn new(path: String, diagnostics: Vec<ReviewDiagnostic>, text: &str) -> Self {
        let errors = diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.clone())
            .collect();
        let diagnostics = diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic::from_review(diagnostic, text))
            .collect();
        Self {
            path,
            errors,
            diagnostics,
        }
    }

    pub(super) fn from_error(path: String, error: String) -> Self {
        Self::new(
            path,
            vec![ReviewDiagnostic {
                line: None,
                message: error,
            }],
            "",
        )
    }

    pub(super) fn json(&self, include_lines: bool) -> Value {
        let mut value = json!({
            "path": self.path,
            "valid": self.errors.is_empty(),
            "errors": self.errors,
        });
        if include_lines {
            value["diagnostics"] = json!(
                self.diagnostics
                    .iter()
                    .map(Diagnostic::json)
                    .collect::<Vec<_>>()
            );
        }
        value
    }
}
