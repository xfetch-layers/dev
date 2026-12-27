use std::path::{Path, PathBuf};

use super::run;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-imports-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent");
    }
    std::fs::write(path, body).expect("write fixture");
}

#[test]
fn reports_missing_and_external_imports() {
    let dir = temp_dir("missing");
    write(
        &dir,
        "src/main.tsx",
        "import { util } from \"./util\";\nimport { Ui } from \"./ui\";\nimport { dir } from \"./dir\";\nimport React from \"react\";\nconst data = require(\"./data.json\");\nconst missing = import(\"./missing\");\n",
    );
    write(&dir, "src/util.ts", "export const util = 1;\n");
    write(&dir, "src/ui.tsx", "export const Ui = 1;\n");
    write(&dir, "src/dir/index.ts", "export const dir = 1;\n");
    write(&dir, "src/data.json", "{}\n");

    let result = run(
        &[
            dir.display().to_string(),
            "--all".to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run imports");
    assert_eq!(result.exit_code, 2);
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json output");
    assert_eq!(value["files"], 4);
    assert_eq!(value["imports"], 6);
    let broken = value["broken"].as_array().expect("broken array");
    assert_eq!(broken.len(), 1);
    assert_eq!(broken[0]["import"], "./missing");
    assert_eq!(broken[0]["kind"], "dynamic");
    assert_eq!(broken[0]["reason"], "missing file");
    let entries = value["entries"].as_array().expect("entries array");
    assert_eq!(entries.len(), 6);
    assert!(entries.iter().any(|entry| entry["status"] == "external"));
    assert!(entries.iter().any(|entry| entry["status"] == "missing"));
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry["status"] == "ok")
            .count(),
        4
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reports_success_and_rejects_unsupported_inputs() {
    let dir = temp_dir("single");
    write(&dir, "ok.ts", "import { dep } from \"./dep\";\n");
    write(&dir, "dep.ts", "export const dep = 1;\n");
    write(&dir, "note.txt", "import \"./missing\";\n");

    let result = run(
        &[dir.join("ok.ts").display().to_string()],
        None,
    )
    .expect("run single file");
    assert_eq!(result.exit_code, 0);
    assert_eq!(result.stdout, "ok: 1 import(s) in 1 file(s)");

    let error =
        run(&[dir.join("note.txt").display().to_string()], None).expect_err("unsupported");
    assert!(error.contains("unsupported file type for imports"));

    let empty = temp_dir("empty");
    let error = run(&[empty.display().to_string()], None).expect_err("empty directory");
    assert!(error.contains("no supported files found"));

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&empty);
}
