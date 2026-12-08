use xfetch_layer_api::LayerCommand;

use super::FeatureResult;

pub(crate) trait Feature: Sync {
    fn name(&self) -> &'static str;
    fn summary(&self) -> &'static str;
    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String>;
    fn describe(&self) -> LayerCommand;
}
