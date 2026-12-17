use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-links-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(dir: &Path, name: &str, body: &str) {
    std::fs::write(dir.join(name), body).expect("write fixture");
}

#[test]
fn validates_links_across_supported_formats() {
    let dir = temp_dir("formats");
    write(
        &dir,
        "index.html",
        "<!doctype html>\n<link rel=\"stylesheet\" href=\"style.css\">\n<script src=\"app.js\"></script>\n<a id=\"top\" href=\"#top\">top</a>\n<a href=\"#missing\">missing</a>\n<a href=\"https://example.com\">external</a>\n",
    );
    write(&dir, "style.css", "body {\n  background: url(img/bg.png);\n}\n");
    write(
        &dir,
        "guide.md",
        "# Intro\n\n[home](index.html) [missing](nope.md) [local](#intro)\n",
    );
    write(&dir, "icon.svg", "<svg><image href=\"img/missing.png\"/></svg>\n");

    let result = run(&[dir.display().to_string(), "--json".to_string()], None).expect("run links");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["files"], 4);
    assert_eq!(value["links"], 10);
    let broken = value["broken"].as_array().expect("broken array");
    assert_eq!(broken.len(), 5);

    let pairs: Vec<(String, String)> = broken
        .iter()
        .map(|entry| {
            (
                entry["link"].as_str().unwrap_or("").to_string(),
                entry["reason"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    assert!(pairs.contains(&("app.js".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("#missing".to_string(), "missing anchor".to_string())));
    assert!(pairs.contains(&("img/bg.png".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("nope.md".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("img/missing.png".to_string(), "missing file".to_string())));
    assert!(!pairs.iter().any(|(link, _)| link == "https://example.com"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn accepts_single_file_and_rejects_unsupported_inputs() {
    let dir = temp_dir("single");
    write(&dir, "note.md", "# Note\n\n[missing](missing.md)\n");
    write(&dir, "note.txt", "[missing](missing.md)\n");

    let result = run(
        &[dir.join("note.md").display().to_string(), "--json".to_string()],
        None,
    )
    .expect("run single file");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["files"], 1);
    assert_eq!(value["links"], 1);
    assert_eq!(value["broken"].as_array().map(Vec::len), Some(1));

    let error = run(&[dir.join("note.txt").display().to_string()], None).expect_err("unsupported");
    assert!(error.contains("unsupported file type"));

    let empty = temp_dir("empty");
    let error = run(&[empty.display().to_string()], None).expect_err("empty directory");
    assert!(error.contains("no supported files found"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
    std::fs::remove_dir_all(&empty).expect("remove temp dir");
}

#[test]
fn validates_links_across_extended_formats() {
    let dir = temp_dir("extended");
    write(
        &dir,
        "guide.rst",
        "Title\n=====\n\n.. _intro:\nSee `Home <index.html>`_ and `missing <missing.rst>`_ and intro_.\n",
    );
    write(
        &dir,
        "manual.adoc",
        "= Manual\n\n[[intro]]\nSee <<intro>> and link:index.html[Home] and image::img/missing.png[Img].\n",
    );
    write(
        &dir,
        "notes.org",
        "* Intro\n:PROPERTIES:\n:CUSTOM_ID: intro\n:END:\nSee [[#intro][go]] and [[file:missing.org][missing]].\n",
    );
    write(
        &dir,
        "paper.tex",
        "\\label{sec:intro}\nSee \\ref{sec:intro} and \\href{index.html}{Home} and \\includegraphics{img/missing.png}.\n",
    );
    write(
        &dir,
        "doc.typ",
        "= Intro <intro>\nSee @intro and #link(\"index.html\")[Home] and #image(\"img/missing.png\").\n",
    );
    write(
        &dir,
        "refs.bib",
        "@misc{a,\n  url = {https://example.com},\n  file = {papers/missing.pdf}\n}\n",
    );
    write(
        &dir,
        "api.proto",
        "syntax = \"proto3\";\nimport \"missing.proto\";\n",
    );
    write(
        &dir,
        "openapi.yaml",
        "openapi: 3.1.0\ninfo:\n  title: Test\n  version: 1.0.0\npaths: {}\ncomponents:\n  schemas:\n    User:\n      $ref: ./missing-schema.yaml#/User\n",
    );
    write(&dir, "index.html", "<!doctype html><p>home</p>\n");
    write(
        &dir,
        "event.ics",
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTAMP:20260101T000000Z\r\nURL:https://example.com\r\nATTACH:files/missing.pdf\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );

    let result = run(&[dir.display().to_string(), "--json".to_string()], None).expect("run links");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["files"], 10);
    let broken = value["broken"].as_array().expect("broken array");
    let pairs: Vec<(String, String)> = broken
        .iter()
        .map(|entry| {
            (
                entry["link"].as_str().unwrap_or("").to_string(),
                entry["reason"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    assert!(pairs.contains(&("missing.rst".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("img/missing.png".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("missing.org".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("papers/missing.pdf".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("missing.proto".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&(
        "./missing-schema.yaml#/User".to_string(),
        "missing file".to_string()
    )));
    assert!(pairs.contains(&("files/missing.pdf".to_string(), "missing file".to_string())));
    assert!(!pairs.iter().any(|(link, _)| link.contains("index.html")));
    assert!(!pairs.iter().any(|(link, _)| link == "https://example.com"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn validates_anchors_in_target_files() {
    let dir = temp_dir("cross-anchors");
    write(&dir, "guide.md", "# Guide\n\n## Install\n");
    write(&dir, "page.html", "<!doctype html><div id=\"top\"></div>\n");
    write(
        &dir,
        "index.md",
        "# Index\n\n[ok](guide.md#install) [bad](guide.md#missing) [plain](guide.md) [html](page.html#top) [html-bad](page.html#other)\n",
    );

    let result = run(&[dir.display().to_string(), "--json".to_string()], None).expect("run links");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["links"], 5);
    let broken = value["broken"].as_array().expect("broken array");
    let pairs: Vec<(String, String)> = broken
        .iter()
        .map(|entry| {
            (
                entry["link"].as_str().unwrap_or("").to_string(),
                entry["reason"].as_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    assert_eq!(broken.len(), 2);
    assert!(pairs.contains(&(
        "guide.md#missing".to_string(),
        "missing anchor".to_string()
    )));
    assert!(pairs.contains(&(
        "page.html#other".to_string(),
        "missing anchor".to_string()
    )));
    assert!(!pairs.iter().any(|(link, _)| link == "guide.md#install"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn all_mode_reports_every_link_with_status_and_path() {
    let dir = temp_dir("all");
    write(
        &dir,
        "note.md",
        "# Note\n\n[ok](other.md) [missing](missing.md) [local](#note) [external](https://example.com)\n",
    );
    write(&dir, "other.md", "# Other\n");

    let result = run(
        &[
            dir.join("note.md").display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run all");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["valid"], false);
    let entries = value["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 4);
    let statuses: Vec<&str> = entries
        .iter()
        .map(|entry| entry["status"].as_str().unwrap_or(""))
        .collect();
    assert!(statuses.contains(&"ok"));
    assert!(statuses.contains(&"missing file"));
    assert!(statuses.contains(&"external"));
    assert!(entries.iter().all(|entry| entry["file"]
        .as_str()
        .unwrap_or("")
        .ends_with("note.md")));

    let result = run(
        &[dir.join("note.md").display().to_string(), "--all".to_string()],
        None,
    )
    .expect("run all text");
    for line in result.stdout.lines() {
        assert!(line.starts_with(&dir.join("note.md").display().to_string()), "{line}");
    }

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
