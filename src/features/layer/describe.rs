use xfetch_layer_api::{LayerDescription, write_layer_description};

use crate::features::help::DESCRIPTION;
use crate::features::registry;

pub(super) fn describe() -> Result<(), String> {
    write_layer_description(&build_description())
}

pub(super) fn build_description() -> LayerDescription {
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
