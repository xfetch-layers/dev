use crate::features::FeatureResult;
use crate::features::project::root as project_root;
use crate::features::to_json;
use crate::features::util;

use super::walk::{MAX_WALK_DEPTH, MAX_WALK_FILES, walk};

mod catalog;
mod manifests;
mod matchers;
mod options;
mod render;
mod scan;

pub(crate) fn frameworks(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(options) = options::parse(args)? else {
        return Ok(FeatureResult::ok(help()));
    };

    let root = match &options.path {
        Some(path) => {
            let resolved = util::resolve(cwd, path);
            if !resolved.is_dir() {
                return Err(format!(
                    "'{}' is not a directory\n\n{}",
                    resolved.display(),
                    help()
                ));
            }
            resolved
        }
        None => project_root(cwd)?,
    };
    let files = walk(&root, MAX_WALK_FILES, MAX_WALK_DEPTH);
    let scanned = files.len();
    let report = scan::scan(&root, &files);
    let manifests = report.manifests;
    let mut items = report.items;

    if let Some(kinds) = &options.kinds {
        items.retain(|(definition, _)| kinds.contains(&definition.kind));
    }
    items.sort_by(|(left_definition, left_sources), (right_definition, right_sources)| {
        left_definition
            .kind
            .cmp(&right_definition.kind)
            .then_with(|| right_sources.len().cmp(&left_sources.len()))
            .then_with(|| left_definition.name.cmp(right_definition.name))
    });
    items.truncate(if options.primary { 1 } else { options.limit });

    let output = if options.json {
        to_json(&render::value(&items, scanned, manifests))?
    } else {
        render::text(&items, scanned, manifests, options.glyphs)
    };
    Ok(FeatureResult::ok(output))
}

fn help() -> String {
    "Usage: xfetch dev project frameworks [path] [--primary] [--kind <list>] [--limit N] [--glyphs|--no-glyphs]\n\nDetect frameworks and tooling from manifests and config files.\n\nArguments:\n  [path]          Directory to scan (default: current directory)\n\nOptions:\n  --primary       Only show the predominant framework\n  --kind <list>   Only include these kinds: frontend, backend, mobile, desktop, ml, ui, build, testing\n  --limit <N>     Maximum frameworks (default: 20)\n  --glyphs        Show a Nerd Font glyph per framework (default)\n  --no-glyphs     Hide glyphs\n  --json          Print a JSON object\n  -h, --help\n".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_a_small_project() {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-dev-frameworks-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        std::fs::write(
            dir.join("package.json"),
            r#"{ "dependencies": { "next": "15.0.0", "react": "19.0.0" }, "devDependencies": { "vite": "6.0.0" } }"#,
        )
        .unwrap();
        std::fs::write(dir.join("vite.config.ts"), "export default {}").unwrap();

        let output = frameworks(&[], dir.to_str()).expect("run frameworks");
        assert_eq!(output.exit_code, 0);
        assert!(output.stdout.contains("Next.js"));
        assert!(output.stdout.contains("React"));
        assert!(output.stdout.contains("Vite"));
        assert!(output.stdout.contains("package.json"));

        let primary = frameworks(&["--primary".to_string()], dir.to_str()).unwrap();
        assert!(primary.stdout.starts_with("1 framework(s)"));

        let kinds = frameworks(
            &[
                "--json".to_string(),
                "--kind".to_string(),
                "build".to_string(),
            ],
            dir.to_str(),
        )
        .unwrap();
        let value: serde_json::Value = serde_json::from_str(&kinds.stdout).expect("json output");
        assert_eq!(value["count"], 1);
        assert_eq!(value["frameworks"][0]["name"], "Vite");

        let _ = std::fs::remove_dir_all(dir);
    }
}
