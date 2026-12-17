use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-schema-{tag}-{}-{}",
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
fn validates_matching_documents_and_reports_errors() {
    let dir = temp_dir("run");
    let schema = dir.join("schema.json");
    let good = dir.join("good.json");
    let bad = dir.join("bad.json");
    std::fs::write(
        &schema,
        r#"{"type":"object","required":["name"],"properties":{"name":{"type":"string"}}}"#,
    )
    .expect("write schema");
    std::fs::write(&good, r#"{"name":"ok"}"#).expect("write good");
    std::fs::write(&bad, r#"{"name":1}"#).expect("write bad");

    let valid = run(
        &[
            "check".to_string(),
            good.display().to_string(),
            "--schema".to_string(),
            schema.display().to_string(),
            "--json".to_string(),
        ],
        None,
    )
    .expect("run valid");
    assert_eq!(valid.exit_code, 0);
    let value: serde_json::Value = serde_json::from_str(&valid.stdout).expect("json");
    assert_eq!(value["valid"], true);

    let invalid = run(
        &[
            "check".to_string(),
            bad.display().to_string(),
            "--schema".to_string(),
            schema.display().to_string(),
        ],
        None,
    )
    .expect("run invalid");
    assert_eq!(invalid.exit_code, 2);
    assert!(invalid.stdout.contains("expected type string"));

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}

#[test]
fn accepts_yaml_schemas_and_rejects_bad_json() {
    let dir = temp_dir("yaml");
    let schema = dir.join("schema.yaml");
    let doc = dir.join("doc.json");
    let bad = dir.join("bad.json");
    std::fs::write(&schema, "type: object\nrequired:\n  - name\n").expect("write schema");
    std::fs::write(&doc, r#"{"name":"ok"}"#).expect("write doc");
    std::fs::write(&bad, "{").expect("write bad");

    let result = run(
        &[
            "check".to_string(),
            doc.display().to_string(),
            "--schema".to_string(),
            schema.display().to_string(),
        ],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 0);

    let error = run(
        &[
            "check".to_string(),
            bad.display().to_string(),
            "--schema".to_string(),
            schema.display().to_string(),
        ],
        None,
    )
    .expect_err("malformed document");
    assert!(error.contains("cannot parse"), "{error}");

    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
