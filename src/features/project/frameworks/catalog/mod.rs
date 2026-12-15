mod backend;
mod build;
mod desktop;
mod frontend;
mod ml;
mod mobile;
mod testing;
mod ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Frontend,
    Backend,
    Mobile,
    Desktop,
    Ml,
    Ui,
    Build,
    Testing,
}

impl Kind {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Frontend => "frontend",
            Self::Backend => "backend",
            Self::Mobile => "mobile",
            Self::Desktop => "desktop",
            Self::Ml => "ml",
            Self::Ui => "ui",
            Self::Build => "build",
            Self::Testing => "testing",
        }
    }

    pub(super) fn from_key(value: &str) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "frontend" => Self::Frontend,
            "backend" => Self::Backend,
            "mobile" => Self::Mobile,
            "desktop" => Self::Desktop,
            "ml" => Self::Ml,
            "ui" => Self::Ui,
            "build" => Self::Build,
            "testing" => Self::Testing,
            _ => return None,
        })
    }

    pub(super) fn glyph(self) -> char {
        match self {
            Self::Frontend => '\u{e736}',
            Self::Backend => '\u{f233}',
            Self::Mobile => '\u{f3cd}',
            Self::Desktop => '\u{f108}',
            Self::Ml => '\u{f1c0}',
            Self::Ui => '\u{f1fc}',
            Self::Build => '\u{f085}',
            Self::Testing => '\u{f0ad}',
        }
    }
}

pub(super) struct Definition {
    pub(super) name: &'static str,
    pub(super) key: &'static str,
    pub(super) kind: Kind,
    pub(super) glyph: Option<char>,
    pub(super) deps: &'static [&'static str],
    pub(super) files: &'static [&'static str],
}

impl Definition {
    pub(super) fn glyph(&self) -> char {
        self.glyph.unwrap_or_else(|| self.kind.glyph())
    }
}

pub(super) fn catalog() -> impl Iterator<Item = &'static Definition> {
    frontend::ENTRIES
        .iter()
        .chain(backend::entries())
        .chain(mobile::ENTRIES.iter())
        .chain(desktop::ENTRIES.iter())
        .chain(ml::ENTRIES.iter())
        .chain(ui::ENTRIES.iter())
        .chain(build::ENTRIES.iter())
        .chain(testing::ENTRIES.iter())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keys_are_unique() {
        let mut keys: Vec<&str> = catalog().map(|definition| definition.key).collect();
        let total = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), total);
        for definition in catalog() {
            assert!(!definition.name.is_empty());
            assert!(!definition.deps.is_empty() || !definition.files.is_empty());
        }
    }
}
