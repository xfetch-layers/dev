mod args;
mod doctor;
mod editorconfig;
mod files;
mod license;
mod readme;
mod structure;

pub(crate) use doctor::doctor;
pub(crate) use editorconfig::editorconfig;
pub(crate) use files::ci_files;
pub(crate) use license::license;
pub(crate) use readme::readme;
pub(crate) use structure::structure;
