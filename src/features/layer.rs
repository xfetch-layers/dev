use std::io::Read;

use xfetch_layer_api::{
    LayerDescription, LayerOperation, LayerRequest, LayerResponse, parse_layer_request,
    write_layer_description, write_layer_response,
};

use super::help::{DESCRIPTION, help};
use super::registry;
use super::util::is_help;

pub(crate) fn run() {
    if let Err(err) = run_layer() {
        let response = LayerResponse {
            exit_code: 2,
            stderr: err,
            ..LayerResponse::default()
        };
        let _ = write_layer_response(&response);
        std::process::exit(2);
    }
}

fn run_layer() -> Result<(), String> {
    let request = read_request()?;
    match request.operation {
        LayerOperation::Command => command(&request),
        LayerOperation::Describe => describe(),
        LayerOperation::PreFetch => write_layer_response(&LayerResponse::default()),
        LayerOperation::PostRender => post_render(&request),
    }
}

fn read_request() -> Result<LayerRequest, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("cannot read request: {err}"))?;
    parse_layer_request(&input)
}

fn resolve_command(
    argv: &[String],
) -> Result<Option<&'static dyn super::feature::Feature>, String> {
    let Some(name) = argv.first().map(String::as_str) else {
        return Ok(None);
    };
    if is_help(name) {
        return Ok(None);
    }
    if name.starts_with('-') && argv.iter().any(|arg| is_help(arg)) {
        return Ok(None);
    }
    match registry::find(name) {
        Some(feature) => Ok(Some(feature)),
        None if argv.iter().any(|arg| is_help(arg)) => Ok(None),
        None => Err(format!("unknown feature '{name}'\n\n{}", help())),
    }
}

fn command(request: &LayerRequest) -> Result<(), String> {
    let Some(feature) = resolve_command(&request.argv)? else {
        return write_layer_response(&LayerResponse::text(help()));
    };
    let result = feature.run(&request.argv[1..], request.cwd.as_deref())?;
    write_layer_response(&LayerResponse {
        stdout: result.stdout,
        exit_code: result.exit_code,
        ..LayerResponse::default()
    })
}

fn describe() -> Result<(), String> {
    write_layer_description(&build_description())
}

fn build_description() -> LayerDescription {
    let features = registry::features();
    let names = features
        .iter()
        .map(|feature| feature.name())
        .collect::<Vec<_>>()
        .join("|");
    let mut description = LayerDescription::new("dev", env!("CARGO_PKG_VERSION"), DESCRIPTION);
    description.usage = format!("xfetch dev <{names}>");
    description.commands = features.iter().map(|feature| feature.describe()).collect();
    description.hooks = vec!["post_render".to_string()];
    description
}

fn post_render(request: &LayerRequest) -> Result<(), String> {
    write_layer_response(&apply_post_render(request))
}

fn apply_post_render(request: &LayerRequest) -> LayerResponse {
    let Some(mut lines) = request.lines.clone() else {
        return LayerResponse::default();
    };
    let counts = super::review::lines::summary(request.cwd.as_deref());
    lines.push(format!("code: {}", counts.code));
    lines.push(format!("comments: {}", counts.comments));
    LayerResponse::lines(lines)
}

#[cfg(test)]
mod tests;
