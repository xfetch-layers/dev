mod core;
mod extra;

pub(super) fn entries() -> impl Iterator<Item = &'static super::Definition> {
    core::ENTRIES.iter().chain(extra::ENTRIES.iter())
}
