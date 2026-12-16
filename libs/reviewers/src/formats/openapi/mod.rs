// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use super::json::Value;
use super::jsonschema;
use super::util;

const METHODS: &[&str] = &[
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

pub(super) fn validate(text: &str) -> Vec<String> {
    let root = match util::parse_structured(text) {
        Ok(value) => value,
        Err(err) => return vec![format!("OpenAPI: {err}")],
    };
    let mut errors = Vec::new();
    validate_document(&root, &mut errors);
    errors
}

fn validate_document(root: &Value, errors: &mut Vec<String>) {
    let Some(entries) = root.as_object() else {
        errors.push("OpenAPI: document root must be an object".to_string());
        return;
    };
    let allowed_top: &[&str] = &[
        "openapi",
        "info",
        "jsonSchemaDialect",
        "servers",
        "paths",
        "webhooks",
        "components",
        "security",
        "tags",
        "externalDocs",
    ];
    for (key, _) in entries {
        if !allowed_top.contains(&key.as_str()) && !key.starts_with("x-") {
            errors.push(format!("OpenAPI: unknown top-level field '{key}'"));
        }
    }
    match root.get("openapi").and_then(Value::as_str) {
        Some(version) if is_openapi_version(version) => {}
        Some(version) => errors.push(format!("OpenAPI: unsupported version '{version}'")),
        None => errors.push("OpenAPI: missing required string field 'openapi'".to_string()),
    }
    match root.get("info") {
        Some(info) => validate_info(info, errors),
        None => errors.push("OpenAPI: missing required object 'info'".to_string()),
    }
    match root.get("paths") {
        Some(paths) => validate_paths(paths, errors),
        None => errors.push("OpenAPI: missing required object 'paths'".to_string()),
    }
    if let Some(servers) = root.get("servers") {
        validate_servers(servers, errors);
    }
    if let Some(components) = root.get("components") {
        validate_components(components, errors);
    }
    if let Some(webhooks) = root.get("webhooks") {
        match webhooks.as_object() {
            Some(entries) => {
                for (name, item) in entries {
                    validate_path_item(&format!("#/webhooks/{name}"), item, &[], errors);
                }
            }
            None => errors.push("OpenAPI: webhooks must be an object".to_string()),
        }
    }
    util::validate_refs(root, "OpenAPI", errors);
}

fn is_openapi_version(version: &str) -> bool {
    let mut parts = version.split('.');
    matches!(parts.next(), Some("3"))
        && parts
            .next()
            .is_some_and(|minor| !minor.is_empty() && minor.chars().all(|ch| ch.is_ascii_digit()))
}

fn validate_info(info: &Value, errors: &mut Vec<String>) {
    let Some(entries) = info.as_object() else {
        errors.push("OpenAPI: info must be an object".to_string());
        return;
    };
    let _ = entries;
    match info.get("title").and_then(Value::as_str) {
        Some(title) if !title.trim().is_empty() => {}
        _ => errors.push("OpenAPI: info.title must be a non-empty string".to_string()),
    }
    match info.get("version").and_then(Value::as_str) {
        Some(version) if !version.trim().is_empty() => {}
        _ => errors.push("OpenAPI: info.version must be a non-empty string".to_string()),
    }
    for field in ["description", "termsOfService"] {
        if let Some(value) = info.get(field)
            && value.as_str().is_none()
        {
            errors.push(format!("OpenAPI: info.{field} must be a string"));
        }
    }
}

fn validate_servers(servers: &Value, errors: &mut Vec<String>) {
    let Some(items) = servers.as_array() else {
        errors.push("OpenAPI: servers must be an array".to_string());
        return;
    };
    if items.is_empty() {
        errors.push("OpenAPI: servers must not be empty".to_string());
    }
    for (index, item) in items.iter().enumerate() {
        match item.get("url").and_then(Value::as_str) {
            Some(url) if !url.trim().is_empty() => {}
            _ => errors.push(format!(
                "OpenAPI: servers[{index}].url must be a non-empty string"
            )),
        }
    }
}

fn validate_components(components: &Value, errors: &mut Vec<String>) {
    let Some(entries) = components.as_object() else {
        errors.push("OpenAPI: components must be an object".to_string());
        return;
    };
    for (key, value) in entries {
        if key == "schemas" {
            let Some(schemas) = value.as_object() else {
                errors.push("OpenAPI: components.schemas must be an object".to_string());
                continue;
            };
            for (name, schema) in schemas {
                jsonschema::validate_schema_node(
                    schema,
                    "OpenAPI",
                    &format!("#/components/schemas/{name}"),
                    errors,
                );
            }
        } else if key.starts_with("x-") {
            continue;
        } else if value.as_object().is_none() && !matches!(key.as_str(), "pathItems") {
            errors.push(format!("OpenAPI: components.{key} must be an object"));
        }
    }
}

fn validate_paths(paths: &Value, errors: &mut Vec<String>) {
    let Some(entries) = paths.as_object() else {
        errors.push("OpenAPI: paths must be an object".to_string());
        return;
    };
    let mut operation_ids = HashSet::new();
    for (path, item) in entries {
        if path.starts_with("x-") {
            continue;
        }
        if !path.starts_with('/') {
            errors.push(format!("OpenAPI: path '{path}' must start with '/'"));
            continue;
        }
        let placeholders = validate_path_template(path, errors);
        validate_path_item(
            &format!("#/paths/{}", escape_pointer(path)),
            item,
            &placeholders,
            errors,
        );
        if let Some(item_obj) = item.as_object() {
            for (method, operation) in item_obj {
                if METHODS.contains(&method.as_str()) {
                    validate_operation_ids(operation, &mut operation_ids, errors);
                }
            }
        }
    }
}

fn validate_operation_ids(
    operation: &Value,
    operation_ids: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    if let Some(id) = operation.get("operationId").and_then(Value::as_str) {
        if id.trim().is_empty() {
            errors.push("OpenAPI: operationId must not be empty".to_string());
        } else if !operation_ids.insert(id.to_string()) {
            errors.push(format!("OpenAPI: duplicate operationId '{id}'"));
        }
    } else if operation.get("operationId").is_some() {
        errors.push("OpenAPI: operationId must be a string".to_string());
    }
}

fn validate_path_template(path: &str, errors: &mut Vec<String>) -> Vec<String> {
    if path.contains('?') || path.contains('#') {
        errors.push(format!(
            "OpenAPI: path '{path}' must not contain a query or fragment"
        ));
    }
    let mut names = Vec::new();
    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                let mut name = String::new();
                let mut closed = false;
                for next in chars.by_ref() {
                    if next == '}' {
                        closed = true;
                        break;
                    }
                    if next == '{' {
                        errors.push(format!("OpenAPI: nested '{{' in path '{path}'"));
                        break;
                    }
                    name.push(next);
                }
                if !closed {
                    errors.push(format!(
                        "OpenAPI: unclosed path template parameter in '{path}'"
                    ));
                    break;
                }
                if name.trim().is_empty() {
                    errors.push(format!("OpenAPI: empty path parameter in '{path}'"));
                } else {
                    names.push(name);
                }
            }
            '}' => errors.push(format!("OpenAPI: unmatched '}}' in path '{path}'")),
            _ => {}
        }
    }
    names
}

fn validate_path_item(path: &str, item: &Value, placeholders: &[String], errors: &mut Vec<String>) {
    let Some(entries) = item.as_object() else {
        errors.push(format!("OpenAPI: {path} must be an object"));
        return;
    };
    let allowed = [
        "$ref",
        "summary",
        "description",
        "servers",
        "parameters",
        METHODS[0],
        "put",
        "post",
        "delete",
        "options",
        "head",
        "patch",
        "trace",
    ];
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) && !key.starts_with("x-") {
            errors.push(format!("OpenAPI: {path}: unknown field '{key}'"));
        }
    }
    let path_params = item
        .get("parameters")
        .map(|value| validate_parameters(value, &format!("{path}/parameters"), errors))
        .unwrap_or_default();
    for (method, operation) in entries {
        if !METHODS.contains(&method.as_str()) {
            continue;
        }
        validate_operation(
            &format!("{path}/{method}"),
            operation,
            placeholders,
            &path_params,
            errors,
        );
    }
}

fn validate_operation(
    path: &str,
    operation: &Value,
    placeholders: &[String],
    path_params: &[Parameter],
    errors: &mut Vec<String>,
) {
    let Some(entries) = operation.as_object() else {
        errors.push(format!("OpenAPI: {path} must be an object"));
        return;
    };
    let allowed = [
        "tags",
        "summary",
        "description",
        "externalDocs",
        "operationId",
        "parameters",
        "requestBody",
        "responses",
        "callbacks",
        "deprecated",
        "security",
        "servers",
    ];
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) && !key.starts_with("x-") {
            errors.push(format!("OpenAPI: {path}: unknown field '{key}'"));
        }
    }
    let mut effective: HashMap<(String, String), Parameter> = HashMap::new();
    for parameter in path_params {
        effective.insert(
            (parameter.name.clone(), parameter.location.clone()),
            parameter.clone(),
        );
    }
    let op_params = match operation.get("parameters") {
        Some(value) => validate_parameters(value, &format!("{path}/parameters"), errors),
        None => Vec::new(),
    };
    for parameter in op_params {
        effective.insert(
            (parameter.name.clone(), parameter.location.clone()),
            parameter,
        );
    }
    for placeholder in placeholders {
        let found = effective
            .values()
            .find(|parameter| parameter.location == "path" && &parameter.name == placeholder);
        match found {
            Some(parameter) if parameter.required => {}
            Some(_) => {}
            None => errors.push(format!(
                "OpenAPI: {path}: missing path parameter '{{{placeholder}}}'"
            )),
        }
    }
    for parameter in effective.values() {
        if parameter.location == "path" && !placeholders.contains(&parameter.name) {
            errors.push(format!(
                "OpenAPI: {path}: path parameter '{}' is not present in the path template",
                parameter.name
            ));
        }
    }
    match operation.get("responses") {
        Some(responses) => validate_responses(responses, &format!("{path}/responses"), errors),
        None => errors.push(format!(
            "OpenAPI: {path}: missing required object 'responses'"
        )),
    }
    if let Some(request_body) = operation.get("requestBody")
        && request_body.get("$ref").is_none()
    {
        if let Some(content) = request_body.get("content") {
            validate_content(content, &format!("{path}/requestBody/content"), errors);
        } else {
            errors.push(format!(
                "OpenAPI: {path}/requestBody: missing required 'content'"
            ));
        }
    }
    if let Some(tags) = operation.get("tags") {
        match tags.as_array() {
            Some(items) if items.iter().all(|item| item.as_str().is_some()) => {}
            _ => errors.push(format!("OpenAPI: {path}: tags must be an array of strings")),
        }
    }
    if let Some(deprecated) = operation.get("deprecated")
        && deprecated.as_bool().is_none()
    {
        errors.push(format!("OpenAPI: {path}: deprecated must be a boolean"));
    }
}

#[derive(Clone)]
struct Parameter {
    name: String,
    location: String,
    required: bool,
}

fn validate_parameters(value: &Value, path: &str, errors: &mut Vec<String>) -> Vec<Parameter> {
    let Some(items) = value.as_array() else {
        errors.push(format!("OpenAPI: {path} must be an array"));
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut parameters = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let item_path = format!("{path}/{index}");
        if item.get("$ref").is_some() {
            continue;
        }
        let name = item.get("name").and_then(Value::as_str);
        let location = item.get("in").and_then(Value::as_str);
        let (Some(name), Some(location)) = (name, location) else {
            errors.push(format!(
                "OpenAPI: {item_path}: parameter requires string fields 'name' and 'in'"
            ));
            continue;
        };
        if name.trim().is_empty() {
            errors.push(format!("OpenAPI: {item_path}: parameter name is empty"));
        }
        if !matches!(location, "query" | "header" | "path" | "cookie") {
            errors.push(format!(
                "OpenAPI: {item_path}: invalid parameter location '{location}'"
            ));
        }
        if !seen.insert((name.to_string(), location.to_string())) {
            errors.push(format!(
                "OpenAPI: {item_path}: duplicate parameter '{name}' in '{location}'"
            ));
        }
        let required = match item.get("required") {
            Some(value) => match value.as_bool() {
                Some(flag) => flag,
                None => {
                    errors.push(format!("OpenAPI: {item_path}: required must be a boolean"));
                    false
                }
            },
            None => false,
        };
        if location == "path" && !required && !item.get("$ref").is_some() {
            errors.push(format!(
                "OpenAPI: {item_path}: path parameter '{name}' must set required: true"
            ));
        }
        if let Some(schema) = item.get("schema") {
            jsonschema::validate_schema_node(
                schema,
                "OpenAPI",
                &format!("{item_path}/schema"),
                errors,
            );
        } else if item.get("content").is_none() {
            errors.push(format!(
                "OpenAPI: {item_path}: parameter requires 'schema' or 'content'"
            ));
        } else if let Some(content) = item.get("content") {
            validate_content(content, &format!("{item_path}/content"), errors);
        }
        parameters.push(Parameter {
            name: name.to_string(),
            location: location.to_string(),
            required,
        });
    }
    parameters
}

fn validate_responses(responses: &Value, path: &str, errors: &mut Vec<String>) {
    let Some(entries) = responses.as_object() else {
        errors.push(format!("OpenAPI: {path} must be an object"));
        return;
    };
    if entries.is_empty() {
        errors.push(format!(
            "OpenAPI: {path} must contain at least one response"
        ));
    }
    for (code, response) in entries {
        if !valid_response_code(code) {
            errors.push(format!("OpenAPI: {path}: invalid response code '{code}'"));
        }
        if response.get("$ref").is_some() {
            continue;
        }
        if response
            .get("description")
            .and_then(Value::as_str)
            .is_none()
        {
            errors.push(format!(
                "OpenAPI: {path}/{code}: response requires string 'description'"
            ));
        }
        if let Some(content) = response.get("content") {
            validate_content(content, &format!("{path}/{code}/content"), errors);
        }
    }
}

fn valid_response_code(code: &str) -> bool {
    if code == "default" {
        return true;
    }
    let chars: Vec<char> = code.chars().collect();
    if chars.len() != 3 {
        return false;
    }
    if chars.iter().all(|ch| ch.is_ascii_digit()) {
        return true;
    }
    matches!(chars[0], '1'..='5') && chars[1] == 'X' && chars[2] == 'X'
}

fn validate_content(content: &Value, path: &str, errors: &mut Vec<String>) {
    let Some(entries) = content.as_object() else {
        errors.push(format!("OpenAPI: {path} must be an object"));
        return;
    };
    if entries.is_empty() {
        errors.push(format!("OpenAPI: {path} must not be empty"));
    }
    for (media_type, media) in entries {
        if !media_type.contains('/') {
            errors.push(format!(
                "OpenAPI: {path}: invalid media type '{media_type}'"
            ));
        }
        let Some(media_entries) = media.as_object() else {
            errors.push(format!("OpenAPI: {path}/{media_type} must be an object"));
            continue;
        };
        let _ = media_entries;
        if let Some(schema) = media.get("schema") {
            jsonschema::validate_schema_node(
                schema,
                "OpenAPI",
                &format!("{path}/{media_type}/schema"),
                errors,
            );
        }
    }
}

fn escape_pointer(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_openapi() {
        let valid = r##"{
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users/{id}": {
                    "get": {
                        "operationId": "getUser",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}
                        ],
                        "responses": {"200": {"description": "ok"}}
                    }
                }
            }
        }"##;
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        let yaml = "openapi: 3.1.0\ninfo:\n  title: API\n  version: 1.0.0\npaths:\n  /health:\n    get:\n      responses:\n        '200':\n          description: ok\n";
        assert!(validate(yaml).is_empty(), "{:?}", validate(yaml));
    }

    #[test]
    fn detects_openapi_errors() {
        assert_eq!(validate("{\"openapi\":\"3.1.0\"}").len(), 2);
        let duplicate_op = r##"{
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1"},
            "paths": {
                "/a": {"get": {"operationId": "x", "responses": {"200": {"description": "ok"}}}},
                "/b": {"get": {"operationId": "x", "responses": {"200": {"description": "ok"}}}}
            }
        }"##;
        assert_eq!(validate(duplicate_op).len(), 1);
        let bad_param = r##"{
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1"},
            "paths": {"/users/{id}": {"get": {"responses": {"200": {"description": "ok"}}}}}
        }"##;
        assert_eq!(validate(bad_param).len(), 1);
        let bad_ref = r##"{
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1"},
            "paths": {},
            "components": {"schemas": {"A": {"$ref": "#/components/schemas/Missing"}}}
        }"##;
        assert_eq!(validate(bad_ref).len(), 1);
        let optional_path_param = r##"{
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1"},
            "paths": {"/users/{id}": {"get": {
                "parameters": [{"name": "id", "in": "path", "required": false, "schema": {"type": "string"}}],
                "responses": {"200": {"description": "ok"}}
            }}}
        }"##;
        assert_eq!(validate(optional_path_param).len(), 1);
    }
}
