use std::collections::BTreeMap;

pub(super) struct Member {
    pub(super) path: String,
    pub(super) name: String,
    pub(super) version: String,
    pub(super) ecosystem: &'static str,
}

pub(super) struct Part {
    pub(super) ecosystem: &'static str,
    pub(super) members: Vec<Member>,
    pub(super) dependencies: BTreeMap<String, Vec<String>>,
}

impl Part {
    pub(super) fn new(ecosystem: &'static str) -> Self {
        Self {
            ecosystem,
            members: Vec::new(),
            dependencies: BTreeMap::new(),
        }
    }

    pub(super) fn dependency(&mut self, name: &str, version: &str) {
        if version.trim().is_empty() {
            return;
        }
        self.dependencies
            .entry(name.to_string())
            .or_default()
            .push(version.trim().to_string());
    }
}
