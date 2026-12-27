use std::fs;

use super::super::run;
use super::fixtures::temp_dir;

#[test]
fn all_mode_infers_formats_and_prefixes_paths() {
    let dir = temp_dir("all");
    fs::create_dir_all(&dir).expect("create temp dir");
    fs::write(dir.join("good.md"), "# Good\n").expect("write good");
    fs::write(dir.join("bad.json"), "{").expect("write bad");

    let result = run(&[dir.display().to_string(), "--all".to_string()], None).expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("good.md: ok (md)"), "{}", result.stdout);
    assert!(result.stdout.contains("bad.json:"), "{}", result.stdout);

    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run json");
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["format"], "all");
    assert_eq!(value["files"], 2);
    let results = value["results"].as_array().expect("results");
    let formats: Vec<&str> = results
        .iter()
        .map(|entry| entry["format"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(formats, ["json", "md"]);
    let _ = fs::remove_dir_all(&dir);
}
