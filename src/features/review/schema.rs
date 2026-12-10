use std::path::Path;

use serde_json::Value;

use crate::features::FeatureResult;
use crate::features::util;

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    let mut schema_path = None;
    let mut doc_path = None;
    let mut action_seen = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            "--schema" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("--schema needs a value\n\n{}", help()));
                };
                schema_path = Some(value.clone());
            }
            value if value.starts_with("--schema=") => {
                schema_path = Some(value["--schema=".len()..].to_string());
            }
            "check" if !action_seen => action_seen = true,
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if doc_path.is_some() {
                    return Err(format!("only one document is accepted\n\n{}", help()));
                }
                doc_path = Some(value.to_string());
            }
        }
        index += 1;
    }
    if !action_seen {
        return Err(format!("missing 'check' action\n\n{}", help()));
    }
    let doc_path = doc_path.ok_or_else(|| format!("missing document path\n\n{}", help()))?;
    let schema_path = schema_path.ok_or_else(|| format!("missing --schema\n\n{}", help()))?;

    let doc_resolved = util::resolve(cwd, &doc_path);
    let schema_resolved = util::resolve(cwd, &schema_path);
    let doc = read_json(&doc_resolved)?;
    let schema = read_json(&schema_resolved)?;
    let mut errors = Vec::new();
    validate(&schema, &doc, "$", &mut errors);
    let valid = errors.is_empty();

    let value = serde_json::json!({
        "document": doc_resolved.display().to_string(),
        "schema": schema_resolved.display().to_string(),
        "valid": valid,
        "errors": errors,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if valid {
        format!("ok: {} matches {}", doc_resolved.display(), schema_resolved.display())
    } else {
        let mut text = format!("invalid: {}\n", doc_resolved.display());
        for error in &errors {
            text.push_str(&format!("- {error}\n"));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = util::read_text(path, util::MAX_FILE_BYTES)?;
    serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse '{}' as JSON: {error}", path.display()))
}

pub(crate) fn validate(schema: &Value, value: &Value, path: &str, errors: &mut Vec<String>) {
    let Some(schema) = schema.as_object() else {
        return;
    };
    if let Some(constant) = schema.get("const")
        && constant != value
    {
        errors.push(format!("{path}: expected constant {constant}"));
    }
    if let Some(enumeration) = schema.get("enum").and_then(Value::as_array)
        && !enumeration.contains(value)
    {
        errors.push(format!("{path}: value is not in the allowed enum"));
    }
    if let Some(expected) = schema.get("type") {
        let types: Vec<&str> = match expected {
            Value::String(name) => vec![name.as_str()],
            Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if !types.is_empty() && !types.iter().any(|name| matches_type(name, value)) {
            errors.push(format!(
                "{path}: expected type {}",
                types.join(" or ")
            ));
        }
    }
    if let Some(object) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    errors.push(format!("{path}: missing required property '{key}'"));
                }
            }
        }
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (key, subschema) in properties {
                if let Some(child) = object.get(key) {
                    validate(subschema, child, &format!("{path}.{key}"), errors);
                }
            }
            if schema.get("additionalProperties") == Some(&Value::Bool(false)) {
                for key in object.keys() {
                    if !properties.contains_key(key) {
                        errors.push(format!("{path}: unexpected property '{key}'"));
                    }
                }
            }
        }
    }
    if let Some(array) = value.as_array()
        && let Some(items) = schema.get("items")
    {
        for (index, child) in array.iter().enumerate() {
            validate(items, child, &format!("{path}[{index}]"), errors);
        }
    }
    if let Some(text) = value.as_str() {
        if let Some(min) = schema.get("minLength").and_then(Value::as_u64)
            && (text.chars().count() as u64) < min
        {
            errors.push(format!("{path}: shorter than minLength {min}"));
        }
        if let Some(max) = schema.get("maxLength").and_then(Value::as_u64)
            && (text.chars().count() as u64) > max
        {
            errors.push(format!("{path}: longer than maxLength {max}"));
        }
    }
    if let Some(number) = value.as_f64() {
        if let Some(min) = schema.get("minimum").and_then(Value::as_f64)
            && number < min
        {
            errors.push(format!("{path}: below minimum {min}"));
        }
        if let Some(max) = schema.get("maximum").and_then(Value::as_f64)
            && number > max
        {
            errors.push(format!("{path}: above maximum {max}"));
        }
    }
}

fn matches_type(name: &str, value: &Value) -> bool {
    match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => value.is_i64() || value.is_u64() || value.as_f64().is_some_and(|f| f.fract() == 0.0),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => true,
    }
}

fn help() -> String {
    "Usage: xfetch dev review schema check <doc> --schema <file> [--json]\n\nValidate JSON against a JSON Schema subset (type, required, properties, enum, const, limits).\n\nOptions:\n  --schema <file>  Schema to validate against\n  --json           Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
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
}
