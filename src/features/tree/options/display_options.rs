use super::Options;
use super::values::{next_value, parse_size_format, parse_sort};

pub(super) fn parse_display_options(
    args: &[String],
    index: &mut usize,
    arg: &str,
    options: &mut Options,
) -> Result<bool, String> {
    match arg {
        "--sort" => {
            let value = next_value(args, index, "--sort")?;
            options.sort = parse_sort(&value)?;
        }
        value if value.starts_with("--sort=") => {
            options.sort = parse_sort(&value["--sort=".len()..])?;
        }
        "--root-label" => {
            let value = next_value(args, index, "--root-label")?;
            options.root_label = Some(value);
        }
        value if value.starts_with("--root-label=") => {
            options.root_label = Some(value["--root-label=".len()..].to_string());
        }
        "--size-format" => {
            let value = next_value(args, index, "--size-format")?;
            options.size_format = parse_size_format(&value)?;
        }
        value if value.starts_with("--size-format=") => {
            options.size_format = parse_size_format(&value["--size-format=".len()..])?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
