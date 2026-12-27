mod cargo;
mod duplicates;
mod expand;
mod go;
mod help;
mod lock;
mod model;
mod node;
mod python;
mod python_deps;
mod python_workspace;
mod render;

use help::help;
use model::{Member, Part};

use serde_json::json;

use crate::features::{FeatureResult, to_json};
use crate::features::util;
use crate::features::util::project_root;

pub(crate) fn workspace(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = project_root(cwd)?;
    let mut parts: Vec<Part> = Vec::new();
    if let Some(part) = cargo::discover(&root)? {
        parts.push(part);
    }
    if let Some(part) = node::discover(&root)? {
        parts.push(part);
    }
    if let Some(part) = go::discover(&root)? {
        parts.push(part);
    }
    if let Some(part) = python::discover(&root)? {
        parts.push(part);
    }
    let ecosystems: Vec<&str> = parts.iter().map(|part| part.ecosystem).collect();
    let duplicates = if ecosystems.is_empty() {
        Vec::new()
    } else {
        duplicates::collect(&root, &parts)
    };
    let mut members: Vec<Member> = parts.into_iter().flat_map(|part| part.members).collect();
    members.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.ecosystem.cmp(right.ecosystem))
            .then_with(|| left.name.cmp(&right.name))
    });
    let members_value: Vec<serde_json::Value> = members
        .iter()
        .map(|member| {
            json!({
                "path": member.path,
                "name": member.name,
                "version": member.version,
                "ecosystem": member.ecosystem,
            })
        })
        .collect();
    let output = if json_output {
        to_json(&json!({
            "is_workspace": !ecosystems.is_empty(),
            "ecosystems": ecosystems,
            "members": members_value,
            "duplicate_versions": duplicates,
        }))?
    } else if ecosystems.is_empty() {
        "not a workspace".to_string()
    } else {
        render::text(&ecosystems, &members_value, &duplicates)
    };
    Ok(FeatureResult::ok(output))
}

#[cfg(test)]
mod tests;
