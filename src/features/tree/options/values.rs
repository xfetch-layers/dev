use dirrs::{SizeFormat, SortBy};

use super::super::help::help;

pub(super) fn next_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value\n\n{}", help()))
}

pub(super) fn extend_list(target: &mut Vec<String>, value: &str) {
    target.extend(
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_string),
    );
}

pub(super) fn parse_limit(value: &str) -> Result<usize, String> {
    parse_usize("--limit", value)
}

pub(super) fn parse_usize(flag: &str, value: &str) -> Result<usize, String> {
    value
        .parse()
        .map_err(|_| format!("invalid {flag} '{value}'\n\n{}", help()))
}

pub(super) fn parse_sort(value: &str) -> Result<SortBy, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "name" => Ok(SortBy::Name),
        "size" => Ok(SortBy::Size),
        "modified" | "mtime" => Ok(SortBy::Modified),
        _ => Err(format!("invalid --sort '{value}'\n\n{}", help())),
    }
}

pub(super) fn parse_size_format(value: &str) -> Result<SizeFormat, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "human" => Ok(SizeFormat::Human),
        "bytes" | "raw" => Ok(SizeFormat::Bytes),
        _ => Err(format!("invalid --size-format '{value}'\n\n{}", help())),
    }
}

pub(super) fn parse_byte_size(flag: &str, value: &str) -> Result<u64, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("invalid {flag} '{value}'\n\n{}", help()));
    }
    let split = value
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(value.len());
    let digits = &value[..split];
    if digits.is_empty() {
        return Err(format!("invalid {flag} '{value}'\n\n{}", help()));
    }
    let number: u64 = digits
        .parse()
        .map_err(|_| format!("invalid {flag} '{value}'\n\n{}", help()))?;
    let suffix = value[split..].trim().to_ascii_lowercase();
    let multiplier = match suffix.as_str() {
        "" | "b" => 1u64,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        "t" | "tb" | "tib" => 1024 * 1024 * 1024 * 1024,
        _ => return Err(format!("invalid {flag} '{value}'\n\n{}", help())),
    };
    number
        .checked_mul(multiplier)
        .ok_or_else(|| format!("invalid {flag} '{value}'\n\n{}", help()))
}
