// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::json::Value;
use super::util;

pub(super) fn validate(text: &str) -> Vec<String> {
    let root = match util::parse_structured(text) {
        Ok(value) => value,
        Err(err) => return vec![format!("JSON Schema: {err}")],
    };
    let mut errors = Vec::new();
    validate_root(&root, "JSON Schema", &mut errors);
    errors
}

pub(crate) fn validate_root(root: &Value, label: &str, errors: &mut Vec<String>) {
    validate_schema_node(root, label, "#", errors);
    util::validate_refs(root, label, errors);
}

pub(crate) fn validate_schema_node(
    schema: &Value,
    label: &str,
    path: &str,
    errors: &mut Vec<String>,
) {
    match schema {
        Value::Bool(_) => {}
        Value::Object(entries) => {
            let mut minimum: Option<f64> = None;
            let mut maximum: Option<f64> = None;
            let mut min_length: Option<f64> = None;
            let mut max_length: Option<f64> = None;
            let mut min_items: Option<f64> = None;
            let mut max_items: Option<f64> = None;
            let mut min_props: Option<f64> = None;
            let mut max_props: Option<f64> = None;
            for (key, value) in entries {
                let child_path = format!("{path}/{key}");
                match key.as_str() {
                    "type" => validate_type(value, label, &child_path, errors),
                    "enum" => match value.as_array() {
                        Some(items) if !items.is_empty() => {
                            for (index, item) in items.iter().enumerate() {
                                if items[..index].contains(item) {
                                    errors.push(format!(
                                        "{label}: {child_path}: duplicate enum value"
                                    ));
                                    break;
                                }
                            }
                        }
                        Some(_) => {
                            errors.push(format!("{label}: {child_path}: enum must not be empty"))
                        }
                        None => {
                            errors.push(format!("{label}: {child_path}: enum must be an array"))
                        }
                    },
                    "required" => match value.as_array() {
                        Some(items) if !items.is_empty() => {
                            let mut seen = HashSet::new();
                            for item in items {
                                match item.as_str() {
                                    Some(name) if !name.is_empty() => {
                                        if !seen.insert(name.to_string()) {
                                            errors.push(format!(
                                                "{label}: {child_path}: duplicate required property '{name}'"
                                            ));
                                        }
                                    }
                                    Some(_) => errors.push(format!(
                                        "{label}: {child_path}: required property name is empty"
                                    )),
                                    None => errors.push(format!(
                                        "{label}: {child_path}: required entries must be strings"
                                    )),
                                }
                            }
                        }
                        Some(_) => errors
                            .push(format!("{label}: {child_path}: required must not be empty")),
                        None => {
                            errors.push(format!("{label}: {child_path}: required must be an array"))
                        }
                    },
                    "properties" | "patternProperties" | "$defs" | "definitions"
                    | "dependentSchemas" => match value.as_object() {
                        Some(map) => {
                            for (name, subschema) in map {
                                validate_schema_node(
                                    subschema,
                                    label,
                                    &format!("{child_path}/{name}"),
                                    errors,
                                );
                            }
                        }
                        None => errors.push(format!("{label}: {child_path}: must be an object")),
                    },
                    "items"
                    | "additionalProperties"
                    | "additionalItems"
                    | "contains"
                    | "propertyNames"
                    | "not"
                    | "if"
                    | "then"
                    | "else"
                    | "unevaluatedProperties"
                    | "unevaluatedItems" => {
                        if let Some(items) = value.as_array()
                            && key == "items"
                        {
                            for (index, item) in items.iter().enumerate() {
                                validate_schema_node(
                                    item,
                                    label,
                                    &format!("{child_path}/{index}"),
                                    errors,
                                );
                            }
                        } else {
                            validate_schema_node(value, label, &child_path, errors);
                        }
                    }
                    "prefixItems" => match value.as_array() {
                        Some(items) => {
                            for (index, item) in items.iter().enumerate() {
                                validate_schema_node(
                                    item,
                                    label,
                                    &format!("{child_path}/{index}"),
                                    errors,
                                );
                            }
                        }
                        None => errors.push(format!(
                            "{label}: {child_path}: prefixItems must be an array"
                        )),
                    },
                    "allOf" | "anyOf" | "oneOf" => {
                        match value.as_array() {
                            Some(items) if !items.is_empty() => {
                                for (index, item) in items.iter().enumerate() {
                                    validate_schema_node(
                                        item,
                                        label,
                                        &format!("{child_path}/{index}"),
                                        errors,
                                    );
                                }
                            }
                            Some(_) => errors
                                .push(format!("{label}: {child_path}: {key} must not be empty")),
                            None => errors
                                .push(format!("{label}: {child_path}: {key} must be an array")),
                        }
                    }
                    "dependencies" => match value.as_object() {
                        Some(map) => {
                            for (name, dependency) in map {
                                if dependency.as_array().is_none() {
                                    validate_schema_node(
                                        dependency,
                                        label,
                                        &format!("{child_path}/{name}"),
                                        errors,
                                    );
                                }
                            }
                        }
                        None => errors.push(format!(
                            "{label}: {child_path}: dependencies must be an object"
                        )),
                    },
                    "minLength" | "maxLength" | "minItems" | "maxItems" | "minProperties"
                    | "maxProperties" | "minContains" | "maxContains" => {
                        match number_value(value) {
                            Some(number) if number >= 0.0 && number.fract() == 0.0 => {
                                match key.as_str() {
                                    "minLength" => min_length = Some(number),
                                    "maxLength" => max_length = Some(number),
                                    "minItems" => min_items = Some(number),
                                    "maxItems" => max_items = Some(number),
                                    "minProperties" => min_props = Some(number),
                                    "maxProperties" => max_props = Some(number),
                                    _ => {}
                                }
                            }
                            Some(_) => errors.push(format!(
                                "{label}: {child_path}: must be a non-negative integer"
                            )),
                            None => errors.push(format!("{label}: {child_path}: must be a number")),
                        }
                    }
                    "minimum" | "maximum" | "exclusiveMinimum" | "exclusiveMaximum"
                    | "multipleOf" => match number_value(value) {
                        Some(number) => {
                            if key == "multipleOf" && number <= 0.0 {
                                errors.push(format!(
                                    "{label}: {child_path}: multipleOf must be greater than zero"
                                ));
                            }
                            match key.as_str() {
                                "minimum" | "exclusiveMinimum" => minimum = Some(number),
                                "maximum" | "exclusiveMaximum" => maximum = Some(number),
                                _ => {}
                            }
                        }
                        None => errors.push(format!("{label}: {child_path}: must be a number")),
                    },
                    "uniqueItems" | "readOnly" | "writeOnly" | "deprecated" => {
                        if value.as_bool().is_none() {
                            errors.push(format!("{label}: {child_path}: must be a boolean"));
                        }
                    }
                    "pattern" | "format" | "$schema" | "$id" | "title" | "description"
                    | "$comment" | "contentEncoding" | "contentMediaType"
                        if value.as_str().is_none() =>
                    {
                        errors.push(format!("{label}: {child_path}: must be a string"));
                    }
                    _ => {}
                }
            }
            check_range(minimum, maximum, "minimum", "maximum", label, path, errors);
            check_range(
                min_length,
                max_length,
                "minLength",
                "maxLength",
                label,
                path,
                errors,
            );
            check_range(
                min_items, max_items, "minItems", "maxItems", label, path, errors,
            );
            check_range(
                min_props,
                max_props,
                "minProperties",
                "maxProperties",
                label,
                path,
                errors,
            );
        }
        _ => errors.push(format!(
            "{label}: {path}: schema must be an object or boolean"
        )),
    }
}

fn validate_type(value: &Value, label: &str, path: &str, errors: &mut Vec<String>) {
    const VALID: &[&str] = &[
        "null", "boolean", "object", "array", "number", "string", "integer",
    ];
    match value {
        Value::String(kind) => {
            if !VALID.contains(&kind.as_str()) {
                errors.push(format!("{label}: {path}: unknown type '{kind}'"));
            }
        }
        Value::Array(items) if !items.is_empty() => {
            let mut seen = HashSet::new();
            for item in items {
                let Some(kind) = item.as_str() else {
                    errors.push(format!("{label}: {path}: type entries must be strings"));
                    continue;
                };
                if !VALID.contains(&kind) {
                    errors.push(format!("{label}: {path}: unknown type '{kind}'"));
                }
                if !seen.insert(kind) {
                    errors.push(format!("{label}: {path}: duplicate type '{kind}'"));
                }
            }
        }
        Value::Array(_) => errors.push(format!("{label}: {path}: type array is empty")),
        _ => errors.push(format!("{label}: {path}: type must be a string or array")),
    }
}

fn number_value(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) if number.is_finite() => Some(*number),
        _ => None,
    }
}

fn check_range(
    minimum: Option<f64>,
    maximum: Option<f64>,
    min_name: &str,
    max_name: &str,
    label: &str,
    path: &str,
    errors: &mut Vec<String>,
) {
    if let (Some(minimum), Some(maximum)) = (minimum, maximum)
        && minimum > maximum
    {
        errors.push(format!(
            "{label}: {path}: {min_name} ({minimum}) is greater than {max_name} ({maximum})"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_json_schema() {
        let valid = r##"{
            "$defs": {"id": {"type": "string"}},
            "type": "object",
            "required": ["id"],
            "properties": {"id": {"$ref": "#/$defs/id"}, "age": {"type": "integer", "minimum": 0}}
        }"##;
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        assert_eq!(validate("{\"type\": \"unknown\"}").len(), 1);
        assert_eq!(
            validate("{\"type\": \"object\", \"$ref\": \"#/$defs/missing\"}").len(),
            1
        );
        assert_eq!(validate("{\"minimum\": 5, \"maximum\": 1}").len(), 1);
    }

    #[test]
    fn validates_yaml_schema() {
        let valid = "type: object\nrequired:\n  - name\nproperties:\n  name:\n    type: string\n";
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
    }
}
