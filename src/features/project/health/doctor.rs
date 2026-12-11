use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::project::{detect, root as project_root};
use crate::features::to_json;
use crate::features::util;

use super::args::parse_json_flag;
use super::files::{ci_files, find_license, find_readme, lockfiles};

pub(crate) fn doctor(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, doctor_help)? else {
        return Ok(FeatureResult::ok(doctor_help()));
    };
    let root = project_root(cwd)?;
    let project = detect::detect(&root);

    let git_ok = util::run("git", &["rev-parse", "--show-toplevel"], cwd)
        .map(|captured| captured.success)
        .unwrap_or(false);

    let mut checks: Vec<Value> = Vec::new();
    let mut warnings = 0;
    let mut check = |name: &str, ok: bool, detail: &str| {
        if !ok {
            warnings += 1;
        }
        checks.push(json!({
            "check": name,
            "status": if ok { "ok" } else { "warn" },
            "detail": detail,
        }));
    };

    check("git", git_ok, if git_ok { "repository detected" } else { "not a git repository" });
    let readme = find_readme(&root);
    check("readme", readme.is_some(), readme.as_ref().map(|path| util::file_name(path)).unwrap_or_else(|| "missing".to_string()).as_str());
    let license = find_license(&root);
    check("license", license.is_some(), license.as_ref().map(|path| util::file_name(path)).unwrap_or_else(|| "missing".to_string()).as_str());
    let gitignore = root.join(".gitignore").is_file();
    check("gitignore", gitignore, if gitignore { ".gitignore present" } else { ".gitignore missing" });
    let editorconfig = root.join(".editorconfig").is_file();
    check("editorconfig", editorconfig, if editorconfig { ".editorconfig present" } else { ".editorconfig missing" });
    let ci = ci_files(&root);
    check("ci", !ci.is_empty(), &format!("{} CI config(s)", ci.len()));
    let lockfiles = lockfiles(&root);
    check("lockfile", !lockfiles.is_empty(), &if lockfiles.is_empty() { "none".to_string() } else { lockfiles.join(", ") });

    let mut toolchain = Vec::new();
    for pin in util::pinned_toolchain(&root) {
        let installed = util::tool_version(&pin.tool);
        let matches = installed
            .as_deref()
            .map(|value| util::version_matches(value, &pin.expected))
            .unwrap_or(false);
        if !matches {
            warnings += 1;
        }
        toolchain.push(json!({
            "tool": pin.tool,
            "expected": pin.expected,
            "source": pin.source,
            "installed": installed,
            "matches": matches,
        }));
    }

    let value = json!({
        "project": project.name,
        "root": project.root,
        "languages": project.languages,
        "managers": project.managers,
        "warnings": warnings,
        "checks": checks,
        "toolchain": toolchain,
    });
    let output = if json_output {
        to_json(&value)?
    } else {
        let mut text = format!(
            "project: {}\nroot: {}\nwarnings: {warnings}\n\n",
            project.name, project.root
        );
        for entry in &checks {
            text.push_str(&format!(
                "[{}] {:<12} {}\n",
                entry["status"].as_str().unwrap_or(""),
                entry["check"].as_str().unwrap_or(""),
                entry["detail"].as_str().unwrap_or("")
            ));
        }
        if !toolchain.is_empty() {
            text.push_str("\ntoolchain:\n");
            for entry in &toolchain {
                text.push_str(&format!(
                    "  {:<8} expected {:<12} installed {:<20} {}\n",
                    entry["tool"].as_str().unwrap_or(""),
                    entry["expected"].as_str().unwrap_or(""),
                    entry["installed"].as_str().unwrap_or("not found"),
                    if entry["matches"].as_bool().unwrap_or(false) { "ok" } else { "mismatch" }
                ));
            }
        }
        text.truncate(text.trim_end().len());
        text
    };
    Ok(FeatureResult::ok(output))
}

fn doctor_help() -> String {
    "Usage: xfetch dev project doctor [--json]\n\nAggregate project health checks.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}
