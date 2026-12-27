use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use super::lock;
use super::model::Part;

pub(super) fn collect(root: &Path, parts: &[Part]) -> Vec<Value> {
    let mut versions: BTreeMap<(&'static str, String), BTreeSet<String>> = BTreeMap::new();
    for (name, items) in lock::duplicate_versions(&root.join("Cargo.lock")) {
        versions
            .entry(("cargo", name))
            .or_default()
            .extend(items);
    }
    for part in parts {
        for (name, items) in &part.dependencies {
            let entry = versions
                .entry((part.ecosystem, name.clone()))
                .or_default();
            entry.extend(items.iter().cloned());
        }
    }
    versions
        .into_iter()
        .filter(|(_, items)| items.len() > 1)
        .map(|((ecosystem, name), items)| {
            json!({
                "ecosystem": ecosystem,
                "name": name,
                "versions": items.into_iter().collect::<Vec<_>>(),
            })
        })
        .collect()
}
