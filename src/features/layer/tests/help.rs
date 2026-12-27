use crate::features::help::help;
use crate::features::registry;

use super::run_help;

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
