# Estructura del layer dev

## Un repositorio, una capa, varias features

`xfetch-layers/dev` es **una sola capa**. Se instala una vez:

```bash
xfetch layer install dev
```

y expone un conjunto de features para desarrolladores:

```bash
xfetch dev git
xfetch dev project
xfetch dev tools
xfetch dev review doc <path> [--format ...]
xfetch dev release check
xfetch dev summary
xfetch dev check
```

Las features son módulos de un mismo crate. No son capas independientes y no
tienen entradas de catálogo independientes. Añadir una feature es actualizar la
misma capa `dev`.

## Por qué este modelo

- Una instalación, una actualización, una versión.
- Parseo de argumentos, salida JSON, ayuda y tests compartidos.
- Sin ruido de catálogo: una entrada, `dev`.
- Los límites de cada feature quedan dentro de `src/features/`.
- La capa puede crecer sin multiplicar repositorios ni pasos de instalación.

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
│   ├── en/structure.md
│   └── es/estructura.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── registry.rs
        ├── util.rs
        ├── git/
        │   ├── mod.rs
        │   ├── context.rs
        │   ├── state/mod.rs
        │   ├── history/mod.rs
        │   ├── workflow/mod.rs
        │   └── hygiene/mod.rs
        ├── project/
        │   ├── mod.rs
        │   ├── detect.rs
        │   ├── health/mod.rs
        │   ├── hygiene/mod.rs
        │   └── ecosystem/mod.rs
        ├── tools/
        │   ├── mod.rs
        │   ├── versions.rs
        │   └── env/mod.rs
        ├── review/
        │   ├── mod.rs
        │   ├── doc.rs
        │   ├── links.rs
        │   ├── shell.rs
        │   ├── changelog.rs
        │   ├── toc.rs
        │   ├── schema.rs
        │   └── parser/
        │       ├── mod.rs
        │       ├── json.rs
        │       ├── jsonc.rs
        │       ├── toml.rs
        │       └── markdown.rs
        ├── release/
        │   └── mod.rs
        ├── summary/
        │   └── mod.rs
        └── check/
            └── mod.rs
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

Cada feature es una carpeta con su módulo y sus tests:

- parseo de argumentos;
- salida de texto;
- salida JSON opcional;
- ayuda de la feature;
- tests.

`review/` mantiene el comando de documento en `doc.rs` y separa los validadores
de formato bajo `review/parser/` (`json`, `jsonc`, `toml`, `markdown`).

Features actuales:

| Módulo | Comando | Propósito |
| --- | --- | --- |
| `git/` | `xfetch dev git` | Estado, ramas, tags, historial, commits, hooks e higiene |
| `project/` | `xfetch dev project` | Detección, salud, higiene y ecosistema |
| `tools/` | `xfetch dev tools` | Versiones, entorno y pins de toolchain |
| `review/` | `xfetch dev review` | Documentos, enlaces, shell, changelogs, TOC y schemas |
| `release/` | `xfetch dev release` | Preflight de release y consistencia de versiones |
| `summary/` | `xfetch dev summary` | Resumen de proyecto, git y herramientas |
| `check/` | `xfetch dev check` | Detectar y ejecutar formatters, linters y tests |

## Manifiesto de la capa

`xfetch-layer.json` en la raíz del repositorio:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.2.0",
  "description": "Developer workflow toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

El directorio, el nombre del manifiesto, el nombre de instalación y el binario
usan `dev`:

```text
xfetch-layer-dev
```

## Entrada de catálogo

`index.json` contiene exactamente una entrada:

```json
{
  "schema_version": 1,
  "catalog_version": "0.2.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.2.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "dev",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` es `.` porque la raíz del repositorio es el source de la capa.

Generación:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Añadir una feature

1. Crear `src/features/<name>/mod.rs` con su implementación de `Feature` y su
   `static FEATURE`.
2. Añadir `<name>` a `declare_features!` en `src/features/mod.rs`.
3. Añadir su README de feature y enlazarlo desde `README.md` y este fichero.
4. Añadir tests.
5. Ejecutar `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni
`src/features/registry.rs` para una feature de comando normal. No añadas una
entrada de catálogo nueva ni separes la feature a otro repositorio salvo que
deje de ser una feature de desarrollo.

## Contrato de features

Cada feature debería:

- aceptar `--help`;
- soportar `--json` cuando produce datos estructurados;
- imprimir texto legible por defecto;
- usar stdout para el resultado y stderr para diagnóstico;
- devolver exit code distinto de cero para entrada inválida cuando sea un
  validador;
- acotar lecturas de ficheros y salida de subprocesos;
- no acceder a la red salvo que sea necesario;
- no leer secretos.

## La feature `review`

La feature review agrupa las comprobaciones de documentos:

```text
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown]
xfetch dev review links <path>
xfetch dev review shell <path>... [--shell bash|sh|zsh]
xfetch dev review changelog [path]
xfetch dev review toc <path> [--check]
xfetch dev review schema check <doc> --schema <file>
```

Todos los comandos aceptan `--json` y salen con código `2` si hay errores de validación.

Formatos:

- `auto`: infiere por `.json`, `.jsonc`, `.toml`, `.md` o `.markdown`;
- `json`: JSON estricto;
- `jsonc`: JSON con comentarios;
- `toml`: TOML;
- `markdown`: bloques de código balanceados, espacio en headings ATX y
  caracteres de control.

Los documentos inválidos salen con código `2`. El informe JSON es:

```json
{
  "path": "README.md",
  "format": "markdown",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

La comprobación de Markdown es estructural, no un lint completo de CommonMark.

## Validación

```bash
bash scripts/ci.sh
```

Ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Instalación local

```bash
cargo build
xfetch layer install .
xfetch dev git --short
```

La ruta directa usa el working tree. Un install por nombre desde catálogo usa
`XFETCH_LAYER_REPO` y solo ve contenido commiteado.

## Modelo de dependencias

`Cargo.toml` declara la versión publicada:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

El desarrollo local usa un `.cargo/config.toml` ignorado por git:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

La CI genera el mismo patch desde un clon hermano de la API. Cuando
`xfetch-layer-api` 0.3.3 se publique, el patch ya no será necesario.

## Release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Actualiza `CHANGELOG.md`.
3. Regenera `index.json`.
4. Ejecuta `bash scripts/ci.sh`.
5. Etiqueta y publica desde el repositorio de categoría.
6. Asegura que la ruta `dev` de `xfetch-layers/catalog` apunta a este repo.
