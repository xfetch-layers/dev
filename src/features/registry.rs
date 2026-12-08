use super::FEATURES;
use super::feature::Feature;

pub(crate) fn features() -> &'static [&'static dyn Feature] {
    FEATURES
}

pub(crate) fn find(name: &str) -> Option<&'static dyn Feature> {
    FEATURES
        .iter()
        .copied()
        .find(|feature| feature.name() == name)
}
