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
├── .github/workflows/
│   ├── ci.yml
│   └── security.yml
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
│   │   │   ├── check.md
│   │   │   └── tree.md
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
│       │   ├── check.md
│       │   └── tree.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
└── src/
    ├── features/
    │   ├── check/
    │   │   ├── detect.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   └── render.rs
    │   ├── feature.rs
    │   ├── help.rs
    │   ├── layer/
    │   │   └── tests.rs
    │   ├── layer.rs
    │   ├── mod.rs
    │   ├── project/
    │   │   ├── detect/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── ecosystem/
    │   │   │   ├── ci/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── container/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── deps/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── paths.rs
    │   │   │   └── workspace/
    │   │   │       ├── help.rs
    │   │   │       └── mod.rs
    │   │   ├── format/
    │   │   │   └── tests.rs
    │   │   ├── format.rs
    │   │   ├── frameworks/
    │   │   │   ├── catalog/
    │   │   │   │   ├── backend/
    │   │   │   │   │   ├── go.rs
    │   │   │   │   │   ├── jvm.rs
    │   │   │   │   │   ├── mod.rs
    │   │   │   │   │   ├── node.rs
    │   │   │   │   │   ├── other.rs
    │   │   │   │   │   ├── python.rs
    │   │   │   │   │   └── rust.rs
    │   │   │   │   ├── build.rs
    │   │   │   │   ├── desktop.rs
    │   │   │   │   ├── frontend.rs
    │   │   │   │   ├── ml.rs
    │   │   │   │   ├── mobile.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   ├── testing.rs
    │   │   │   │   ├── tests.rs
    │   │   │   │   └── ui.rs
    │   │   │   ├── help.rs
    │   │   │   ├── manifests/
    │   │   │   │   ├── cargo/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── cargo.rs
    │   │   │   │   ├── go/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── go.rs
    │   │   │   │   ├── json/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── json.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   ├── python/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── python.rs
    │   │   │   │   ├── ruby/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   └── ruby.rs
    │   │   │   ├── matchers/
    │   │   │   │   └── tests.rs
    │   │   │   ├── matchers.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── options/
    │   │   │   │   └── tests.rs
    │   │   │   ├── options.rs
    │   │   │   ├── render.rs
    │   │   │   ├── scan.rs
    │   │   │   └── tests.rs
    │   │   ├── health/
    │   │   │   ├── doctor/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── editorconfig/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── files.rs
    │   │   │   ├── license/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── readme/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   └── structure/
    │   │   │       ├── help.rs
    │   │   │       └── mod.rs
    │   │   ├── help.rs
    │   │   ├── hygiene/
    │   │   │   ├── env/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── gitignore/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── size/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   └── todo/
    │   │   │       ├── help.rs
    │   │   │       ├── mod.rs
    │   │   │       └── tests.rs
    │   │   ├── languages/
    │   │   │   ├── classify/
    │   │   │   │   └── tests.rs
    │   │   │   ├── classify.rs
    │   │   │   ├── help.rs
    │   │   │   ├── language.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render/
    │   │   │   │   └── tests.rs
    │   │   │   ├── render.rs
    │   │   │   ├── stats/
    │   │   │   │   └── tests.rs
    │   │   │   ├── stats.rs
    │   │   │   └── tests.rs
    │   │   ├── mod.rs
    │   │   ├── scripts/
    │   │   │   ├── detect/
    │   │   │   │   └── tests.rs
    │   │   │   ├── detect.rs
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render.rs
    │   │   │   ├── tests.rs
    │   │   │   ├── types/
    │   │   │   │   └── tests.rs
    │   │   │   └── types.rs
    │   │   └── walk.rs
    │   ├── registry.rs
    │   ├── release/
    │   │   ├── check/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── notes/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── semver/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   └── versions.rs
    │   ├── review/
    │   │   ├── changelog/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── doc/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── files.rs
    │   │   ├── help.rs
    │   │   ├── hygiene/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── imports/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── links/
    │   │   │   ├── files.rs
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── lines/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render.rs
    │   │   │   ├── syntax.rs
    │   │   │   └── tests.rs
    │   │   ├── manifest/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── mod.rs
    │   │   ├── schema/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── shell/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   └── toc/
    │   │       ├── help.rs
    │   │       ├── mod.rs
    │   │       └── tests.rs
    │   ├── summary/
    │   │   ├── help.rs
    │   │   └── mod.rs
    │   ├── tools/
    │   │   ├── env/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── paths/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── toolchain/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   └── versions/
    │   │       ├── help.rs
    │   │       └── mod.rs
    │   ├── tree/
    │   │   ├── json/
    │   │   │   ├── jsonl.rs
    │   │   │   ├── jsonl_entries.rs
    │   │   │   ├── mod.rs
    │   │   │   └── shared.rs
    │   │   ├── options/
    │   │   │   ├── display_options.rs
    │   │   │   ├── filters.rs
    │   │   │   ├── flags.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── parse.rs
    │   │   │   ├── traversal.rs
    │   │   │   └── values.rs
    │   │   ├── tests/
    │   │   │   ├── all.rs
    │   │   │   ├── details.rs
    │   │   │   ├── filters.rs
    │   │   │   ├── fixtures.rs
    │   │   │   ├── jsonl.rs
    │   │   │   ├── limits.rs
    │   │   │   ├── metadata.rs
    │   │   │   ├── streaming.rs
    │   │   │   ├── symlinks.rs
    │   │   │   └── text.rs
    │   │   ├── text/
    │   │   │   ├── custom.rs
    │   │   │   ├── mod.rs
    │   │   │   └── stream.rs
    │   │   ├── display.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── scan.rs
    │   │   ├── summary.rs
    │   │   ├── tests.rs
    │   │   └── time.rs
    │   └── util/
    │       ├── args.rs
    │       ├── fs.rs
    │       ├── mod.rs
    │       ├── process.rs
    │       ├── semver/
    │       │   └── tests.rs
    │       ├── semver.rs
    │       └── toolchain.rs
    └── main.rs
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
  y `post_render` (que agrega el resumen de `review lines`), despacha las
  features, es dueño del help superior y escribe un `LayerResponse`.
- `registry.rs` resuelve una feature por nombre.

Cada feature es una carpeta con su árbol de módulos y `help.rs`; cuando un
módulo tiene tests, viven en un `tests.rs` hermano, y las suites grandes
dividen los casos bajo un directorio `tests/` hermano (por ejemplo
`tree/tests/`, `review/doc/tests/`, `review/lines/tests/`,
`review/links/tests/` y `layer/tests/`). El `mod.rs` de la feature posee la
implementación de `Feature`, el dispatch de comandos y la ayuda del
nivel feature; cada módulo de comando mantiene su propio parseo de argumentos,
salida de texto, `help.rs` del comando y `tests.rs` hermano opcional; los
helpers compartidos siguen la convención de una responsabilidad por módulo
descrita en [Arquitectura](01-architecture.md). La
documentación de features no se guarda bajo `src/`; vive en
`docs/en/features/<feature>.md` y `docs/es/features/<feature>.md` con la
morfología completa de cada comando.

La ayuda es gradual: `features/help.rs` renderiza la lista de features de nivel
superior, `<feature>/help.rs` renderiza los comandos de la feature y
`<command>/help.rs` renderiza solo la sinopsis y opciones de ese comando.
`layer.rs` y los `mod.rs` de feature despachan al módulo de ayuda
correspondiente.

Ejemplos de la división:

- `project/health/`, `project/hygiene/` y `project/ecosystem/` agrupan comandos
  por concern; cada comando tiene su carpeta (`doctor/`, `size/`, `workspace/`,
  ...) y los helpers del grupo (`files`, `paths`) quedan en la raíz del grupo;
  el parseo compartido de `--json`/ayuda viene de `util::parse_json_args` y
  `util::is_help`.
  `walk.rs` y `format.rs` viven en `project/` porque los comparten varias
  subfeatures.
- `project/scripts/`, `project/languages/` y `project/frameworks/` viven
  directamente bajo `project/` porque son inventarios del proyecto, y dan a cada
  subfeature una carpeta con el nombre de su comando y módulos de apoyo adentro
  (`types`, `classify`, `detect`, `render`, `options`, `catalog`, `manifests`,
  `scan`, ...).
- `release/` separa el shell de la feature, `check/`, `semver/`, `notes/` y los
  helpers lectores de versión (`versions`).
- `review/` da a cada subcomando su carpeta (`doc/`, `links/`, `hygiene/`,
  `imports/`, `lines/`, `manifest/`, `shell/`, `changelog/`, `toc/`,
  `schema/`, `all/`) con parseo de argumentos, lecturas de archivo con topes
  documentados por archivo, resolución de rutas y renderizado; `files.rs` es el
  colector de archivos de texto de la feature (tope de 4 MiB por archivo;
  recorrido de directorio sin tope). `imports/` comprueba imports relativos de
  JavaScript/TypeScript; `lines/` acepta un archivo, un directorio o `--all`,
  filtra por `--language`, agrega por directorio (`--by-dir`), emite totales
  resumidos (`--summary`) y elige la métrica de texto (`--metric`). `manifest/`
  valida `Cargo.toml` / `package.json`; `shell/` soporta `--shellcheck`. Los
  chequeos puros de texto vienen del crate externo `reviewers`: validadores de
  formato, conteo genérico de líneas de código/comentario y presets de sintaxis,
  extracción de enlaces y anclas, extracción/resolución de imports, renderizado
  de TOC Markdown, validación de instancias JSON Schema, validación y notas de
  changelog, globs de EditorConfig, semver, higiene de archivos y claves dotenv.
- `tools/` da carpetas propias a `versions`, `env`, `paths` y `toolchain` y
  comparte el parseo de flags mediante `util::parse_json_args`; `paths/` resuelve
  ejecutables en PATH y marca duplicados. `check/` separa detección
  (`detect.rs`) de render (`render.rs`); `summary/` incluye opcionalmente totales
  de líneas con `--lines`.
- `tree/` posee el parseo CLI (`options/`), la ayuda, el mapeo de opciones de
  filtro/orden (`scan.rs`), la presentación de texto (`text/` para base, custom y
  streaming), el renderizado JSON y JSONL (`json/`), los detalles/iconos en línea
  (`display.rs`, `time.rs`) y los bloques de resumen/metadatos/errores
  (`summary.rs`) para `xfetch dev tree`; el escaneo de directorios, las visitas en
  streaming, los metadatos, las estadísticas, el modelo del árbol y el
  renderizado de texto base se delegan al crate externo `dirrs` (`scan`,
  `visit`, `render_text_with`, `format_size`). Los tests viven bajo `tests/`
  divididos por responsabilidad y declarados desde el `tests.rs` hermano.
  `reviewers` sigue siendo una librería pura en memoria sin acceso al sistema de
  archivos y no cambia; los metadatos del sistema de archivos y el escaneo quedan
  en `dirrs`.

Features actuales:

| Módulo | Comando | Propósito | Referencia |
| --- | --- | --- | --- |
| `project/` | `xfetch dev project` | Detección, salud, higiene y ecosistema | [project](../features/project.md) |
| `tools/` | `xfetch dev tools` | Versiones, rutas en PATH, entorno y pins de toolchain | [tools](../features/tools.md) |
| `review/` | `xfetch dev review` | Documentos, enlaces, higiene, imports, líneas de código, manifests, shell, changelogs, TOC y schemas | [review](../features/review.md) |
| `release/` | `xfetch dev release` | Preflight de release, checks de versión y notas de changelog | [release](../features/release.md) |
| `summary/` | `xfetch dev summary` | Resumen de proyecto, herramientas y líneas opcionales | [summary](../features/summary.md) |
| `check/` | `xfetch dev check` | Detectar y ejecutar formatters, linters y tests | [check](../features/check.md) |
| `tree/` | `xfetch dev tree` | Árbol de directorios con conectores Unicode/ASCII, filtros, tamaños, detalles, iconos y JSON/JSONL | [tree](../features/tree.md) |

## La feature `review`

La feature review agrupa las comprobaciones de documentos:

```text
xfetch dev review doc <path> [--all] [--format auto|<format>] [--limit N] [--line]
xfetch dev review links <path> [--all] [--limit N]
xfetch dev review hygiene <path> [--max-line N] [--limit N]
xfetch dev review imports <path> [--all] [--limit N]
xfetch dev review lines <path> [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--limit N]
xfetch dev review manifest [path]
xfetch dev review all <path> [--line]
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--limit N]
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
