use std::path::{Path, PathBuf};

use crate::features::FeatureResult;
use crate::features::tree::execute;

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    execute(args, cwd)
}

pub(super) fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-tree-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

pub(super) fn write(dir: &Path, name: &str, body: &str) {
    std::fs::write(dir.join(name), body).expect("write fixture");
}

pub(super) fn sample_tree() -> PathBuf {
    let dir = temp_dir("sample");
    std::fs::create_dir_all(dir.join("src/nested")).expect("create dirs");
    std::fs::create_dir_all(dir.join(".hidden-dir")).expect("create hidden dir");
    std::fs::create_dir_all(dir.join("target")).expect("create target");
    write(&dir, "a.txt", "hello");
    write(&dir, ".hidden", "secret");
    write(&dir, "src/main.rs", "fn main() {}\n");
    write(&dir, "src/nested/b.txt", "nested");
    write(&dir, ".hidden-dir/file", "hidden");
    write(&dir, "target/build", "ignored");
    dir
}
