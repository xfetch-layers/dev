mod features;

use std::io::Read;

use features::FeatureResult;
use xfetch_layer_api::{
    LayerCommand, LayerDescription, LayerOperation, LayerRequest, LayerResponse,
    parse_layer_request, write_layer_description, write_layer_response,
};

const USAGE: &str = "xfetch dev <git|project|tools|review> [options]";

fn main() {
    if let Err(err) = run() {
        let response = LayerResponse {
            exit_code: 2,
            stderr: err,
            ..LayerResponse::default()
        };
        let _ = write_layer_response(&response);
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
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
    let Some(feature) = request.argv.first().map(String::as_str) else {
        return write_layer_response(&LayerResponse::text(help()));
    };
    let result = match feature {
        "-h" | "--help" | "help" => FeatureResult::ok(help()),
        "git" => features::git::run(&request.argv[1..], request.cwd.as_deref())?,
        "project" => features::project::run(&request.argv[1..], request.cwd.as_deref())?,
        "tools" => features::tools::run(&request.argv[1..])?,
        "review" => features::review::run(&request.argv[1..], request.cwd.as_deref())?,
        other => {
            return Err(format!("unknown feature '{other}'\n\n{}", help()));
        }
    };
    write_layer_response(&LayerResponse {
        stdout: result.stdout,
        exit_code: result.exit_code,
        ..LayerResponse::default()
    })
}

fn describe() -> Result<(), String> {
    let mut description = LayerDescription::new(
        "dev",
        env!("CARGO_PKG_VERSION"),
        "Developer workflow toolkit for xfetch",
    );
    description.usage = USAGE.to_string();
    description.commands = vec![
        LayerCommand {
            name: "dev git".to_string(),
            description: "Show repository context".to_string(),
            usage: "xfetch dev git [--json|--short]".to_string(),
        },
        LayerCommand {
            name: "dev project".to_string(),
            description: "Show project markers, languages and package managers".to_string(),
            usage: "xfetch dev project [--json]".to_string(),
        },
        LayerCommand {
            name: "dev tools".to_string(),
            description: "Show installed tool versions".to_string(),
            usage: "xfetch dev tools [--json]".to_string(),
        },
        LayerCommand {
            name: "dev review doc".to_string(),
            description: "Validate that a document is well formed".to_string(),
            usage: "xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]"
                .to_string(),
        },
    ];
    write_layer_description(&description)
}

fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nDeveloper workflow toolkit for xfetch.\n\nFeatures:\n  git       Repository branch, commit, status and upstream\n  project   Project markers, languages and package managers\n  tools     Installed tool versions\n  review    Review a document (review doc <path> [--format ...])\n\nRun 'xfetch dev <feature> --help' for feature options.\n"
    )
}
