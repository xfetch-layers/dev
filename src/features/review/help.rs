pub(super) const USAGE: &str = "xfetch dev review <doc|links|imports|lines|manifest|all|shell|changelog|toc|schema> ...";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nReview documents, links, imports, code lines, scripts and changelogs.\n\nCommands:\n  doc <path>            Validate a file or a directory of document formats\n  links <path>          Check relative file links and anchors\n  imports <path>        Check relative imports in JS/TS files\n  lines <path>          Count code and comment lines per file (--all for cwd)\n  all <path>            Validate all documents and check their links (--all is an alias)\n  shell <path>...       Syntax-check shell scripts with -n\n  changelog [path]      Validate a Keep a Changelog file\n  toc <path>            Print or check a Markdown table of contents\n  schema check <doc>    Validate JSON against a JSON Schema subset\n\nRun 'xfetch dev review <command> --help' for command options.\n"
    )
}
