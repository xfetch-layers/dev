use std::io::Read;

use xfetch_layer_api::{
    LayerOperation, LayerRequest, LayerResponse, parse_layer_request, write_layer_response,
};

use super::help::help;
use super::registry;
use super::util::is_help;

mod describe;
mod post_render;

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
        LayerOperation::Describe => describe::describe(),
        LayerOperation::PreFetch => write_layer_response(&LayerResponse::default()),
        LayerOperation::PostRender => post_render::post_render(&request),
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

#[cfg(test)]
mod tests;
