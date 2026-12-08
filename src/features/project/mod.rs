use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use xfetch_layer_api::LayerCommand;

use super::feature::Feature;
use super::{FeatureResult, to_json};

const USAGE: &str = "xfetch dev project [--json]";

const LANGUAGE_MARKERS: &[(&str, &str)] = &[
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

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let mut json_output = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }

    let root = project_root(cwd)?;
    let project = detect(&root);
    let output = if json_output {
        to_json(&project.json())?
    } else {
        project.text()
    };
    Ok(FeatureResult::ok(output))
}

pub(crate) struct ProjectFeature;

pub(crate) static FEATURE: ProjectFeature = ProjectFeature;

impl Feature for ProjectFeature {
    fn name(&self) -> &'static str {
        "project"
    }

    fn summary(&self) -> &'static str {
        "Project markers, languages and package managers"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "dev project".to_string(),
            description: "Show project markers, languages and package managers".to_string(),
            usage: "xfetch dev project [--json]".to_string(),
        }
    }
}
fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nShow project markers, languages and package managers.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n"
    )
}

fn project_root(cwd: Option<&str>) -> Result<PathBuf, String> {
    match cwd {
        Some(cwd) => Ok(PathBuf::from(cwd)),
        None => std::env::current_dir().map_err(|err| format!("cannot read current dir: {err}")),
    }
}

#[derive(Debug, Clone)]
struct Project {
    name: String,
    root: String,
    languages: Vec<String>,
    managers: Vec<String>,
    markers: Vec<String>,
}

impl Project {
    fn json(&self) -> Value {
        json!({
            "project": self.name,
            "root": self.root,
            "languages": self.languages,
            "managers": self.managers,
            "markers": self.markers,
        })
    }

    fn text(&self) -> String {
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

fn detect(root: &Path) -> Project {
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
        root: display_path(root),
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

fn dedupe(values: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

fn display_path(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

fn join_or_none(values: &[String]) -> String {
    if values.is_empty() {
        "none".to_string()
    } else {
        values.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-project-{}-{}-{}",
            tag,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_rust_and_node_markers() {
        let dir = temp_dir("markers");
        fs::write(dir.join("Cargo.toml"), "").unwrap();
        fs::write(dir.join("Cargo.lock"), "").unwrap();
        fs::write(dir.join("package.json"), "{}").unwrap();
        fs::write(dir.join("package-lock.json"), "{}").unwrap();

        let project = detect(&dir);
        assert_eq!(project.languages, vec!["JavaScript/TypeScript", "Rust"]);
        assert_eq!(project.managers, vec!["cargo", "npm"]);
        assert!(project.markers.contains(&"Cargo.toml".to_string()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn empty_project_has_no_languages_or_managers() {
        let dir = temp_dir("empty");
        let project = detect(&dir);
        assert!(project.languages.is_empty());
        assert!(project.managers.is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
