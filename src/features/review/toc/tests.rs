use super::*;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-toc-{tag}-{}-{}",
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
fn builds_toc_and_unique_slugs() {
    let outline = headings("# Title\n## One\n## One\n");
    assert_eq!(outline.len(), 3);
    assert_eq!(outline[1].slug, "one");
    assert_eq!(outline[2].slug, "one-1");
    assert!(render_toc(&outline).contains("- [One](#one)"));
}

#[test]
fn check_uses_extracted_links_and_ignores_code_blocks() {
    let dir = temp_dir("check");
    let path = dir.join("README.md");
    std::fs::write(
        &path,
        "# Title\n\n```\n[ignored](#missing)\n```\n\n`[also ignored](#missing)`\n\n[ok](#title) [bad](#other)\n",
    )
    .expect("write readme");
    let result = run(
        &[path.display().to_string(), "--check".to_string()],
        None,
    )
    .expect("run");
    assert_eq!(result.exit_code, 2);
    assert!(result.stdout.contains("1 missing anchor(s)"));
    assert!(result.stdout.contains("- #other"));
    assert!(!result.stdout.contains("#missing"));
    std::fs::remove_dir_all(&dir).expect("remove temp dir");
}
