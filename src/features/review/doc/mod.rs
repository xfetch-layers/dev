mod all_dir;
mod all_output;
mod args;
mod diagnostic;
mod files;
mod format_dir;
mod help;
mod multi;
mod output;
mod report;
mod run;
mod validate;

pub(super) use run::run;

#[cfg(test)]
use diagnostic::Diagnostic;
#[cfg(test)]
use files::collect_files;
#[cfg(test)]
use validate::validate_file;

#[cfg(test)]
mod tests;
