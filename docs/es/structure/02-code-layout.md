# Layout del código

[Índice de estructura](../estructura.md) · [English version](../../en/structure/02-code-layout.md)

## Layout del repositorio

```text
dev/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── .gitignore
├── .github/workflows/ci.yml
├── scripts/
│   ├── generate_catalog.py
│   └── ci.sh
├── docs/
│   ├── README.md
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-feature-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   ├── project.md
│   │   │   ├── tools.md
│   │   │   ├── review.md
│   │   │   ├── release.md
│   │   │   ├── summary.md
│   │   │   └── check.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-features.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   ├── project.md
│       │   ├── tools.md
│       │   ├── review.md
│       │   ├── release.md
│       │   ├── summary.md
│       │   └── check.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
├── libs/
│   └── reviewers/
│       ├── Cargo.toml
│       ├── README.md
│       └── src/
│           ├── lib.rs
│           └── formats/
│               ├── mod.rs               -> enum de formatos, detección y dispatch
│               ├── util.rs              -> helpers compartidos de parseo/referencias
│               ├── md/{mod.rs,slug.rs}  -> una carpeta por formato:
│               │                           openapi, asyncapi, jsonschema, json,
│               │                           jsonc, json5, jsonl, toml, yaml, md,
│               │                           svg, xml, ini, properties, env, csv,
│               │                           tsv, hcl, kdl, graphql, sql, proto,
│               │                           html, rst, adoc, org, tex, typ, text,
│               │                           po, bib, diff, srt, vtt, ics, css,
│               │                           dockerfile, ron
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── registry.rs
        ├── util/
        │   ├── mod.rs
        │   ├── process.rs
        │   ├── fs.rs
        │   ├── toolchain.rs
        │   └── semver.rs
        ├── project/
        │   ├── mod.rs
        │   ├── walk.rs
        │   ├── format.rs
        │   ├── detect/
        │   │   └── mod.rs
        │   ├── scripts/
        │   │   ├── mod.rs
        │   │   ├── types.rs
        │   │   ├── detect.rs
        │   │   └── render.rs
        │   ├── languages/
        │   │   ├── mod.rs
        │   │   ├── language.rs
        │   │   ├── classify.rs
        │   │   ├── stats.rs
        │   │   └── render.rs
        │   ├── frameworks/
        │   │   ├── mod.rs
        │   │   ├── options.rs
        │   │   ├── scan.rs
        │   │   ├── matchers.rs
        │   │   ├── render.rs
        │   │   ├── catalog/
        │   │   │   ├── mod.rs
        │   │   │   ├── frontend.rs
        │   │   │   ├── backend/
        │   │   │   │   ├── mod.rs
        │   │   │   │   ├── node.rs
        │   │   │   │   ├── rust.rs
        │   │   │   │   ├── python.rs
        │   │   │   │   ├── jvm.rs
        │   │   │   │   ├── other.rs
        │   │   │   │   └── go.rs
        │   │   │   ├── mobile.rs
        │   │   │   ├── desktop.rs
        │   │   │   ├── ml.rs
        │   │   │   ├── ui.rs
        │   │   │   ├── build.rs
        │   │   │   └── testing.rs
        │   │   └── manifests/
        │   │       ├── mod.rs
        │   │       ├── json.rs
        │   │       ├── cargo.rs
        │   │       ├── python.rs
        │   │       ├── go.rs
        │   │       └── ruby.rs
        │   ├── health/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── files.rs
        │   │   ├── doctor/mod.rs
        │   │   ├── readme/mod.rs
        │   │   ├── license/mod.rs
        │   │   ├── editorconfig/mod.rs
        │   │   └── structure/mod.rs
        │   ├── hygiene/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── gitignore/mod.rs
        │   │   ├── todo/mod.rs
        │   │   └── size/mod.rs
        │   └── ecosystem/
        │       ├── mod.rs
        │       ├── args.rs
        │       ├── paths.rs
        │       ├── container/mod.rs
        │       ├── workspace/mod.rs
        │       ├── deps/mod.rs
        │       └── ci/mod.rs
        ├── tools/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── versions/mod.rs
        │   ├── env/mod.rs
        │   └── toolchain/mod.rs
        ├── review/
        │   ├── mod.rs
        │   ├── doc/mod.rs
        │   ├── links/
        │   │   ├── mod.rs
        │   │   ├── files.rs
        │   │   └── targets.rs
        │   ├── shell/mod.rs
        │   ├── changelog/
        │   │   ├── mod.rs
        │   │   └── validate.rs
        │   ├── toc/mod.rs
        │   └── schema/
        │       ├── mod.rs
        │       └── validate.rs
        ├── release/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── check/mod.rs
        │   ├── semver/mod.rs
        │   └── versions.rs
        ├── summary/
        │   └── mod.rs
        └── check/
            ├── mod.rs
            ├── detect.rs
            └── render.rs
```

### `src/main.rs`

El punto de entrada solo llama a `features::run()`. No contiene protocolo,
parseo de argumentos ni lógica de features.

### `src/features/`

`src/features/mod.rs` es la única exportación de la capa. El macro
`declare_features!` declara los módulos de features y construye el registro
desde una sola lista.

- `feature.rs` define el trait interno `Feature`: `name`, `summary`, `run` y
  `describe`.
- `layer.rs` lee `LayerRequest`, gestiona `command`, `describe`, `pre_fetch`
  y `post_render`, despacha las features, es dueño del help superior y escribe
  un `LayerResponse`.
- `registry.rs` resuelve una feature por nombre.

Cada feature es una carpeta con su árbol de módulos y sus tests. Los módulos de
comando mantienen juntos el parseo de argumentos, la salida de texto, la salida
JSON opcional y la ayuda de la feature; los helpers compartidos siguen la
convención de una responsabilidad por módulo descrita en
[Arquitectura](01-architecture.md). La documentación de features no se guarda
bajo `src/`; vive en `docs/en/features/<feature>.md` y
`docs/es/features/<feature>.md` con la morfología completa de cada comando.

Ejemplos de la división:

- `project/health/`, `project/hygiene/` y `project/ecosystem/` agrupan comandos
  por concern; cada comando tiene su carpeta (`doctor/`, `size/`, `workspace/`,
  ...) y los helpers del grupo (`args`, `files`, `paths`) quedan en la raíz del
  grupo. `walk.rs` y `format.rs` viven en `project/` porque los comparten
  varias subfeatures.
- `project/scripts/`, `project/languages/` y `project/frameworks/` viven
  directamente bajo `project/` porque son inventarios del proyecto, y dan a
  cada subfeature una carpeta con el nombre de su comando y módulos de apoyo
  dentro (`types`, `classify`, `detect`, `render`, `options`, `catalog`,
  `manifests`, `scan`, ...).
- `release/` separa el shell de la feature, `check/`, `semver/` y los helpers
  lectores de versión (`args`, `versions`).
- `review/` da a cada subcomando su carpeta (`doc/`, `links/`, `shell/`,
  `changelog/`, `toc/`, `schema/`); los validadores viven en `validate.rs`,
  mientras `formats/` guarda una carpeta por formato de documento y sus helpers compartidos.
- `tools/` da carpetas propias a `versions`, `env` y `toolchain` más un
  `args.rs` compartido; `check/` separa detección (`detect.rs`) de render
  (`render.rs`).

Features actuales:

| Módulo | Comando | Propósito |
| --- | --- | --- |
| `project/` | `xfetch dev project` | Detección, salud, higiene y ecosistema |
| `tools/` | `xfetch dev tools` | Versiones, entorno y pins de toolchain |
| `review/` | `xfetch dev review` | Documentos, enlaces, shell, changelogs, TOC y schemas |
| `release/` | `xfetch dev release` | Preflight de release y consistencia de versiones |
| `summary/` | `xfetch dev summary` | Resumen de proyecto y herramientas |
| `check/` | `xfetch dev check` | Detectar y ejecutar formatters, linters y tests |

## La feature `review`

La feature review agrupa las comprobaciones de documentos:

```text
xfetch dev review doc <path> [--format auto|<format>]
xfetch dev review links <path>
xfetch dev review shell <path>... [--shell bash|sh|zsh]
xfetch dev review changelog [path]
xfetch dev review toc <path> [--check]
xfetch dev review schema check <doc> --schema <file>
```

Todos los comandos aceptan `--json` y salen con código `2` si hay errores de validación.

Formatos (`DocFormat::ALL` del crate `reviewers`):

- `auto`: infiere por el nombre o la extensión, incluidos archivos especiales
  como `Dockerfile`, `openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `.env`,
  `.editorconfig` y `Cargo.lock`;
- `openapi`, `asyncapi`, `jsonschema`: contratos de API y schema, con parseo
  JSON o YAML y resolución de punteros `$ref` internos;
- `json`, `jsonc`, `json5`, `jsonl`: familia JSON;
- `toml`, `yaml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `ron`:
  formatos de configuración y datos;
- `xml`, `svg`, `html`, `css`: formatos de marcado y web;
- `md`, `rst`, `adoc`, `org`, `tex`, `typ`, `text`: documentos y chequeos de
  salud Markdown (estructura de encabezados, tablas, referencias/footnotes,
  bloques de código, énfasis y caracteres de control);
- `graphql`, `sql`, `proto`: lenguajes de consulta y schema;
- `po`, `bib`, `diff`, `srt`, `vtt`, `ics`, `dockerfile`: localización, build,
  parches y formatos multimedia.

Un directorio con formato explícito valida todos los archivos que coincidan.
Ver [feature review](../features/review.md) para la matriz completa de chequeos.

Los documentos inválidos salen con código `2`. El informe JSON es:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

La comprobación de Markdown es un chequeo de salud estructural, no un lint completo de CommonMark.
