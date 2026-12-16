// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::json::Value;
use super::jsonschema;
use super::util;

pub(super) fn validate(text: &str) -> Vec<String> {
    let root = match util::parse_structured(text) {
        Ok(value) => value,
        Err(err) => return vec![format!("AsyncAPI: {err}")],
    };
    let mut errors = Vec::new();
    validate_document(&root, &mut errors);
    errors
}

fn validate_document(root: &Value, errors: &mut Vec<String>) {
    let Some(entries) = root.as_object() else {
        errors.push("AsyncAPI: document root must be an object".to_string());
        return;
    };
    let allowed: &[&str] = &[
        "asyncapi",
        "id",
        "info",
        "servers",
        "defaultContentType",
        "channels",
        "operations",
        "components",
        "tags",
        "externalDocs",
    ];
    for (key, _) in entries {
        if !allowed.contains(&key.as_str()) && !key.starts_with("x-") {
            errors.push(format!("AsyncAPI: unknown top-level field '{key}'"));
        }
    }
    let v3 = match root.get("asyncapi").and_then(Value::as_str) {
        Some(version) if valid_version(version) => version.starts_with("3."),
        Some(version) => {
            errors.push(format!("AsyncAPI: unsupported version '{version}'"));
            false
        }
        None => {
            errors.push("AsyncAPI: missing required string field 'asyncapi'".to_string());
            false
        }
    };
    match root.get("info") {
        Some(info) => validate_info(info, errors),
        None => errors.push("AsyncAPI: missing required object 'info'".to_string()),
    }
    if let Some(servers) = root.get("servers") {
        validate_servers(servers, errors);
    }
    if let Some(content_type) = root.get("defaultContentType")
        && content_type
            .as_str()
            .is_none_or(|value| !value.contains('/'))
    {
        errors.push("AsyncAPI: defaultContentType must be a media type string".to_string());
    }
    let mut operation_ids = HashSet::new();
    match root.get("channels") {
        Some(channels) => validate_channels(channels, v3, &mut operation_ids, errors),
        None => errors.push("AsyncAPI: missing required object 'channels'".to_string()),
    }
    if let Some(operations) = root.get("operations") {
        validate_operations(operations, &mut operation_ids, errors);
    }
    if let Some(components) = root.get("components") {
        validate_components(components, errors);
    }
    util::validate_refs(root, "AsyncAPI", errors);
}

fn valid_version(version: &str) -> bool {
    let mut parts = version.split('.');
    matches!(parts.next(), Some("2") | Some("3"))
        && parts
            .next()
            .is_some_and(|minor| !minor.is_empty() && minor.chars().all(|ch| ch.is_ascii_digit()))
}

fn validate_info(info: &Value, errors: &mut Vec<String>) {
    if info.as_object().is_none() {
        errors.push("AsyncAPI: info must be an object".to_string());
        return;
    }
    match info.get("title").and_then(Value::as_str) {
        Some(title) if !title.trim().is_empty() => {}
        _ => errors.push("AsyncAPI: info.title must be a non-empty string".to_string()),
    }
    match info.get("version").and_then(Value::as_str) {
        Some(version) if !version.trim().is_empty() => {}
        _ => errors.push("AsyncAPI: info.version must be a non-empty string".to_string()),
    }
}

fn validate_servers(servers: &Value, errors: &mut Vec<String>) {
    let Some(entries) = servers.as_object() else {
        errors.push("AsyncAPI: servers must be an object".to_string());
        return;
    };
    for (name, server) in entries {
        if server.as_object().is_none() {
            errors.push(format!("AsyncAPI: servers.{name} must be an object"));
            continue;
        }
        for field in ["url", "protocol"] {
            match server.get(field).and_then(Value::as_str) {
                Some(value) if !value.trim().is_empty() => {}
                _ => errors.push(format!(
                    "AsyncAPI: servers.{name}.{field} must be a non-empty string"
                )),
            }
        }
    }
}

fn validate_channels(
    channels: &Value,
    v3: bool,
    operation_ids: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let Some(entries) = channels.as_object() else {
        errors.push("AsyncAPI: channels must be an object".to_string());
        return;
    };
    for (name, channel) in entries {
        let path = format!("#/channels/{}", escape_pointer(name));
        if channel.as_object().is_none() {
            errors.push(format!("AsyncAPI: {path} must be an object"));
            continue;
        }
        let address = if v3 {
            channel.get("address").and_then(Value::as_str)
        } else {
            Some(name.as_str())
        };
        let placeholders = if let Some(address) = address {
            validate_template(address, &path, errors)
        } else {
            Vec::new()
        };
        let declared = channel
            .get("parameters")
            .map(|value| validate_parameters(value, &format!("{path}/parameters"), errors))
            .unwrap_or_default();
        for placeholder in &placeholders {
            if !declared.contains(placeholder) {
                errors.push(format!(
                    "AsyncAPI: {path}: missing channel parameter '{placeholder}'"
                ));
            }
        }
        for parameter in &declared {
            if !placeholders.contains(parameter) {
                errors.push(format!(
                    "AsyncAPI: {path}: channel parameter '{parameter}' is not used in the address"
                ));
            }
        }
        if v3 {
            if let Some(messages) = channel.get("messages") {
                validate_messages_map(messages, &format!("{path}/messages"), errors);
            }
            for operation_key in ["publish", "subscribe"] {
                if let Some(operation) = channel.get(operation_key) {
                    validate_v2_operation(
                        operation,
                        &format!("{path}/{operation_key}"),
                        operation_ids,
                        errors,
                    );
                }
            }
        } else {
            let mut has_operation = false;
            for operation_key in ["publish", "subscribe"] {
                if let Some(operation) = channel.get(operation_key) {
                    has_operation = true;
                    validate_v2_operation(
                        operation,
                        &format!("{path}/{operation_key}"),
                        operation_ids,
                        errors,
                    );
                }
            }
            if !has_operation {
                errors.push(format!(
                    "AsyncAPI: {path}: channel must define 'publish' or 'subscribe'"
                ));
            }
        }
    }
}

fn validate_template(text: &str, path: &str, errors: &mut Vec<String>) -> Vec<String> {
    let mut names = Vec::new();
    let mut chars = text.chars().peekable();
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
                        errors.push(format!("AsyncAPI: {path}: nested '{{' in channel"));
                        break;
                    }
                    name.push(next);
                }
                if !closed {
                    errors.push(format!("AsyncAPI: {path}: unclosed channel parameter"));
                    break;
                }
                if name.trim().is_empty() {
                    errors.push(format!("AsyncAPI: {path}: empty channel parameter name"));
                } else {
                    names.push(name);
                }
            }
            '}' => errors.push(format!("AsyncAPI: {path}: unmatched '}}' in channel")),
            _ => {}
        }
    }
    names
}

fn validate_parameters(value: &Value, path: &str, errors: &mut Vec<String>) -> HashSet<String> {
    let Some(entries) = value.as_object() else {
        errors.push(format!("AsyncAPI: {path} must be an object"));
        return HashSet::new();
    };
    let mut names = HashSet::new();
    for (name, parameter) in entries {
        names.insert(name.clone());
        if parameter.as_object().is_none() {
            errors.push(format!("AsyncAPI: {path}/{name} must be an object"));
            continue;
        }
        if parameter.get("$ref").is_some() {
            continue;
        }
        if let Some(schema) = parameter.get("schema") {
            jsonschema::validate_schema_node(
                schema,
                "AsyncAPI",
                &format!("{path}/{name}/schema"),
                errors,
            );
        } else if parameter
            .as_object()
            .is_some_and(|entries| !entries.is_empty())
        {
            errors.push(format!(
                "AsyncAPI: {path}/{name}: parameter requires 'schema'"
            ));
        }
    }
    names
}

fn validate_v2_operation(
    operation: &Value,
    path: &str,
    operation_ids: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    if operation.as_object().is_none() {
        errors.push(format!("AsyncAPI: {path} must be an object"));
        return;
    }
    if let Some(id) = operation.get("operationId") {
        match id.as_str() {
            Some(id) if !id.trim().is_empty() => {
                if !operation_ids.insert(id.to_string()) {
                    errors.push(format!("AsyncAPI: duplicate operationId '{id}'"));
                }
            }
            Some(_) => errors.push(format!("AsyncAPI: {path}: operationId is empty")),
            None => errors.push(format!("AsyncAPI: {path}: operationId must be a string")),
        }
    }
    match operation.get("message") {
        Some(message) => {
            if let Some(one_of) = message.get("oneOf").and_then(Value::as_array) {
                for (index, item) in one_of.iter().enumerate() {
                    validate_message(item, &format!("{path}/message/oneOf/{index}"), errors);
                }
            } else {
                validate_message(message, &format!("{path}/message"), errors);
            }
        }
        None => errors.push(format!("AsyncAPI: {path}: missing required 'message'")),
    }
}

fn validate_operations(
    operations: &Value,
    operation_ids: &mut HashSet<String>,
    errors: &mut Vec<String>,
) {
    let Some(entries) = operations.as_object() else {
        errors.push("AsyncAPI: operations must be an object".to_string());
        return;
    };
    for (name, operation) in entries {
        if operation.as_object().is_none() {
            errors.push(format!("AsyncAPI: operations.{name} must be an object"));
            continue;
        }
        if let Some(id) = operation.get("operationId") {
            match id.as_str() {
                Some(id) if !id.trim().is_empty() => {
                    if !operation_ids.insert(id.to_string()) {
                        errors.push(format!("AsyncAPI: duplicate operationId '{id}'"));
                    }
                }
                _ => errors.push(format!(
                    "AsyncAPI: operations.{name}.operationId must be a non-empty string"
                )),
            }
        }
        match operation.get("action").and_then(Value::as_str) {
            Some("send" | "receive") => {}
            Some(other) => errors.push(format!(
                "AsyncAPI: operations.{name}: invalid action '{other}'"
            )),
            None => errors.push(format!(
                "AsyncAPI: operations.{name}: missing required action"
            )),
        }
    }
}

fn validate_components(components: &Value, errors: &mut Vec<String>) {
    let Some(entries) = components.as_object() else {
        errors.push("AsyncAPI: components must be an object".to_string());
        return;
    };
    for (key, value) in entries {
        if key.starts_with("x-") {
            continue;
        }
        if key == "schemas" {
            if let Some(schemas) = value.as_object() {
                for (name, schema) in schemas {
                    jsonschema::validate_schema_node(
                        schema,
                        "AsyncAPI",
                        &format!("#/components/schemas/{name}"),
                        errors,
                    );
                }
            } else {
                errors.push("AsyncAPI: components.schemas must be an object".to_string());
            }
        } else if key == "messages" {
            validate_messages_map(value, "#/components/messages", errors);
        } else if value.as_object().is_none() {
            errors.push(format!("AsyncAPI: components.{key} must be an object"));
        }
    }
}

fn validate_messages_map(messages: &Value, path: &str, errors: &mut Vec<String>) {
    let Some(entries) = messages.as_object() else {
        errors.push(format!("AsyncAPI: {path} must be an object"));
        return;
    };
    for (name, message) in entries {
        validate_message(message, &format!("{path}/{name}"), errors);
    }
}

fn validate_message(message: &Value, path: &str, errors: &mut Vec<String>) {
    if message.get("$ref").is_some() {
        return;
    }
    if message.as_object().is_none() {
        errors.push(format!("AsyncAPI: {path} must be an object"));
        return;
    }
    if let Some(payload) = message.get("payload") {
        jsonschema::validate_schema_node(payload, "AsyncAPI", &format!("{path}/payload"), errors);
    }
    if let Some(headers) = message.get("headers") {
        jsonschema::validate_schema_node(headers, "AsyncAPI", &format!("{path}/headers"), errors);
    }
    if let Some(content_type) = message.get("contentType")
        && content_type
            .as_str()
            .is_none_or(|value| !value.contains('/'))
    {
        errors.push(format!(
            "AsyncAPI: {path}/contentType must be a media type string"
        ));
    }
}

fn escape_pointer(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_asyncapi() {
        let valid = r##"{
            "asyncapi": "2.6.0",
            "info": {"title": "Events", "version": "1.0.0"},
            "channels": {
                "user/{id}": {
                    "parameters": {"id": {"schema": {"type": "string"}}},
                    "subscribe": {
                        "operationId": "onUser",
                        "message": {"payload": {"type": "object", "properties": {"id": {"type": "string"}}}}
                    }
                }
            }
        }"##;
        assert!(validate(valid).is_empty(), "{:?}", validate(valid));
        let yaml = "asyncapi: 2.6.0\ninfo:\n  title: Events\n  version: 1.0.0\nchannels:\n  events:\n    publish:\n      message:\n        payload:\n          type: string\n";
        assert!(validate(yaml).is_empty(), "{:?}", validate(yaml));
    }

    #[test]
    fn detects_asyncapi_errors() {
        let missing_param = r##"{
            "asyncapi": "2.6.0",
            "info": {"title": "Events", "version": "1"},
            "channels": {"/user/{id}": {"publish": {"message": {"payload": {"type": "string"}}}}}
        }"##;
        assert_eq!(validate(missing_param).len(), 1);
        let bad_ref = r##"{
            "asyncapi": "2.6.0",
            "info": {"title": "Events", "version": "1"},
            "channels": {"a": {"publish": {"message": {"$ref": "#/components/messages/Missing"}}}}
        }"##;
        assert_eq!(validate(bad_ref).len(), 1);
        let bad_schema = r##"{
            "asyncapi": "2.6.0",
            "info": {"title": "Events", "version": "1"},
            "channels": {"a": {"publish": {"message": {"payload": {"type": "nope"}}}}}
        }"##;
        assert_eq!(validate(bad_schema).len(), 1);
        let bad_parameter = r##"{
            "asyncapi": "2.6.0",
            "info": {"title": "Events", "version": "1"},
            "channels": {"/user/{id}": {"parameters": {"id": "bad"}, "publish": {"message": {"payload": {"type": "string"}}}}}
        }"##;
        assert_eq!(validate(bad_parameter).len(), 1);
    }
}
