use serde_json::{Value, json};

use super::markers::join_or_none;

#[derive(Debug, Clone)]
pub(crate) struct Project {
    pub name: String,
    pub root: String,
    pub languages: Vec<String>,
    pub managers: Vec<String>,
    pub markers: Vec<String>,
}

impl Project {
    pub(crate) fn json(&self) -> Value {
        json!({
            "project": self.name,
            "root": self.root,
            "languages": self.languages,
            "managers": self.managers,
            "markers": self.markers,
        })
    }

    pub(crate) fn text(&self) -> String {
        format!(
            "project: {}\nroot: {}\nlanguages: {}\nmanagers: {}\nmarkers: {}",
            self.name,
            self.root,
            join_or_none(&self.languages),
            join_or_none(&self.managers),
            join_or_none(&self.markers)
        )
    }
}
