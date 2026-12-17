# Uso de la capa dev

Esta página lista todos los comandos, opciones y modos de salida que expone la
capa `dev`. La capa se invoca a través de xfetch:

```bash
xfetch dev <feature> [comando] [opciones]
```

Para la morfología completa de cada subcomando (argumentos, opciones, valores
por defecto, salida y contratos JSON), ver las referencias de features:
[project](features/project.md), [tools](features/tools.md),
[review](features/review.md), [release](features/release.md),
[summary](features/summary.md), [check](features/check.md).

## Convenciones

- `xfetch dev --help` muestra la lista de features; `xfetch dev <feature>
  --help` muestra la ayuda de esa feature; `xfetch dev <feature> <comando>
  --help` muestra la del comando.
- Todas las features aceptan `--json` cuando el resultado estructurado aporta
  valor.
- Las rutas se resuelven contra el directorio de trabajo del `LayerRequest` (el
  directorio donde se invocó xfetch).
- La salida legible va a stdout; los diagnósticos van a stderr.
- La capa es de solo lectura y offline. Nunca instala herramientas, escribe
  archivos ni lee secretos.
- El código de salida `0` significa éxito; `2` significa entrada inválida o
  fallo de validación. Un `xfetch dev check --run` fallido también sale con
  `2`.

## Índice de comandos

```text
xfetch dev project [detect] [--json]
xfetch dev project doctor [--json]
xfetch dev project readme [--json]
xfetch dev project license [--json]
xfetch dev project editorconfig [--json]
xfetch dev project structure [--json]
xfetch dev project gitignore [--json]
xfetch dev project todo [--json]
xfetch dev project scripts [path] [--json] [--type <list>] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project frameworks [path] [--primary] [--kind <list>] [--limit N] [--glyphs|--no-glyphs] [--json]
xfetch dev project size [--limit N] [--json]
xfetch dev project container [--json]
xfetch dev project workspace [--json]
xfetch dev project deps [--json]
xfetch dev project ci [--json]

xfetch dev tools [versions|list] [--json]
xfetch dev tools env [--json]
xfetch dev tools toolchain [--json]

xfetch dev review doc <ruta> [--all] [--format auto|<format>] [--json] [--line]
xfetch dev review links <ruta> [--all] [--json]
xfetch dev review all <ruta> [--json] [--line]
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--json]
xfetch dev review changelog [ruta] [--json]
xfetch dev review toc <ruta> [--check] [--json]
xfetch dev review schema check <doc> --schema <archivo> [--json]

xfetch dev release [check] [--json]
xfetch dev release semver [version] [--json]

xfetch dev summary [--json]

xfetch dev check [--list|--run] [--json]
```

## project

Detección, health checks e higiene del proyecto actual.

### `project` / `project detect`

```bash
xfetch dev project
xfetch dev project detect --json
```

Informa archivos marcadores, lenguajes detectados y gestores de paquetes.

### `project doctor`

```bash
xfetch dev project doctor
xfetch dev project doctor --json
```

Agrega las comprobaciones de salud en un único informe.

### `project readme`

Comprueba la estructura del README: título, instalación, uso, licencia,
contribución, tests e insignias.

```bash
xfetch dev project readme --json
```

### `project license`

Detecta el archivo de licencia y lo compara con los metadatos del manifiesto.

```bash
xfetch dev project license --json
```

### `project editorconfig`

Valida la estructura y los valores de `.editorconfig`.

```bash
xfetch dev project editorconfig --json
```

### `project structure`

Comprueba los archivos esperados para el tipo de proyecto detectado.

```bash
xfetch dev project structure --json
```

### `project gitignore`

Sugiere patrones de `.gitignore` para el tipo de proyecto detectado.

```bash
xfetch dev project gitignore --json
```

### `project todo`

Escanea marcadores TODO/FIXME/HACK/XXX.

```bash
xfetch dev project todo --json
```

### `project size`

Lista los archivos y directorios más grandes.

```bash
xfetch dev project size
xfetch dev project size --limit 30 --json
```

`--limit <N>` fija el número de entradas (por defecto: 15).

### `project container`

Detecta Dockerfile, Compose, configuración de devcontainer y `.dockerignore`.

```bash
xfetch dev project container --json
```

### `project workspace`

Lista los miembros del workspace Cargo y las versiones duplicadas de
dependencias.

```bash
xfetch dev project workspace --json
```

### `project deps`

Resume lockfiles.

```bash
xfetch dev project deps --json
```

### `project ci`

Detecta la configuración de CI y los triggers de los workflows de GitHub.

```bash
xfetch dev project ci --json
```

### `project scripts`

Lista archivos script detectados por extensión o shebang, mostrando el nombre y
la ruta debajo. Por defecto muestra un glifo Nerd Font por tipo; usá
`--no-glyphs` para ocultarlo. `--type` filtra por tipo (por ejemplo `sh,ps1`) y
`--limit` limita la cantidad de entradas. El `[path]` opcional elige la carpeta
a escanear; por defecto usa la raíz del proyecto (el directorio de trabajo
`LayerRequest`).

```bash
xfetch dev project scripts
xfetch dev project scripts site --type sh,ps1 --no-glyphs
xfetch dev project scripts --json
```

### `project languages`

Cuenta archivos, bytes y líneas por lenguaje (detectado por extensión o nombre
especial de archivo). Los lenguajes se ordenan por tamaño; por defecto muestra un
glifo Nerd Font por lenguaje, oculto con `--no-glyphs`. `--limit` limita la
lista, `--primary` muestra solo el lenguaje predominante y el `[path]` opcional
elige la carpeta a escanear (por defecto la raíz del proyecto).

```bash
xfetch dev project languages
xfetch dev project languages site --no-glyphs
xfetch dev project languages --primary
xfetch dev project languages --json
```

### `project frameworks`

Detecta frameworks y herramientas a partir de manifiestos (`package.json`,
`Cargo.toml`, `pyproject.toml`, `composer.json`, `requirements.txt`, `go.mod`,
`Gemfile`, `pom.xml`, `build.gradle`, `pubspec.yaml`, `mix.exs`, `*.csproj`,
`Package.swift`) y nombres de configuración (`vite.config.*`, `next.config.*`,
`manage.py`, `tauri.conf.json`, ...). Los frameworks se agrupan por tipo, con un
glifo Nerd Font por tipo por defecto, oculto con `--no-glyphs`. `--kind` filtra
por tipo (frontend, backend, mobile, desktop, ml, ui, build, testing),
`--primary` muestra solo el framework principal, `--limit` limita la lista,
`--json` imprime los datos y el `[path]` opcional elige la carpeta a escanear
(por defecto la raíz del proyecto).

```bash
xfetch dev project frameworks
xfetch dev project frameworks --kind backend,testing --no-glyphs
xfetch dev project frameworks --primary
xfetch dev project frameworks --json
```

## tools

Versiones de herramientas instaladas, datos del entorno y comprobación de pins.

### `tools` / `tools versions`

```bash
xfetch dev tools
xfetch dev tools versions --json
```

Informa Rust, Cargo, Git, Node.js, npm, pnpm, Yarn, Python, pip, Go, Java,
Docker, Make y CMake. Las herramientas ausentes se muestran como `null` en JSON.

`list` es un alias de `versions`.

### `tools env`

```bash
xfetch dev tools env
xfetch dev tools env --json
```

Informa OS, shell, terminal, CI, locale y PATH sin imprimir variables que
parezcan secretos.

### `tools toolchain`

```bash
xfetch dev tools toolchain
xfetch dev tools toolchain --json
```

Compara los pins de `rust-toolchain.toml`, `rust-toolchain`, `.nvmrc`,
`.python-version`, `go.mod` y archivos similares con las herramientas
instaladas.

## review

Valida documentos, enlaces, scripts shell, changelogs y schemas JSON.

### `review doc`

```bash
xfetch dev review doc README.md
xfetch dev review doc Cargo.toml --format toml
xfetch dev review doc config.jsonc --format jsonc
xfetch dev review doc package.json --json
xfetch dev review doc docs/ --format md
xfetch dev review doc docs/ --all
xfetch dev review doc config.yaml --format yaml
xfetch dev review doc README.md --line
```

`--format` acepta `auto` o cualquier formato soportado: `openapi`, `asyncapi`,
`jsonschema`, `json`, `jsonc`, `json5`, `jsonl`, `toml`, `yaml`, `md`, `svg`,
`xml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `graphql`, `sql`,
`proto`, `html`, `rst`, `adoc`, `org`, `tex`, `typ`, `text`, `po`, `bib`,
`diff`, `srt`, `vtt`, `ics`, `css`, `dockerfile` y `ron` (38 formatos);
`auto` infiere por el nombre o la extensión, incluidos `Dockerfile`,
`openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `.env`, `.editorconfig` y
`Cargo.lock`. Un directorio exige `--all` o un formato explícito; `--all`
infiere el formato de cada archivo y prefija cada resultado con la ruta del
documento. `--line` agrega la línea errónea con la anterior y la siguiente, o un
arreglo `diagnostics` con `--json`. El crate puro `reviewers` aporta todos los
validadores sin dependencias externas; ver [review](features/review.md) para la
matriz completa de chequeos.

### `review links`

```bash
xfetch dev review links README.md
xfetch dev review links docs/ --json
xfetch dev review links docs/ --all
```

Resuelve enlaces relativos y `#anchors` (del mismo archivo y de archivos
destino cuyo formato define anclas) en Markdown, HTML, CSS, SVG, XML,
reStructuredText, AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers,
documentos estructurados JSON/YAML e iCalendar. Las URLs externas se ignoran.
`--all` muestra todos los enlaces con su estado y prefija cada línea con la ruta
del documento.

### `review all`

```bash
xfetch dev review all docs/
xfetch dev review --all docs/ --json
```

Ejecuta la validación de documentos y la comprobación de enlaces sobre la misma
ruta, prefijando cada resultado de texto con la ruta del documento.

### `review shell`

```bash
xfetch dev review shell scripts/ci.sh
xfetch dev review shell scripts/*.sh --shell bash
xfetch dev review shell script.zsh --shell zsh --json
```

`--shell` acepta `bash` (por defecto), `sh` o `zsh`. El intérprete se ejecuta
con `-n`; no se ejecuta nada.

### `review changelog`

```bash
xfetch dev review changelog
xfetch dev review changelog CHANGELOG.md --json
```

Comprueba la forma de Keep a Changelog: título, secciones
`Unreleased`/versión, fechas y grupos de cambios reconocidos. La ruta por
defecto es `CHANGELOG.md`.

### `review toc`

```bash
xfetch dev review toc README.md
xfetch dev review toc README.md --check
xfetch dev review toc README.md --check --json
```

Imprime una tabla de contenidos o verifica con `--check` que los enlaces
`#anchor` resuelven a encabezados.

### `review schema check`

```bash
xfetch dev review schema check manifest.json --schema schema.json
xfetch dev review schema check manifest.json --schema schema.json --json
```

Valida JSON contra el subconjunto soportado de JSON Schema: `type`, `required`,
`properties`, `additionalProperties`, `items`, `enum`, `const`, `minLength`,
`maxLength`, `minimum`, `maximum` y esquemas booleanos. El archivo de schema
puede ser JSON o YAML; el documento debe ser JSON estricto.

## release

Preflight de release y consistencia de versiones.

### `release` / `release check`

```bash
xfetch dev release
xfetch dev release check --json
```

Compara versiones en `Cargo.toml`, `xfetch-layer.json`, `index.json` y
`CHANGELOG.md`. Los desajustes y manifiestos ausentes fallan; una entrada de
changelog ausente se informa como advertencia. Las comprobaciones de limpieza de
Git y del tag de release viven en la capa `git` (`xfetch git release <version>`).

### `release semver`

```bash
xfetch dev release semver
xfetch dev release semver 0.2.0
xfetch dev release semver v1.2.3-rc.1+build
xfetch dev release semver 0.2.0 --json
```

Sin argumento valida todas las versiones de los manifiestos. Las versiones
inválidas salen con código `2`.

## summary

```bash
xfetch dev summary
xfetch dev summary --json
```

Combina la detección del proyecto con las versiones de `rustc`, `cargo`, `node`,
`python3`, `go` y `docker` en un solo objeto. `--json` devuelve `project` y
`tools`.

El estado de Git no forma parte de este resumen. Usa la capa `git` separada:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
xfetch git --short
```

## check

```bash
xfetch dev check
xfetch dev check --list
xfetch dev check --json
xfetch dev check --run
```

Por defecto solo informa qué comandos se detectaron y si su programa está
instalado. `--run` ejecuta cada comando disponible y sale con `2` si alguno
falla. `--list` es el modo de solo informe por defecto.

Matriz de detección:

| Proyecto | Comandos |
| --- | --- |
| Rust (`Cargo.toml`) | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Node (`package.json`) | `lint`, `typecheck`, `test`, `build` según el gestor del lockfile |
| Python (`pyproject.toml`) | `ruff check`, `pytest` si están configurados |
| Make (`Makefile`) | `make check` si existe un target `check` |

Solo se ejecutan comandos detectados; no se instala nada. La salida está
acotada.

## Salida JSON

Los comandos estructurados imprimen un objeto JSON con claves estables y sin
progreso en stdout. Los diagnósticos van a stderr, así que la salida se puede
pipear directamente a `jq`. Ejemplo de informe de validación:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

La salida JSON de `tools` está indexada por nombre de herramienta; las ausentes
usan `null`. `summary` devuelve un objeto con `project` y `tools`.

## Documentos relacionados

- [Visión general](01-vision-general.md)
- [Contratos de features](03-contratos-de-features.md)
- [Estructura de la capa](estructura.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- Referencias de features: [project](features/project.md), [tools](features/tools.md), [review](features/review.md), [release](features/release.md), [summary](features/summary.md), [check](features/check.md)
