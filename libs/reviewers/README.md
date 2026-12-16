# reviewers

Document health checks specialized in detecting internal flaws in documents
and doc formats. It is used by the [`dev`](https://github.com/xfetch-layers/dev)
layer of xfetch and designed to be reusable on its own.

The crate is pure `std` with no external dependencies, no IO and no network
access: it inspects document text and returns a list of human-readable errors.

## Supported formats

One module and folder per format under `src/formats/`:

| Group | Formats |
| --- | --- |
| API and schema contracts | `openapi`, `asyncapi`, `jsonschema` |
| JSON family | `json`, `jsonc`, `json5`, `jsonl` (`.jsonl`, `.ndjson`) |
| Config and data | `toml`, `yaml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `ron` |
| Markup and web | `xml` (plist, project files, ...), `svg`, `html`, `css` |
| Documents | `md` (Markdown health checks), `rst`, `adoc`, `org`, `tex`, `typ`, `text` |
| Build, media and localization | `po`, `bib`, `dockerfile`, `diff`, `srt`, `vtt`, `ics` |
| Query and schema languages | `graphql`, `sql`, `proto` |

`DocFormat::ALL` lists every format, `DocFormat::extensions()` returns the
matched extensions and `detect_format(path)` infers the format from the path
including special filenames such as `.env`, `.editorconfig`, `Cargo.lock`,
`Dockerfile`, `openapi.yaml`, `asyncapi.yaml` and `*.schema.json`. Call
`validate(format, text)` to get a list of human-readable errors.

## Usage

```rust
use reviewers::{DocFormat, parse_format, validate};

let format = parse_format("md").unwrap();
let errors = validate(format, "# Title\n\nSome **bold** text.\n");
assert!(errors.is_empty());
assert_eq!(DocFormat::Markdown.as_str(), "md");
```

Markdown helpers are also exported from `reviewers::formats::md`:

```rust
use reviewers::formats::md::{heading_slugs, slugify};

assert_eq!(slugify("Hello, World!"), "hello-world");
assert!(heading_slugs("# Hello\n").contains("hello"));
```

## License

GPL-3.0-only. Copyright (C) 2026 x@xscriptor.com. See [LICENSE](LICENSE).
