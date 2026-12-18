mod help;
use help::help;

use serde_json::json;

use reviewers::hygiene::{
    DEFAULT_MAX_LINE_LENGTH, FileReport, Options, check_file, check_files,
};

use crate::features::review::files::{collect_files, read_text};
use crate::features::{FeatureResult, to_json, util};

pub(super) fn run(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut max_line = DEFAULT_MAX_LINE_LENGTH;
    let mut path = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => json_output = true,
            "--max-line" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("--max-line needs a value\n\n{}", help()))?;
                max_line = parse_max_line(value)?;
            }
            value if value.starts_with("--max-line=") => {
                max_line = parse_max_line(&value["--max-line=".len()..])?;
            }
            "-h" | "--help" => return Ok(FeatureResult::ok(help())),
            value if value.starts_with('-') => {
                return Err(format!("unknown argument '{value}'\n\n{}", help()));
            }
            value => {
                if path.is_some() {
                    return Err(format!("only one path is accepted\n\n{}", help()));
                }
                path = Some(value.to_string());
            }
        }
        index += 1;
    }
    let path = path.ok_or_else(|| format!("missing path\n\n{}", help()))?;
    let resolved = util::resolve(cwd, &path);
    let files = collect_files(&resolved)?;
    if files.is_empty() {
        return Err(format!("no files found under '{}'", resolved.display()));
    }
    let options = Options {
        max_line_length: Some(max_line),
        ..Options::default()
    };

    if resolved.is_file() {
        let display = resolved.display().to_string();
        let text = read_text(&resolved).ok_or_else(|| {
            format!(
                "cannot read '{display}': not a UTF-8 text file or exceeds the 4 MiB limit"
            )
        })?;
        let report = check_file(&display, &text, options);
        let output = if json_output {
            to_json(&json!({
                "path": resolved.display().to_string(),
                "max_line": max_line,
                "valid": report.is_valid(),
                "issues": issues_json(&report),
            }))?
        } else if report.is_valid() {
            format!("ok: {}", resolved.display())
        } else {
            let mut output = format!("invalid: {}\n", resolved.display());
            for issue in &report.issues {
                output.push_str(&format!("- {}\n", issue.message));
            }
            output.trim_end().to_string()
        };
        return if report.is_valid() {
            Ok(FeatureResult::ok(output))
        } else {
            Ok(FeatureResult::invalid(output))
        };
    }

    let summary = check_files(
        files.iter().filter_map(|file| {
            let text = read_text(file)?;
            Some((file.display().to_string(), text))
        }),
        options,
    );
    let invalid = summary.invalid_files();
    let output = if json_output {
        to_json(&json!({
            "path": resolved.display().to_string(),
            "max_line": max_line,
            "valid": summary.is_valid(),
            "files": summary.files,
            "invalid": invalid,
            "issues": summary.issue_count(),
            "results": summary
                .invalid()
                .map(|report| json!({
                    "path": report.path,
                    "valid": false,
                    "issues": issues_json(report),
                }))
                .collect::<Vec<_>>(),
        }))?
    } else if summary.is_valid() {
        format!("ok: {} file(s) in {}", summary.files, resolved.display())
    } else {
        let mut text = format!(
            "invalid: {invalid} of {} file(s) in {}\n",
            summary.files,
            resolved.display()
        );
        for report in summary.invalid() {
            text.push_str(&format!("\n{}\n", report.path));
            for issue in &report.issues {
                text.push_str(&format!("- {}\n", issue.message));
            }
        }
        text.trim_end().to_string()
    };
    if summary.is_valid() {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::invalid(output))
    }
}

fn issues_json(report: &FileReport) -> Vec<serde_json::Value> {
    report
        .issues
        .iter()
        .map(|issue| {
            json!({
                "line": issue.line,
                "kind": issue.kind.as_str(),
                "message": issue.message,
            })
        })
        .collect()
}

fn parse_max_line(value: &str) -> Result<usize, String> {
    let max_line: usize = value
        .parse()
        .map_err(|_| format!("invalid --max-line '{value}'\n\n{}", help()))?;
    if max_line == 0 {
        return Err(format!(
            "invalid --max-line '0' (must be positive)\n\n{}",
            help()
        ));
    }
    Ok(max_line)
}

#[cfg(test)]
mod tests;
