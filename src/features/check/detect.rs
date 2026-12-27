use std::path::Path;

#[cfg(test)]
mod tests;

mod build;
mod go;
mod make;
mod node;
mod python;
mod rust;
mod scripts;

#[derive(Debug, Clone)]
pub(super) struct Detected {
    pub(super) label: String,
    pub(super) program: String,
    pub(super) args: Vec<String>,
}

pub(super) fn detect(root: &Path) -> Vec<Detected> {
    let mut commands = Vec::new();
    rust::detect(root, &mut commands);
    node::detect(root, &mut commands);
    python::detect(root, &mut commands);
    make::detect(root, &mut commands);
    go::detect(root, &mut commands);
    scripts::detect(root, &mut commands);
    build::detect(root, &mut commands);
    commands
}
