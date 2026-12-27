mod args;
mod check;
mod files;
mod help;
mod output;
mod run;

pub(crate) use run::run;

#[cfg(test)]
mod tests;
