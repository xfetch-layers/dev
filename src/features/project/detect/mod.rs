mod help;
use help::help;
mod markers;
mod project;

use std::path::Path;

use crate::features::{FeatureResult, to_json, util};

use markers::{collect_markers, dedupe};
pub(crate) use project::Project;

pub(crate) fn detect(root: &Path) -> Project {
    let name = root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project")
        .to_string();
    let markers = collect_markers(root);
    let mut languages = dedupe(
        markers::LANGUAGE_MARKERS
            .iter()
            .filter(|(marker, _)| root.join(marker).exists())
            .map(|(_, language)| language.to_string())
            .collect(),
    );
    let mut managers = dedupe(
        markers::MANAGER_MARKERS
            .iter()
            .filter(|(marker, _)| root.join(marker).exists())
            .map(|(_, manager)| manager.to_string())
            .collect(),
    );
    languages.sort();
    managers.sort();

    Project {
        name,
        root: util::display_path(root),
        languages,
        managers,
        markers,
    }
}

pub(crate) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let root = util::project_root(cwd)?;
    let project = detect(&root);
    let output = if json_output {
        to_json(&project.json())?
    } else {
        project.text()
    };
    Ok(FeatureResult::ok(output))
}
