use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::features::FeatureResult;
use crate::features::util;

use super::detect;

pub(crate) fn doctor(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, doctor_help)? else {
        return Ok(FeatureResult::ok(doctor_help()));
    };
    let root = super::root(cwd)?;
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
        crate::features::to_json(&value)?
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

pub(crate) fn readme(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, readme_help)? else {
        return Ok(FeatureResult::ok(readme_help()));
    };
    let root = super::root(cwd)?;
    let Some(path) = find_readme(&root) else {
        let value = json!({
            "path": Value::Null,
            "valid": false,
            "checks": { "title": false, "install": false, "usage": false, "license": false, "contributing": false, "tests": false, "badges": false },
            "errors": ["no README file found"],
        });
        let output = if json_output {
            crate::features::to_json(&value)?
        } else {
            "invalid: no README file found".to_string()
        };
        return Ok(FeatureResult::invalid(output));
    };
    let text = util::read_text(&path, 256 * 1024)?;
    let lower = text.to_ascii_lowercase();
    let trimmed = text.trim_start();
    let title = trimmed.starts_with("# ") || trimmed.starts_with('#');
    let install = lower.contains("install");
    let usage = lower.contains("usage") || lower.contains("getting started") || lower.contains("quick start");
    let license = lower.contains("license");
    let contributing = lower.contains("contribut");
    let tests = lower.contains("test");
    let badges = text.contains("[![") || text.contains("![");
    let required = [title, install, usage, license];
    let valid = required.iter().all(|value| *value);
    let value = json!({
        "path": util::display_path(&path),
        "valid": valid,
        "checks": {
            "title": title,
            "install": install,
            "usage": usage,
            "license": license,
            "contributing": contributing,
            "tests": tests,
            "badges": badges,
        },
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = format!("README: {}\n", util::display_path(&path));
        for (name, ok) in [
            ("title", title),
            ("install", install),
            ("usage", usage),
            ("license", license),
            ("contributing", contributing),
            ("tests", tests),
            ("badges", badges),
        ] {
            text.push_str(&format!("[{}] {name}\n", if ok { "ok" } else { "warn" }));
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

pub(crate) fn license(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, license_help)? else {
        return Ok(FeatureResult::ok(license_help()));
    };
    let root = super::root(cwd)?;
    let path = find_license(&root);
    let detected = path
        .as_ref()
        .and_then(|path| util::read_text(path, 16 * 1024).ok())
        .and_then(|text| detect_license(&text));
    let manifest = manifest_license(&root);
    let consistent = match (&detected, &manifest) {
        (Some(detected), Some(manifest)) => license_matches(detected, manifest),
        _ => true,
    };
    let valid = !(manifest.is_some() && detected.is_some() && !consistent);

    let value = json!({
        "license_file": path.as_ref().map(|path| util::display_path(path)),
        "detected": detected,
        "manifest": manifest,
        "consistent": consistent,
        "valid": valid,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = String::new();
        text.push_str(&format!(
            "license file: {}\n",
            value["license_file"].as_str().unwrap_or("none")
        ));
        text.push_str(&format!(
            "detected: {}\n",
            detected.as_deref().unwrap_or("unknown")
        ));
        text.push_str(&format!(
            "manifest: {}\n",
            manifest.as_deref().unwrap_or("none")
        ));
        text.push_str(&format!(
            "consistent: {}",
            if consistent { "yes" } else { "no" }
        ));
        text
    };
    if valid {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

pub(crate) fn editorconfig(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, editorconfig_help)? else {
        return Ok(FeatureResult::ok(editorconfig_help()));
    };
    let root = super::root(cwd)?;
    let path = root.join(".editorconfig");
    if !path.is_file() {
        let value = json!({ "path": Value::Null, "valid": true, "errors": [], "sections": 0, "note": "no .editorconfig" });
        let output = if json_output {
            crate::features::to_json(&value)?
        } else {
            "no .editorconfig (ok)".to_string()
        };
        return Ok(FeatureResult::ok(output));
    }
    let text = util::read_text(&path, 256 * 1024)?;
    let (sections, errors) = validate_editorconfig(&text);
    let valid = errors.is_empty();
    let value = json!({
        "path": util::display_path(&path),
        "valid": valid,
        "sections": sections,
        "errors": errors,
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else if valid {
        format!("ok: {} ({sections} section(s))", util::display_path(&path))
    } else {
        let mut text = format!("invalid: {}\n", util::display_path(&path));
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

pub(crate) fn structure(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = parse_json_flag(args, structure_help)? else {
        return Ok(FeatureResult::ok(structure_help()));
    };
    let root = super::root(cwd)?;
    let project = detect::detect(&root);
    let mut expected: Vec<(String, bool)> = vec![
        ("README".to_string(), find_readme(&root).is_some()),
        ("LICENSE".to_string(), find_license(&root).is_some()),
        (".gitignore".to_string(), root.join(".gitignore").is_file()),
    ];
    for language in &project.languages {
        match language.as_str() {
            "Rust" => {
                expected.push(("Cargo.toml".to_string(), root.join("Cargo.toml").is_file()));
                expected.push((
                    "src/{main,lib}.rs".to_string(),
                    root.join("src/main.rs").is_file() || root.join("src/lib.rs").is_file(),
                ));
            }
            "JavaScript/TypeScript" | "TypeScript" => {
                expected.push(("package.json".to_string(), root.join("package.json").is_file()));
                expected.push((
                    "src/ or index.{js,ts}".to_string(),
                    root.join("src").is_dir() || root.join("index.js").is_file() || root.join("index.ts").is_file(),
                ));
            }
            "Python" => expected.push((
                "pyproject.toml / requirements.txt".to_string(),
                root.join("pyproject.toml").is_file() || root.join("requirements.txt").is_file() || root.join("setup.py").is_file(),
            )),
            "Go" => {
                expected.push(("go.mod".to_string(), root.join("go.mod").is_file()));
                expected.push((
                    "main.go or cmd/".to_string(),
                    root.join("main.go").is_file() || root.join("cmd").is_dir(),
                ));
            }
            _ => {}
        }
    }
    let missing: Vec<String> = expected
        .iter()
        .filter(|(_, present)| !present)
        .map(|(name, _)| name.clone())
        .collect();
    let value = json!({
        "languages": project.languages,
        "checks": expected.iter().map(|(name, present)| json!({ "path": name, "present": present })).collect::<Vec<_>>(),
        "missing": missing,
        "complete": missing.is_empty(),
    });
    let output = if json_output {
        crate::features::to_json(&value)?
    } else {
        let mut text = String::new();
        for (name, present) in &expected {
            text.push_str(&format!("[{}] {name}\n", if *present { "ok" } else { "missing" }));
        }
        text.truncate(text.trim_end().len());
        text
    };
    if missing.is_empty() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn parse_json_flag(args: &[String], help: fn() -> String) -> Result<Option<bool>, String> {
    let mut json_output = false;
    let mut help_requested = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "-h" | "--help" => help_requested = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    Ok((!help_requested).then_some(json_output))
}

pub(crate) fn find_readme(root: &Path) -> Option<PathBuf> {
    find_named(root, |name| {
        let lower = name.to_ascii_lowercase();
        lower.starts_with("readme")
            && matches!(
                Path::new(name).extension().and_then(|ext| ext.to_str()),
                Some("md") | Some("markdown") | Some("rst") | Some("txt") | None
            )
    })
}

pub(crate) fn find_license(root: &Path) -> Option<PathBuf> {
    find_named(root, |name| {
        let upper = name.to_ascii_uppercase();
        upper.starts_with("LICENSE") || upper.starts_with("LICENCE") || upper.starts_with("COPYING")
    })
}

fn find_named(root: &Path, predicate: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && let Some(name) = path.file_name().and_then(|name| name.to_str())
            && predicate(name)
        {
            found.push(path);
        }
    }
    found.sort();
    found.into_iter().next()
}

pub(crate) fn ci_files(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for candidate in [
        ".gitlab-ci.yml",
        ".circleci/config.yml",
        "azure-pipelines.yml",
        "Jenkinsfile",
        ".travis.yml",
        "bitbucket-pipelines.yml",
        ".drone.yml",
    ] {
        if root.join(candidate).is_file() {
            files.push(candidate.to_string());
        }
    }
    if let Ok(entries) = fs::read_dir(root.join(".github/workflows")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && (name.ends_with(".yml") || name.ends_with(".yaml"))
            {
                files.push(format!(".github/workflows/{name}"));
            }
        }
    }
    files.sort();
    files
}

pub(crate) fn lockfiles(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for candidate in [
        "Cargo.lock",
        "package-lock.json",
        "pnpm-lock.yaml",
        "yarn.lock",
        "bun.lockb",
        "bun.lock",
        "poetry.lock",
        "uv.lock",
        "Pipfile.lock",
        "go.sum",
        "Gemfile.lock",
        "composer.lock",
    ] {
        if root.join(candidate).is_file() {
            files.push(candidate.to_string());
        }
    }
    files
}

fn detect_license(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("gnu affero general public license") {
        Some("AGPL".to_string())
    } else if lower.contains("gnu lesser general public license") {
        Some("LGPL".to_string())
    } else if lower.contains("gnu general public license") {
        Some("GPL".to_string())
    } else if lower.contains("apache license") {
        Some("Apache-2.0".to_string())
    } else if lower.contains("mozilla public license") {
        Some("MPL-2.0".to_string())
    } else if lower.contains("mit license") || lower.contains("permission is hereby granted, free of charge") {
        Some("MIT".to_string())
    } else if lower.contains("bsd 3-clause") || lower.contains("redistribution and use in source and binary forms") {
        Some("BSD".to_string())
    } else if lower.contains("isc license") || lower.contains("permission to use, copy, modify, and/or distribute") {
        Some("ISC".to_string())
    } else if lower.contains("this is free and unencumbered software released into the public domain") {
        Some("Unlicense".to_string())
    } else {
        None
    }
}

fn manifest_license(root: &Path) -> Option<String> {
    if let Ok(text) = fs::read_to_string(root.join("Cargo.toml"))
        && let Some(value) = crate::features::util::parse_toml(&text)
        && let Some(license) = value
            .get("package")
            .and_then(|package| package.get("license"))
            .and_then(toml::Value::as_str)
    {
        return Some(license.to_string());
    }
    if let Ok(text) = fs::read_to_string(root.join("package.json"))
        && let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(license) = value.get("license").and_then(Value::as_str)
    {
        return Some(license.to_string());
    }
    None
}

fn license_matches(detected: &str, manifest: &str) -> bool {
    let detected = detected.to_ascii_lowercase();
    let manifest = manifest.to_ascii_lowercase();
    let token = manifest
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|part| part.len() > 2);
    match token {
        Some(token) => detected.contains(token),
        None => false,
    }
}

fn validate_editorconfig(text: &str) -> (usize, Vec<String>) {
    let mut sections = 0usize;
    let mut errors = Vec::new();
    let mut in_section = false;
    let mut saw_root = false;
    for (number, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            if line.ends_with(']') && line.len() > 2 {
                sections += 1;
                in_section = true;
            } else {
                errors.push(format!("line {}: malformed section header", number + 1));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            errors.push(format!("line {}: expected 'key = value'", number + 1));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if !in_section {
            if key.eq_ignore_ascii_case("root") {
                saw_root = value.eq_ignore_ascii_case("true");
                if !saw_root {
                    errors.push("root must be true at the top of the file".to_string());
                }
            } else {
                errors.push(format!("line {}: property outside a section", number + 1));
            }
            continue;
        }
        if let Some(problem) = validate_editorconfig_property(key, value) {
            errors.push(format!("line {}: {problem}", number + 1));
        }
    }
    if !saw_root {
        errors.push("missing 'root = true'".to_string());
    }
    (sections, errors)
}

fn validate_editorconfig_property(key: &str, value: &str) -> Option<String> {
    let key = key.to_ascii_lowercase();
    let value_lower = value.to_ascii_lowercase();
    match key.as_str() {
        "indent_style" if !matches!(value_lower.as_str(), "tab" | "space") => {
            Some("indent_style must be tab or space".to_string())
        }
        "end_of_line" if !matches!(value_lower.as_str(), "lf" | "crlf" | "cr") => {
            Some("end_of_line must be lf, crlf or cr".to_string())
        }
        "charset"
            if !matches!(
                value_lower.as_str(),
                "utf-8" | "utf-8-bom" | "latin1" | "utf-16be" | "utf-16le"
            ) =>
        {
            Some("charset is not a known value".to_string())
        }
        "trim_trailing_whitespace" | "insert_final_newline"
            if !matches!(value_lower.as_str(), "true" | "false") =>
        {
            Some(format!("{key} must be true or false"))
        }
        "indent_size" | "max_line_length" | "tab_width"
            if !value_lower.eq_ignore_ascii_case("tab") && value_lower.parse::<u32>().is_err() =>
        {
            Some(format!("{key} must be a number or 'tab'"))
        }
        _ => None,
    }
}

fn doctor_help() -> String {
    "Usage: xfetch dev project doctor [--json]\n\nAggregate project health checks.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn readme_help() -> String {
    "Usage: xfetch dev project readme [--json]\n\nCheck README structure (title, install, usage, license, contributing, tests, badges).\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn license_help() -> String {
    "Usage: xfetch dev project license [--json]\n\nDetect the license file and compare it with manifest metadata.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn editorconfig_help() -> String {
    "Usage: xfetch dev project editorconfig [--json]\n\nValidate .editorconfig structure and values.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

fn structure_help() -> String {
    "Usage: xfetch dev project structure [--json]\n\nCheck expected files for the detected project type.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mit_license() {
        assert_eq!(detect_license("MIT License\n\nPermission is hereby granted, free of charge"), Some("MIT".to_string()));
    }

    #[test]
    fn validates_editorconfig_values() {
        let (sections, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
        assert_eq!(sections, 1);
        assert!(errors.is_empty());
    }

    #[test]
    fn flags_bad_editorconfig() {
        let (_, errors) = validate_editorconfig("root = true\n\n[*]\nindent_style = tabs\nend_of_line = mac\n");
        assert_eq!(errors.len(), 2);
    }
}
