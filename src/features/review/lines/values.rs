use super::help::help;
use crate::features::project::languages::language::Language;

pub(super) fn parse_languages(value: &str) -> Result<Vec<Language>, String> {
    let mut languages = Vec::new();
    for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
        let language = Language::from_key(name)
            .ok_or_else(|| format!("unknown language '{name}'\n\n{}", help()))?;
        if !languages.contains(&language) {
            languages.push(language);
        }
    }
    if languages.is_empty() {
        return Err(format!("--language needs at least one language\n\n{}", help()));
    }
    Ok(languages)
}

pub(super) fn parse_limit(value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))
}
