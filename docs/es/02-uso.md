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
[summary](features/summary.md), [check](features/check.md),
[tree](features/tree.md).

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
  archivos ni imprime secretos (incluidos los valores de `.env`).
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
xfetch dev project env [--json]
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
xfetch dev tools path [nombre...] [--json]
xfetch dev tools toolchain [--json]

xfetch dev review doc <ruta> [--all] [--format auto|<format>] [--json] [--line]
xfetch dev review links <ruta> [--all] [--json]
xfetch dev review hygiene <ruta> [--max-line N] [--json]
xfetch dev review file-hygiene <ruta> [--max-line N] [--json]
xfetch dev review imports <ruta> [--all] [--json]
xfetch dev review lines <ruta> [--language <lista>] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <lista>] [--total] [--json] [--limit N]
xfetch dev review manifest [ruta] [--json]
xfetch dev review all <ruta> [--json] [--line]
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--shellcheck] [--json]
xfetch dev review changelog [ruta] [--json]
xfetch dev review toc <ruta> [--check] [--json]
xfetch dev review schema check <doc> --schema <archivo> [--json]

xfetch dev release [check] [--json]
xfetch dev release semver [version] [--json]
xfetch dev release notes [version] [--path <archivo>] [--json]

xfetch dev summary [--lines] [--json]

xfetch dev check [--list|--run] [--json]

xfetch dev tree [ruta] [--limit N] [--hidden] [--dirs-only] [--size] [--metadata] [--stats] [--glyphs|--no-glyphs|--ascii] [--json]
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

### `project env`

```bash
xfetch dev project env
xfetch dev project env --json
```

Compara las claves de `.env`, `.env.example` y `.env.sample` en la raíz del
proyecto (nunca imprime valores). Usa `.env.example` como plantilla si existe,
luego `.env.sample` y luego `.env`; informa claves faltantes y sobrantes por
archivo y `in_sync`. Sin archivos env responde con una nota y sale con `0`.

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

### `tools path`

```bash
xfetch dev tools path
xfetch dev tools path cargo node --json
```

Localiza las herramientas indicadas (por defecto: todas las de `tools
versions`) en las entradas de `PATH` e informa instalaciones duplicadas. El
JSON devuelve entradas en `tools` con `name`, `paths` y `duplicate`, más un
contador `duplicates`.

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

### `review hygiene`

```bash
xfetch dev review hygiene src/
xfetch dev review hygiene src/lib.rs --max-line 100 --json
xfetch dev review file-hygiene docs/
```

Revisa higiene de texto plano con `reviewers::hygiene`: BOM UTF-8 inicial,
finales de línea CRLF, espacios o tabulaciones finales, falta de salto de línea
final y líneas más largas que `--max-line` (por defecto 120 caracteres).
`file-hygiene` es un alias. Los archivos binarios o no UTF-8 se omiten en
recorridos de directorio; un archivo explícito ilegible es error. Sale con `2`
si hay problemas.

### `review imports`

```bash
xfetch dev review imports src/
xfetch dev review imports src/index.ts --json
xfetch dev review imports src/ --all
```

Comprueba imports relativos en archivos fuente JavaScript y TypeScript usando
`reviewers::imports`. Los paquetes bare, URLs y alias de rutas se informan como
externos; los especificadores relativos y absolutos se resuelven con
extensiones fuente, fallbacks `index.*` y reemplazos TypeScript para
extensiones JavaScript. Los imports rotos salen con código `2`. `--all` lista
cada import con su estado; ver
[review imports](features/review.md#review-imports).

### `review lines`

Cuenta líneas de código, comentario y vacías por archivo. Pasá un archivo o un
directorio, o `--all` para recorrer todos los archivos bajo el directorio
actual; la salida de texto imprime un bloque por archivo con su nombre y
extensión como encabezado (ruta relativa en recorridos de directorio).
`--limit` limita los archivos listados (por defecto 200, máximo 500) y `--json`
emite totales más un arreglo `files`. `--language` restringe el conteo a claves
de lenguaje separadas por comas (repetible) y `--total` agrega totales de
`code`/`comments` a la salida de texto. Ver
[review lines](features/review.md#review-lines).

```bash
xfetch dev review lines src/main.rs
xfetch dev review lines src
xfetch dev review lines --all --json
```

`dev` también anuncia el hook `post_render`. Activalo en la lista `layers` para
agregar el resumen agregado `code: N` / `comments: N` a cada fetch:

```json
"layers": [
    { "layer": "dev", "hooks": ["post_render"] }
]
```

### `review manifest`

```bash
xfetch dev review manifest
xfetch dev review manifest Cargo.toml --json
xfetch dev review manifest package.json
```

Valida la estructura de `Cargo.toml` y `package.json` y comprueba que las
versiones declaradas sean semver válidas. Sin ruta revisa ambos archivos en la
raíz del proyecto.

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
con `-n`; no se ejecuta nada. `--shellcheck` ejecuta `shellcheck` en su lugar,
si está disponible en `PATH`.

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
`CHANGELOG.md`. Los desajustes, versiones semver inválidas y manifiestos ausentes fallan; una
entrada de changelog ausente se informa como advertencia. La comprobación
`semver` exige que toda versión presente sea SemVer 2.0.0 válida (`v` inicial
opcional). Las comprobaciones de limpieza de
Git y del tag de release viven en la capa `git` (`xfetch git release <version>`).

### `release semver`

```bash
xfetch dev release semver
xfetch dev release semver 0.1.0
xfetch dev release semver v1.2.3-rc.1+build
xfetch dev release semver 0.1.0 --json
```

Sin argumento valida todas las versiones de los manifiestos. Las versiones
inválidas salen con código `2`.

### `release notes`

```bash
xfetch dev release notes 0.1.0
xfetch dev release notes --path CHANGELOG.md --json
```

Extrae la sección del changelog para una versión (por defecto: versión del
proyecto) usando `reviewers::changelog::notes`. Una sección ausente sale con
código `2`.

## summary

```bash
xfetch dev summary
xfetch dev summary --lines
xfetch dev summary --json
```

Combina la detección del proyecto con las versiones de `rustc`, `cargo`, `node`,
`python3`, `go` y `docker` en un solo objeto. `--json` devuelve `project` y
`tools`. `--lines` además recorre el proyecto y agrega totales de `code`,
`comments` y `blank` en texto y JSON.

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

## tree

```bash
xfetch dev tree
xfetch dev tree src
xfetch dev tree . --limit 200 --size --metadata --stats --json
xfetch dev tree docs --hidden --dirs-only --ascii
```

Dibuja el árbol de directorios del proyecto actual o de la ruta indicada usando
el crate externo `dirrs`. No hay flag de profundidad: la ruta se recorre
recursivamente hasta `--limit` entradas (por defecto 500, máximo 1000) y un
límite interno de seguridad. Las entradas ocultas se omiten salvo que se pase
`--hidden`/`-a`, `--dirs-only`/`-d` lista solo directorios, `--size` agrega
tamaños de archivo y totales recursivos de directorios, `--metadata` devuelve
metadatos portables y `--stats` agrega totales de archivos/directorios/enlaces/
bytes. Los directorios pesados del proyecto (`.git`, `target`, `node_modules`,
...) se omiten siempre; los enlaces simbólicos se muestran sin seguirse y los
errores no fatales de recorrido se exponen en `errors`.

Ver [tree](features/tree.md) para los contratos completos de opciones y JSON.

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
- Referencias de features: [project](features/project.md), [tools](features/tools.md), [review](features/review.md), [release](features/release.md), [summary](features/summary.md), [check](features/check.md), [tree](features/tree.md)
