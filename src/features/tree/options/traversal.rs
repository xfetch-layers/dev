use super::Options;
use super::values::{next_value, parse_limit, parse_usize};

pub(super) fn parse_traversal(
    args: &[String],
    index: &mut usize,
    arg: &str,
    options: &mut Options,
) -> Result<bool, String> {
    match arg {
        "--limit" => {
            let value = next_value(args, index, "--limit")?;
            options.limit = Some(parse_limit(&value)?);
        }
        value if value.starts_with("--limit=") => {
            options.limit = Some(parse_limit(&value["--limit=".len()..])?);
        }
        "--max-files" => {
            let value = next_value(args, index, "--max-files")?;
            options.max_files = Some(parse_usize("--max-files", &value)?);
        }
        value if value.starts_with("--max-files=") => {
            options.max_files =
                Some(parse_usize("--max-files", &value["--max-files=".len()..])?);
        }
        "--max-depth" => {
            let value = next_value(args, index, "--max-depth")?;
            options.max_depth = Some(parse_usize("--max-depth", &value)?);
        }
        value if value.starts_with("--max-depth=") => {
            options.max_depth =
                Some(parse_usize("--max-depth", &value["--max-depth=".len()..])?);
        }
        _ => return Ok(false),
    }
    Ok(true)
}
