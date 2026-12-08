use std::io::Read;

use xfetch_layer_api::{
    LayerDescription, LayerOperation, LayerRequest, LayerResponse, parse_layer_request,
    write_layer_description, write_layer_response,
};

use super::registry;

const DESCRIPTION: &str = "Developer workflow toolkit for xfetch";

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
        LayerOperation::PreFetch | LayerOperation::PostRender => {
            write_layer_response(&LayerResponse::default())
        }
    }
}

fn read_request() -> Result<LayerRequest, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("cannot read request: {err}"))?;
    parse_layer_request(&input)
}

fn command(request: &LayerRequest) -> Result<(), String> {
    let Some(name) = request.argv.first().map(String::as_str) else {
        return write_layer_response(&LayerResponse::text(help()));
    };
    if matches!(name, "-h" | "--help" | "help") {
        return write_layer_response(&LayerResponse::text(help()));
    }
    let Some(feature) = registry::find(name) else {
        return Err(format!("unknown feature '{name}'\n\n{}", help()));
    };
    let result = feature.run(&request.argv[1..], request.cwd.as_deref())?;
    write_layer_response(&LayerResponse {
        stdout: result.stdout,
        exit_code: result.exit_code,
        ..LayerResponse::default()
    })
}

fn describe() -> Result<(), String> {
    let features = registry::features();
    let names = features
        .iter()
        .map(|feature| feature.name())
        .collect::<Vec<_>>()
        .join("|");
    let mut description = LayerDescription::new("dev", env!("CARGO_PKG_VERSION"), DESCRIPTION);
    description.usage = format!("xfetch dev <{names}> [options]");
    description.commands = features.iter().map(|feature| feature.describe()).collect();
    write_layer_description(&description)
}

fn help() -> String {
    let features = registry::features();
    let names = features
        .iter()
        .map(|feature| feature.name())
        .collect::<Vec<_>>()
        .join("|");
    let mut output =
        format!("Usage: xfetch dev <{names}> [options]\n\n{DESCRIPTION}.\n\nFeatures:\n");
    for feature in features {
        output.push_str(&format!("  {:<9} {}\n", feature.name(), feature.summary()));
    }
    output.push_str("\nRun 'xfetch dev <feature> --help' for feature options.\n");
    output
}
