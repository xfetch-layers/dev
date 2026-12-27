mod catalog;
mod help;
pub(crate) use catalog::collect;
#[cfg(test)]
use catalog::{candidates, version_from_output};
use help::help;

pub(crate) use catalog::TOOLS;

use serde_json::{Map, Value};

use crate::features::{FeatureResult, to_json, util};

#[cfg(test)]
mod tests;

pub(crate) fn json(tools: &[(String, Option<String>)]) -> Value {
    let mut map = Map::new();
    for (name, version) in tools {
        map.insert(
            name.clone(),
            version
                .as_ref()
                .map(|value| Value::String(value.clone()))
                .unwrap_or(Value::Null),
        );
    }
    Value::Object(map)
}

pub(crate) fn text(tools: &[(String, Option<String>)]) -> String {
    tools
        .iter()
        .map(|(name, version)| format!("{name}: {}", version.as_deref().unwrap_or("not found")))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn run(args: &[String]) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let tools = collect();
    let output = if json_output {
        to_json(&json(&tools))?
    } else {
        text(&tools)
    };
    Ok(FeatureResult::ok(output))
}
