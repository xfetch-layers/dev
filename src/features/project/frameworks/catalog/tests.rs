use super::*;

#[test]
fn catalog_keys_are_unique() {
    let mut keys: Vec<&str> = catalog().map(|definition| definition.key).collect();
    let total = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), total);
    for definition in catalog() {
        assert!(!definition.name.is_empty());
        assert!(!definition.deps.is_empty() || !definition.files.is_empty());
    }
}
