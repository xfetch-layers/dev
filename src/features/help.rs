use super::registry;

pub(crate) const DESCRIPTION: &str = "Developer workflow toolkit for xfetch";

pub(crate) fn help() -> String {
    let features = registry::features();
    let names = features
        .iter()
        .map(|feature| feature.name())
        .collect::<Vec<_>>()
        .join("|");
    let mut output = format!(
        "Usage: xfetch dev <{names}>\n\n{DESCRIPTION}.\n\nOptions:\n  -h, --help    Show this help\n\nFeatures:\n"
    );
    for feature in features {
        output.push_str(&format!("  {:<9} {}\n", feature.name(), feature.summary()));
    }
    output.push_str("\nRun 'xfetch dev <feature> --help' for feature options.\n");
    output
}
