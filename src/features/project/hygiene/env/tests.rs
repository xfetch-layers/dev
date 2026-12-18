use super::*;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-project-env-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn compares_keys_without_leaking_values() {
    let dir = temp_dir("diff");
    std::fs::write(
        dir.join(".env"),
        "API_KEY=super-secret\nLOCAL_ONLY=hidden-value\n",
    )
    .expect("write .env");
    std::fs::write(
        dir.join(".env.example"),
        "API_KEY=example\nDATABASE_URL=postgres://example\n",
    )
    .expect("write example");
    let result = env(&["--json".to_string()], Some(dir.to_str().expect("cwd"))).expect("run");
    assert_eq!(result.exit_code, 0);
    assert!(!result.stdout.contains("super-secret"));
    assert!(!result.stdout.contains("hidden-value"));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).expect("json");
    assert_eq!(value["template"], ".env.example");
    assert_eq!(value["in_sync"], false);
    assert_eq!(value["files"][0]["path"], ".env");
    assert_eq!(value["files"][0]["keys"], 2);
    assert_eq!(value["files"][1]["path"], ".env.example");
    assert_eq!(value["files"][1]["keys"], 2);
    assert_eq!(value["missing"][0]["file"], ".env");
    assert_eq!(value["missing"][0]["key"], "DATABASE_URL");
    assert_eq!(value["extra"][0]["key"], "LOCAL_ONLY");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn handles_missing_env_files_and_in_sync_text() {
    let empty = temp_dir("empty");
    let result = env(&[], Some(empty.to_str().expect("cwd"))).expect("run");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains("no .env"));
    std::fs::remove_dir_all(&empty).expect("remove temp dir");

    let dir = temp_dir("sync");
    std::fs::write(dir.join(".env"), "A=1\n").expect("write env");
    std::fs::write(dir.join(".env.example"), "A=2\n").expect("write example");
    let result = env(&[], Some(dir.to_str().expect("cwd"))).expect("run");
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains("in sync"));
    assert!(!result.stdout.contains("A=1"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn rejects_unknown_arguments() {
    let dir = temp_dir("errors");
    assert!(env(&["--bogus".to_string()], Some(dir.to_str().expect("cwd"))).is_err());
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
