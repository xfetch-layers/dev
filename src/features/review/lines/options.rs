use super::help::help;
use super::metric::Metric;
use super::values::{parse_languages, parse_limit};
use crate::features::project::languages::language::Language;
use crate::features::util;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) all: bool,
    pub(super) total: bool,
    pub(super) by_dir: bool,
    pub(super) summary: bool,
    pub(super) metric: Metric,
    pub(super) languages: Vec<Language>,
    pub(super) limit: Option<usize>,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(None);
    }
    let mut options = Options {
        json: false,
        all: false,
        total: false,
        by_dir: false,
        summary: false,
        metric: Metric::Default,
        languages: Vec::new(),
        limit: None,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--all" => options.all = true,
            "--total" => options.total = true,
            "--by-dir" | "--folders" => options.by_dir = true,
            "--summary" => options.summary = true,
            "--metric" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--metric needs a value\n\n{}", help()))?;
                options.metric = parse_metric(value)?;
            }
            value if value.starts_with("--metric=") => {
                options.metric = parse_metric(&value["--metric=".len()..])?;
            }
            "--language" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--language needs a value\n\n{}", help()))?;
                options.languages.extend(parse_languages(value)?);
            }
            value if value.starts_with("--language=") => {
                options
                    .languages
                    .extend(parse_languages(&value["--language=".len()..])?);
            }
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--limit needs a value\n\n{}", help()))?;
                options.limit = Some(parse_limit(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = Some(parse_limit(&value["--limit=".len()..])?);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if options.path.is_some() {
                    return Err(format!("unexpected argument '{value}'\n\n{}", help()));
                }
                options.path = Some(value.to_string());
            }
        }
        index += 1;
    }
    if options.all && options.path.is_some() {
        return Err(format!("--all cannot be combined with a path\n\n{}", help()));
    }
    Ok(Some(options))
}

fn parse_metric(value: &str) -> Result<Metric, String> {
    Metric::parse(value)
        .ok_or_else(|| format!("invalid --metric '{value}'\n\n{}", help()))
}
