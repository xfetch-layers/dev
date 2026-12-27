use super::super::run;
use super::fixtures::{pairs, temp_dir, write};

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

    let pairs = pairs(broken);
    assert!(pairs.contains(&("app.js".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("#missing".to_string(), "missing anchor".to_string())));
    assert!(pairs.contains(&("img/bg.png".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("nope.md".to_string(), "missing file".to_string())));
    assert!(pairs.contains(&("img/missing.png".to_string(), "missing file".to_string())));
    assert!(!pairs.iter().any(|(link, _)| link == "https://example.com"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
