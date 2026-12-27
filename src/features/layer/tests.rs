use super::*;
use crate::features::FeatureResult;

fn run(parts: &[&str]) -> Result<FeatureResult, String> {
    let (name, args) = parts.split_first().expect("command");
    let feature = registry::find(name).expect("feature");
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    feature.run(&args, None)
}

fn run_help(parts: &[&str]) -> FeatureResult {
    let result = run(parts).expect("help result");
    assert_eq!(result.exit_code, 0, "{parts:?}: {}", result.stdout);
    result
}

#[test]
fn top_level_help_is_progressive() {
    let output = help();
    for feature in registry::features() {
        assert!(output.contains(feature.name()), "{}", feature.name());
        assert!(output.contains(feature.summary()), "{}", feature.name());
    }
    assert!(output.contains("Options:"));
    assert!(output.contains("-h, --help"));
    for leaked in ["--json", "--line", "--format", "--limit", "--schema"] {
        assert!(!output.contains(leaked), "top-level help leaked {leaked}");
    }
}

#[test]
fn feature_help_lists_only_its_commands() {
    for name in ["project", "tools", "review", "release"] {
        let result = run_help(&[name, "--help"]);
        assert!(result.stdout.contains("Usage: xfetch dev"), "{name}");
        assert!(result.stdout.contains("Commands:"), "{name}");
        assert!(result.stdout.contains("Run 'xfetch dev"), "{name}");
        for leaked in [
            "--json", "--line", "--format", "--limit", "--shell", "--schema",
        ] {
            assert!(
                !result.stdout.contains(leaked),
                "feature help {name} leaked {leaked}"
            );
        }
    }
    for name in ["summary", "check", "tree"] {
        let result = run_help(&[name, "--help"]);
        assert!(result.stdout.contains("Usage: xfetch dev"), "{name}");
        assert!(result.stdout.contains("Options:"), "{name}");
    }
}

#[test]
fn feature_help_with_leading_options_stays_at_feature_level() {
    for name in ["project", "tools", "review", "release"] {
        for args in [
            vec![name, "--json", "--help"],
            vec![name, "--bad", "--help"],
            vec![name, "bogus", "--help"],
        ] {
            let result = run_help(&args);
            assert!(result.stdout.contains("Commands:"), "{args:?}");
            assert!(!result.stdout.contains("--json"), "{args:?}");
        }
    }
}

#[test]
fn leaf_help_commands_are_updated_and_isolated() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["project", "detect"],
            "Usage: xfetch dev project [detect|project]",
        ),
        (
            &["project", "project"],
            "Usage: xfetch dev project [detect|project]",
        ),
        (&["project", "doctor"], "Usage: xfetch dev project doctor"),
        (&["project", "readme"], "Usage: xfetch dev project readme"),
        (&["project", "license"], "Usage: xfetch dev project license"),
        (
            &["project", "editorconfig"],
            "Usage: xfetch dev project editorconfig",
        ),
        (
            &["project", "structure"],
            "Usage: xfetch dev project structure",
        ),
        (
            &["project", "gitignore"],
            "Usage: xfetch dev project gitignore",
        ),
        (&["project", "env"], "Usage: xfetch dev project env"),
        (&["project", "todo"], "Usage: xfetch dev project todo"),
        (&["project", "scripts"], "Usage: xfetch dev project scripts"),
        (
            &["project", "languages"],
            "Usage: xfetch dev project languages",
        ),
        (
            &["project", "frameworks"],
            "Usage: xfetch dev project frameworks",
        ),
        (&["project", "size"], "Usage: xfetch dev project size"),
        (
            &["project", "container"],
            "Usage: xfetch dev project container",
        ),
        (
            &["project", "workspace"],
            "Usage: xfetch dev project workspace",
        ),
        (&["project", "deps"], "Usage: xfetch dev project deps"),
        (&["project", "ci"], "Usage: xfetch dev project ci"),
        (
            &["tools", "versions"],
            "Usage: xfetch dev tools [versions|list]",
        ),
        (
            &["tools", "list"],
            "Usage: xfetch dev tools [versions|list]",
        ),
        (&["tools", "env"], "Usage: xfetch dev tools env"),
        (&["tools", "path"], "Usage: xfetch dev tools path"),
        (&["tools", "toolchain"], "Usage: xfetch dev tools toolchain"),
        (&["review", "doc"], "Usage: xfetch dev review doc"),
        (&["review", "links"], "Usage: xfetch dev review links"),
        (&["review", "imports"], "Usage: xfetch dev review imports"),
        (&["review", "lines"], "Usage: xfetch dev review lines"),
        (&["review", "manifest"], "Usage: xfetch dev review manifest"),
        (&["review", "shell"], "Usage: xfetch dev review shell"),
        (
            &["review", "changelog"],
            "Usage: xfetch dev review changelog",
        ),
        (&["review", "toc"], "Usage: xfetch dev review toc"),
        (
            &["review", "schema"],
            "Usage: xfetch dev review schema check",
        ),
        (
            &["review", "schema", "check"],
            "Usage: xfetch dev review schema check",
        ),
        (&["review", "hygiene"], "Usage: xfetch dev review hygiene"),
        (&["release", "check"], "Usage: xfetch dev release [check]"),
        (&["release", "semver"], "Usage: xfetch dev release semver"),
        (&["release", "notes"], "Usage: xfetch dev release notes"),
        (&["summary"], "Usage: xfetch dev summary"),
        (&["check"], "Usage: xfetch dev check"),
        (&["tree"], "Usage: xfetch dev tree"),
    ];
    for (parts, expected) in cases {
        let mut args = parts.to_vec();
        args.push("--help");
        let result = run_help(&args);
        assert!(
            result.stdout.contains(expected),
            "{parts:?}: {}",
            result.stdout
        );
        assert!(!result.stdout.contains("Features:"), "{parts:?}");
        assert!(!result.stdout.contains("Commands:"), "{parts:?}");
    }
    let doc = run_help(&["review", "doc", "--help"]).stdout;
    assert!(!doc.contains("--schema"), "{doc}");
    let schema = run_help(&["review", "schema", "check", "--help"]).stdout;
    assert!(!schema.contains("--line"), "{schema}");
    let check = run_help(&["release", "check", "--help"]).stdout;
    assert!(!check.contains("semver"), "{check}");
}

#[test]
fn help_precedence_works_for_leaf_commands() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["project", "doctor", "--help", "--bad"],
            "Usage: xfetch dev project doctor",
        ),
        (
            &["tools", "env", "--help", "--bad"],
            "Usage: xfetch dev tools env",
        ),
        (
            &["release", "check", "--help", "--bad"],
            "Usage: xfetch dev release [check]",
        ),
        (
            &["review", "doc", "--help", "--bad"],
            "Usage: xfetch dev review doc",
        ),
        (
            &["project", "size", "--help", "--bad"],
            "Usage: xfetch dev project size",
        ),
        (
            &["project", "scripts", "--help", "--bad"],
            "Usage: xfetch dev project scripts",
        ),
        (
            &["project", "doctor", "--bad", "--help"],
            "Usage: xfetch dev project doctor",
        ),
        (
            &["review", "doc", "--bad", "--help"],
            "Usage: xfetch dev review doc",
        ),
        (
            &["review", "schema", "check", "--bad", "--help"],
            "Usage: xfetch dev review schema check",
        ),
        (
            &["project", "size", "help"],
            "Usage: xfetch dev project size",
        ),
        (
            &["project", "scripts", "help"],
            "Usage: xfetch dev project scripts",
        ),
        (&["review", "doc", "help"], "Usage: xfetch dev review doc"),
    ];
    for (parts, expected) in cases {
        let result = run_help(parts);
        assert!(result.stdout.contains(expected), "{parts:?}");
    }
}

#[test]
fn top_level_dispatch_help_and_precedence() {
    let strings =
        |parts: &[&str]| -> Vec<String> { parts.iter().map(|part| (*part).to_string()).collect() };
    assert!(resolve_command(&[]).expect("empty").is_none());
    assert!(
        resolve_command(&strings(&["--help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["--json", "--help"]))
            .expect("help")
            .is_none()
    );
    assert!(
        resolve_command(&strings(&["bogus", "--help"]))
            .expect("unknown with help")
            .is_none()
    );
    assert!(resolve_command(&strings(&["bogus"])).is_err());
    let feature = resolve_command(&strings(&["review"]))
        .expect("feature")
        .expect("known feature");
    assert_eq!(feature.name(), "review");
    assert!(
        resolve_command(&strings(&["review", "--help"]))
            .expect("feature help")
            .is_some()
    );
}

#[test]
fn help_text_matches_implemented_contracts() {
    let project = run_help(&["project", "--help"]).stdout;
    assert!(project.contains("alias: project"));
    assert!(project.contains("Lockfile summary"));
    assert!(project.contains(".dockerignore"));
    assert!(project.contains("Detect frameworks and tooling from manifests"));
    assert!(project.contains("Compare keys across .env"));
    let scripts = run_help(&["project", "scripts", "--help"]).stdout;
    assert!(scripts.contains("Aliases:"));
    assert!(scripts.contains("--type=<list>"));
    let languages = run_help(&["project", "languages", "--help"]).stdout;
    assert!(languages.contains("--limit=<N>"));
    let frameworks = run_help(&["project", "frameworks", "--help"]).stdout;
    assert!(frameworks.contains("--kind=<list>"));
    let deps = run_help(&["project", "deps", "--help"]).stdout;
    assert!(deps.contains("Summarise lockfiles"));
    assert!(!deps.contains("manifests"));
    let container = run_help(&["project", "container", "--help"]).stdout;
    assert!(container.contains(".dockerignore"));
    let size = run_help(&["project", "size", "--help"]).stdout;
    assert!(size.contains("--limit=<N>"));

    let tools = run_help(&["tools", "--help"]).stdout;
    assert!(tools.contains("alias: list"));
    let versions = run_help(&["tools", "list", "--help"]).stdout;
    assert!(versions.contains("[versions|list]"));

    let review = run_help(&["review", "--help"]).stdout;
    assert!(review.contains("schema check <doc>"));
    assert!(review.contains("lines <path>"));
    assert!(review.contains("imports <path>"));
    assert!(review.contains("hygiene <path>"));
    assert!(!review.contains("--schema"));
    let lines = run_help(&["review", "lines", "--help"]).stdout;
    assert!(lines.contains("--all"));
    assert!(lines.contains("--limit"));
    assert!(lines.contains("File or directory"));
    let doc = run_help(&["review", "doc", "--help"]).stdout;
    assert!(doc.contains("--format=<name>"));
    assert!(doc.contains("--line"));
    assert!(doc.contains("diagnostics"));
    let hygiene = run_help(&["review", "hygiene", "--help"]).stdout;
    assert!(hygiene.contains("--max-line"));
    assert!(hygiene.contains("file-hygiene"));
    let schema = run_help(&["review", "schema", "check", "--help"]).stdout;
    assert!(schema.contains("additionalProperties"));
    assert!(schema.contains("items"));
    assert!(schema.contains("minLength"));
    assert!(schema.contains("maximum"));
    assert!(schema.contains("--schema=<file>"));

    let release = run_help(&["release", "--help"]).stdout;
    assert!(release.contains("Verify versions and changelog consistency"));
    assert!(!release.contains("git state"));
    assert!(!release.contains("tag"));

    let tree = run_help(&["tree", "--help"]).stdout;
    assert!(tree.contains("--limit=<N>"));
    assert!(tree.contains("--hidden"));
    assert!(tree.contains("--dirs-only"));
    assert!(tree.contains("--size"));
    assert!(tree.contains("--metadata"));
    assert!(tree.contains("--stats"));
    assert!(tree.contains("--ascii"));
    assert!(tree.contains("--json"));
    assert!(tree.contains("--all"));
    assert!(tree.contains("--max-depth"));
}

#[test]
fn post_render_appends_code_and_comment_summary() {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-layer-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    std::fs::write(dir.join("main.rs"), "// c\nfn main() {}\n").unwrap();

    let mut request = LayerRequest::hook(
        "dev",
        LayerOperation::PostRender,
        None,
        None,
        Some(vec!["existing".to_string()]),
    );
    request.cwd = Some(dir.to_string_lossy().to_string());
    let response = apply_post_render(&request);
    assert_eq!(
        response.lines,
        Some(vec![
            "existing".to_string(),
            "code: 1".to_string(),
            "comments: 1".to_string(),
        ])
    );

    let description = build_description();
    assert!(description.hooks.contains(&"post_render".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}
