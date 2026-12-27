use super::super::catalog::Definition;
use super::super::scan::Source;
use super::{evidence, version_of};

pub(in crate::features::project::frameworks) fn text(
    items: &[(&'static Definition, Vec<Source>)],
    scanned: usize,
    manifests: usize,
    glyphs: bool,
) -> String {
    if items.is_empty() {
        return format!("no frameworks detected ({scanned} files scanned)");
    }
    let name_width = items
        .iter()
        .map(|(definition, _)| definition.name.chars().count())
        .max()
        .unwrap_or(0);
    let kind_width = items
        .iter()
        .map(|(definition, _)| definition.kind.key().len())
        .max()
        .unwrap_or(0);
    let version_width = items
        .iter()
        .map(|(_, sources)| {
            version_of(sources)
                .map(|version| version.chars().count())
                .unwrap_or(1)
        })
        .max()
        .unwrap_or(1);
    let mut output = format!(
        "{} framework(s) in {manifests} manifest(s)  ({scanned} files scanned)\n\n",
        items.len(),
    );
    for (definition, sources) in items {
        let prefix = if glyphs {
            format!("{} ", definition.glyph())
        } else {
            String::new()
        };
        let version = version_of(sources).unwrap_or_else(|| "-".to_string());
        output.push_str(&format!(
            "{prefix}{:<name_width$}  {:<kind_width$}  {:<version_width$}  {}\n",
            definition.name,
            definition.kind.key(),
            version,
            evidence(sources),
            name_width = name_width,
            kind_width = kind_width,
            version_width = version_width,
        ));
    }
    let length = output.trim_end().len();
    output.truncate(length);
    output
}
