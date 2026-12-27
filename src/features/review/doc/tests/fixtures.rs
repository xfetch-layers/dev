use std::fs;
use std::path::PathBuf;

pub(super) fn temp_file(tag: &str, extension: &str, body: &str) -> PathBuf {
    let dir = temp_dir(tag);
    let path = dir.join(format!("doc.{extension}"));
    fs::write(&path, body).expect("write document");
    path
}

pub(super) fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-review-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}
