use super::run_help;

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
    assert!(project.contains("ports"));
    assert!(project.contains("Workspace members"));
    let ports = run_help(&["project", "ports", "--help"]).stdout;
    assert!(ports.contains("EXPOSE"));
    assert!(ports.contains("Compose"));
    let workspace = run_help(&["project", "workspace", "--help"]).stdout;
    assert!(workspace.contains("Node"));
    assert!(workspace.contains("Go"));
    assert!(workspace.contains("Python"));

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
    assert!(lines.contains("--by-dir"));
    assert!(lines.contains("--folders"));
    assert!(lines.contains("--summary"));
    assert!(lines.contains("--metric"));
    assert!(lines.contains("--total"));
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
