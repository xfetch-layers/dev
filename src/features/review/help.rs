pub(super) const USAGE: &str = "xfetch dev review <doc|links|shell|changelog|toc|schema> ...";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nReview documents, links, scripts and changelogs.\n\nCommands:\n  doc <path>            Validate a file or a directory of document formats\n  links <path>          Check relative Markdown links and anchors\n  shell <path>...       Syntax-check shell scripts with -n\n  changelog [path]      Validate a Keep a Changelog file\n  toc <path>            Print or check a Markdown table of contents\n  schema check <doc>    Validate JSON against a JSON Schema subset\n\nRun 'xfetch dev review <command> --help' for command options.\n"
    )
}
