// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashSet;

use super::xml::scan_tags;

pub(super) fn validate(text: &str) -> Vec<String> {
    let tags = match scan_tags(text) {
        Ok(tags) => tags,
        Err(err) => return vec![format!("SVG: {err}")],
    };
    let mut errors = Vec::new();
    if tags.first().is_some_and(|tag| tag.name != "svg") {
        errors.push(format!("line {}: root element must be <svg>", tags[0].line));
    }
    let mut ids: HashSet<String> = HashSet::new();
    for tag in &tags {
        if let Some((_, id)) = tag.attrs.iter().find(|(name, _)| name == "id")
            && !ids.insert(id.clone())
        {
            errors.push(format!("line {}: duplicate id '{id}'", tag.line));
        }
    }
    for tag in &tags {
        for (name, value) in &tag.attrs {
            if (name == "href" || name.ends_with(":href"))
                && let Some(target) = value.strip_prefix('#')
                && !target.is_empty()
                && !ids.contains(target)
            {
                errors.push(format!(
                    "line {}: unresolved reference '#{target}'",
                    tag.line
                ));
            }
            let mut rest = value.as_str();
            while let Some(index) = rest.find("url(#") {
                let tail = &rest[index + 5..];
                let Some(end) = tail.find(')') else {
                    break;
                };
                let target = tail[..end].trim().trim_matches(['\'', '"']);
                if !target.is_empty() && !ids.contains(target) {
                    errors.push(format!(
                        "line {}: unresolved reference '#{target}'",
                        tag.line
                    ));
                }
                rest = &tail[end..];
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_svg() {
        assert!(
            validate(
                "<svg xmlns=\"http://www.w3.org/2000/svg\"><defs><linearGradient id=\"g\"/></defs><rect fill=\"url(#g)\"/></svg>"
            )
            .is_empty()
        );
        assert_eq!(validate("<svg><g id=\"a\"/><g id=\"a\"/></svg>").len(), 1);
        assert_eq!(validate("<svg><use href=\"#missing\"/></svg>").len(), 1);
        assert_eq!(validate("<svg><rect></svg>").len(), 1);
    }
}
