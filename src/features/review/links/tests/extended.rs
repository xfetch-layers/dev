use super::super::run;
use super::fixtures::{pairs, temp_dir, write};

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
    let pairs = pairs(broken);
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
