mod help;
use help::help;
use std::path::Path;

use serde_json::{Value, json};

use crate::features::{FeatureResult, to_json, util};

pub(crate) const LANGUAGE_MARKERS: &[(&str, &str)] = &[
    ("Cargo.toml", "Rust"),
    ("package.json", "JavaScript/TypeScript"),
    ("tsconfig.json", "TypeScript"),
    ("pyproject.toml", "Python"),
    ("requirements.txt", "Python"),
    ("setup.py", "Python"),
    ("go.mod", "Go"),
    ("pom.xml", "Java"),
    ("build.gradle", "Java/Kotlin"),
    ("build.gradle.kts", "Kotlin"),
    ("CMakeLists.txt", "C/C++"),
    ("Makefile", "C/C++"),
    ("Gemfile", "Ruby"),
    ("composer.json", "PHP"),
    ("mix.exs", "Elixir"),
];

const MANAGER_MARKERS: &[(&str, &str)] = &[
    ("Cargo.lock", "cargo"),
    ("package-lock.json", "npm"),
    ("pnpm-lock.yaml", "pnpm"),
    ("yarn.lock", "yarn"),
    ("bun.lockb", "bun"),
    ("bun.lock", "bun"),
    ("poetry.lock", "poetry"),
    ("uv.lock", "uv"),
    ("Pipfile.lock", "pipenv"),
    ("requirements.txt", "pip"),
    ("go.mod", "go modules"),
    ("Gemfile.lock", "bundler"),
    ("composer.lock", "composer"),
];

const PROJECT_MARKERS: &[&str] = &[
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "CMakeLists.txt",
    "Makefile",
    "Dockerfile",
    "docker-compose.yml",
    "docker-compose.yaml",
    "compose.yml",
    "compose.yaml",
];

#[derive(Debug, Clone)]
pub(crate) struct Project {
    pub name: String,
    pub root: String,
    pub languages: Vec<String>,
    pub managers: Vec<String>,
    pub markers: Vec<String>,
}

impl Project {
    pub(crate) fn json(&self) -> Value {
        json!({
            "project": self.name,
            "root": self.root,
            "languages": self.languages,
            "managers": self.managers,
            "markers": self.markers,
        })
    }

    pub(crate) fn text(&self) -> String {
        format!(
            "project: {}\nroot: {}\nlanguages: {}\nmanagers: {}\nmarkers: {}",
            self.name,
            self.root,
            join_or_none(&self.languages),
            join_or_none(&self.managers),
            join_or_none(&self.markers)
        )
    }
}

pub(crate) fn detect(root: &Path) -> Project {
    let name = root
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project")
        .to_string();
    let markers = collect_markers(root);
    let mut languages = dedupe(
        LANGUAGE_MARKERS
            .iter()
            .filter(|(marker, _)| root.join(marker).exists())
            .map(|(_, language)| language.to_string())
            .collect(),
    );
    let mut managers = dedupe(
        MANAGER_MARKERS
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

fn collect_markers(root: &Path) -> Vec<String> {
    let mut markers = Vec::new();
    for marker in PROJECT_MARKERS {
        if root.join(marker).exists() {
            markers.push((*marker).to_string());
        }
    }
    markers
}

pub(crate) fn dedupe(values: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

pub(crate) fn join_or_none(values: &[String]) -> String {
    if values.is_empty() {
        "none".to_string()
    } else {
        values.join(", ")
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

