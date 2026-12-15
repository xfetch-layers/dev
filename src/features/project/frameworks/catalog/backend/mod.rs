use super::Definition;

mod go;
mod jvm;
mod node;
mod other;
mod python;
mod rust;

pub(super) fn entries() -> impl Iterator<Item = &'static Definition> {
    node::ENTRIES
        .iter()
        .chain(rust::ENTRIES.iter())
        .chain(python::ENTRIES.iter())
        .chain(jvm::ENTRIES.iter())
        .chain(other::ENTRIES.iter())
        .chain(go::ENTRIES.iter())
}
