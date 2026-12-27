pub(super) const USAGE: &str = "xfetch dev review <doc|links|imports|lines|manifest|all|shell|changelog|toc|schema|hygiene> ...";

pub(super) fn help() -> String {
    format!(
        "Usage: {USAGE}\n\nReview documents, links, imports, code lines, manifests, schemas, scripts, changelogs and file health.\n\nCommands:\n  doc <path>            Validate a file or a directory of document formats\n  links <path>          Check relative file links and anchors\n  imports <path>        Check relative imports in JS/TS files\n  lines <path>          Count code, comment and blank lines per file or directory (--all for cwd)\n  manifest [path]       Validate Cargo.toml and package.json manifests\n  all <path>            Validate all documents and check their links (--all is an alias)\n  shell <path>...       Syntax-check shell scripts with -n\n  changelog [path]      Validate a Keep a Changelog file\n  toc <path>            Print or check a Markdown table of contents\n  schema check <doc>    Validate JSON against a JSON Schema subset\n  hygiene <path>        Check trailing whitespace, CRLF, BOM, newline and line length (alias: file-hygiene)\n\nRun 'xfetch dev review <command> --help' for command options.\n"
    )
}
