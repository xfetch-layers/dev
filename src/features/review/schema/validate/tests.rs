use super::*;
use serde_json::json;

#[test]
fn validates_required_and_extra_properties() {
    let schema = json!({
        "type": "object",
        "required": ["name"],
        "additionalProperties": false,
        "properties": { "name": { "type": "string" } }
    });
    let mut errors = Vec::new();
    validate(&schema, &json!({ "name": 1, "extra": true }), "$", &mut errors);
    assert!(errors.iter().any(|error| error.contains("expected type string")));
    assert!(errors.iter().any(|error| error.contains("unexpected property 'extra'")));
}

#[test]
fn validates_enums() {
    let schema = json!({ "enum": ["a", "b"] });
    let mut errors = Vec::new();
    validate(&schema, &json!("c"), "$", &mut errors);
    assert_eq!(errors.len(), 1);
}
