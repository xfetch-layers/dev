use super::Options;
use super::values::{extend_list, next_value, parse_byte_size};

pub(super) fn parse_filters(
    args: &[String],
    index: &mut usize,
    arg: &str,
    options: &mut Options,
) -> Result<bool, String> {
    match arg {
        "--ext" | "--extension" => {
            let value = next_value(args, index, arg)?;
            extend_list(&mut options.include_extensions, &value);
        }
        value if value.starts_with("--ext=") => {
            extend_list(&mut options.include_extensions, &value["--ext=".len()..]);
        }
        value if value.starts_with("--extension=") => {
            extend_list(
                &mut options.include_extensions,
                &value["--extension=".len()..],
            );
        }
        "--exclude-ext" => {
            let value = next_value(args, index, "--exclude-ext")?;
            extend_list(&mut options.exclude_extensions, &value);
        }
        value if value.starts_with("--exclude-ext=") => {
            extend_list(
                &mut options.exclude_extensions,
                &value["--exclude-ext=".len()..],
            );
        }
        "--include" => {
            let value = next_value(args, index, "--include")?;
            options.include_names.push(value);
        }
        value if value.starts_with("--include=") => {
            options
                .include_names
                .push(value["--include=".len()..].to_string());
        }
        "--exclude" => {
            let value = next_value(args, index, "--exclude")?;
            options.exclude_names.push(value);
        }
        value if value.starts_with("--exclude=") => {
            options
                .exclude_names
                .push(value["--exclude=".len()..].to_string());
        }
        "--min-size" => {
            let value = next_value(args, index, "--min-size")?;
            options.min_size = Some(parse_byte_size("--min-size", &value)?);
        }
        value if value.starts_with("--min-size=") => {
            options.min_size =
                Some(parse_byte_size("--min-size", &value["--min-size=".len()..])?);
        }
        "--max-size" => {
            let value = next_value(args, index, "--max-size")?;
            options.max_size = Some(parse_byte_size("--max-size", &value)?);
        }
        value if value.starts_with("--max-size=") => {
            options.max_size =
                Some(parse_byte_size("--max-size", &value["--max-size=".len()..])?);
        }
        _ => return Ok(false),
    }
    Ok(true)
}
