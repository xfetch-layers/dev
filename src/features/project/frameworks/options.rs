use super::catalog::Kind;
use super::help;

const DEFAULT_LIMIT: usize = 20;
const MAX_FRAMEWORKS: usize = 64;

pub(super) struct Options {
    pub(super) json: bool,
    pub(super) glyphs: bool,
    pub(super) primary: bool,
    pub(super) limit: usize,
    pub(super) kinds: Option<Vec<Kind>>,
    pub(super) path: Option<String>,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut options = Options {
        json: false,
        glyphs: true,
        primary: false,
        limit: DEFAULT_LIMIT,
        kinds: None,
        path: None,
    };
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => options.json = true,
            "--glyphs" => options.glyphs = true,
            "--no-glyphs" => options.glyphs = false,
            "--primary" => options.primary = true,
            "-h" | "--help" => return Ok(None),
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--limit needs a value\n\n{}", help()))?;
                options.limit = parse_limit(value)?;
            }
            "--kind" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--kind needs a value\n\n{}", help()))?;
                options.kinds = Some(parse_kinds(value)?);
            }
            value if value.starts_with("--limit=") => {
                options.limit = parse_limit(&value["--limit=".len()..])?;
            }
            value if value.starts_with("--kind=") => {
                options.kinds = Some(parse_kinds(&value["--kind=".len()..])?);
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
    Ok(Some(options))
}

fn parse_limit(value: &str) -> Result<usize, String> {
    let limit: usize = value
        .parse()
        .map_err(|_| format!("invalid --limit '{value}'\n\n{}", help()))?;
    Ok(limit.min(MAX_FRAMEWORKS))
}

fn parse_kinds(value: &str) -> Result<Vec<Kind>, String> {
    let mut kinds = Vec::new();
    for part in value.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let kind = Kind::from_key(part)
            .ok_or_else(|| format!("unknown framework kind '{part}'\n\n{}", help()))?;
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    if kinds.is_empty() {
        return Err(format!("--kind needs at least one kind\n\n{}", help()));
    }
    Ok(kinds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_options() {
        let options = parse(&[
            "site".to_string(),
            "--no-glyphs".to_string(),
            "--primary".to_string(),
            "--kind".to_string(),
            "backend,testing".to_string(),
            "--limit".to_string(),
            "5".to_string(),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(options.path.as_deref(), Some("site"));
        assert!(!options.glyphs);
        assert!(options.primary);
        assert_eq!(options.limit, 5);
        assert_eq!(
            options.kinds,
            Some(vec![Kind::Backend, Kind::Testing])
        );

        assert!(parse(&["a".to_string(), "b".to_string()]).is_err());
        assert!(parse(&["--kind".to_string(), "nope".to_string()]).is_err());
        assert!(parse(&["--unknown".to_string()]).is_err());
    }
}
