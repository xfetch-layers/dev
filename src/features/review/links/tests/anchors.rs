use super::super::run;
use super::fixtures::{pairs, temp_dir, write};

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
    let pairs = pairs(broken);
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
