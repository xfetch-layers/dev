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

## Arquitectura y patrón de diseño

La capa es un **monolito modular** pragmático organizado **feature-first**
(package-by-feature, no package-by-layer). Cada directorio de primer nivel bajo
`src/features/` es una rebanada vertical que es dueña de los comandos, el
parseo, la IO y la salida de un dominio de desarrollo. Añadir una feature añade
una rebanada; no añade un crate, un repositorio ni una entrada de catálogo.

Dentro de una rebanada el código sigue cuatro ideas:

1. **Fachada de módulo.** Una carpeta de feature expone una superficie chica y
   estable desde su `mod.rs`. `mod.rs` solo declara submódulos y reexporta con
   `pub(crate) use` lo que otro código puede usar. Las rutas de los comandos se
   mantienen estables aunque la implementación se divida, así los refactors
   quedan locales.
2. **Una responsabilidad por módulo.** Cada comando vive en su propio archivo
   (`doctor.rs`, `license.rs`, `container.rs`, `check.rs`, ...). Los helpers
   compartidos viven en módulos de soporte con nombre (`args.rs`, `files.rs`,
   `paths.rs`, `walk.rs`, `markdown.rs`, `versions.rs`) en lugar de un `utils`
   cajón de sastre.
3. **Command pattern.** Cada feature implementa el trait `Feature` (`name`,
   `summary`, `run`, `describe`) y expone un `static FEATURE`. La función
   `execute` de la feature parsea el primer argumento y despacha al subcomando
   correspondiente; `describe` devuelve la metadata `LayerCommand` que usan el
   `--help` y el registro de la capa.
4. **Collect → model → render.** La colección de datos (filesystem, subprocesos
   acotados) está separada del parseo y de la presentación. Los comandos arman
   un modelo/DTO chico y luego lo renderizan como texto, `--short` o JSON. Los
   parsers y validadores están aislados de la IO.

Convenciones:

- Los tests viven junto al módulo que prueban en `#[cfg(test)] mod tests`.
- Los límites y constantes viven en el módulo que los posee.
- `main.rs`, `layer.rs`, `registry.rs` y `feature.rs` quedan finos; el código de
  una feature no los edita para un comando normal.
- `util/` también está dividido por concern (`process`, `fs`, `toolchain`,
  `semver`) y se reexporta mediante una fachada, así los call sites siguen
  usando `util::project_root` y rutas similares.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure. Es un **monolito modular feature-first con
fachadas de módulo y dispatch explícito de comandos**.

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
        ├── util/
        │   ├── mod.rs
        │   ├── process.rs
        │   ├── fs.rs
        │   ├── toolchain.rs
        │   └── semver.rs
        ├── git/
        │   ├── mod.rs
        │   ├── context/
        │   │   ├── mod.rs
        │   │   ├── git.rs
        │   │   ├── status.rs
        │   │   ├── info.rs
        │   │   └── refs.rs
        │   ├── state/mod.rs
        │   ├── history/mod.rs
        │   ├── workflow/mod.rs
        │   └── hygiene/mod.rs
        ├── project/
        │   ├── mod.rs
        │   ├── detect.rs
        │   ├── health/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── doctor.rs
        │   │   ├── readme.rs
        │   │   ├── license.rs
        │   │   ├── editorconfig.rs
        │   │   ├── structure.rs
        │   │   └── files.rs
        │   ├── hygiene/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── walk.rs
        │   │   ├── gitignore.rs
        │   │   ├── todo.rs
        │   │   └── size.rs
        │   └── ecosystem/
        │       ├── mod.rs
        │       ├── args.rs
        │       ├── paths.rs
        │       ├── container.rs
        │       ├── workspace.rs
        │       ├── deps.rs
        │       └── ci.rs
        ├── tools/
        │   ├── mod.rs
        │   ├── versions.rs
        │   └── env/mod.rs
        ├── review/
        │   ├── mod.rs
        │   ├── markdown.rs
        │   ├── doc.rs
        │   ├── links/
        │   │   ├── mod.rs
        │   │   ├── files.rs
        │   │   └── targets.rs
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
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── check.rs
        │   ├── semver.rs
        │   └── versions.rs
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

Cada feature es una carpeta con su árbol de módulos y sus tests. Los módulos de
comando mantienen juntos el parseo de argumentos, la salida de texto, la salida
JSON opcional y la ayuda de la feature; los helpers compartidos siguen la
convención de una responsabilidad por módulo descrita arriba.

Ejemplos de la división:

- `git/context/` separa el runner de git, el parseo de estado, el modelo
  recolectado y los helpers de refs, con `mod.rs` como fachada.
- `project/health/`, `project/hygiene/` y `project/ecosystem/` agrupan comandos
  por concern y mantienen locales sus helpers (`files`, `walk`, `paths`,
  `args`).
- `release/` separa el shell de la feature, `check`, `semver` y los lectores de
  versión.
- `review/` mantiene el comando de documento en `doc.rs`, comparte los slugs de
  Markdown en `markdown.rs` y divide el chequeo de enlaces bajo `review/links/`.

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

## Utilidades de desarrollo candidatas

Adiciones read-only y offline que encajan en la capa `dev` y **no** se solapan
con la capa `security`. Mantienen el contrato de feature (`--help`, `--json`
cuando hay datos estructurados, IO acotada, sin red, sin secretos) y salen con
código `2` ante errores de validación.

| Candidata | Comando | Por qué encaja |
| --- | --- | --- |
| Diff de claves de entorno | `xfetch dev project env` | Compara claves entre `.env`, `.env.example` y `.env.sample`; reporta faltantes/sobrantes, nunca valores. |
| Inventario de scripts | `xfetch dev project scripts` | Lista scripts de `package.json`, targets de Makefile, tareas de justfile/Taskfile y alias de Cargo. |
| Higiene de archivos | `xfetch dev review file-hygiene` | Whitespace al final, CRLF, falta de newline final, BOM y líneas largas. |
| Marcadores de merge | `xfetch dev review conflicts` | Detecta marcadores `<<<<<<<` / `>>>>>>>` que quedaron en archivos versionados. |
| Resumen de diff | `xfetch dev git diffstat [ref]` | Resumen acotado de archivos y líneas cambiadas desde un ref. |
| Contribuidores | `xfetch dev git contributors` | Resumen acotado de autores/commits desde el historial local. |
| Actividad | `xfetch dev git activity` | Conteo de commits por período desde el historial local. |
| Worktrees | `xfetch dev git worktrees` | Lista worktrees y su estado. |
| Doctor de herramientas | `xfetch dev tools doctor` | Compara pins de toolchain y requisitos de CI contra las herramientas instaladas. |
| Estadísticas de lenguajes | `xfetch dev project languages` | Conteo de archivos/LOC por lenguaje, reutilizando el walker de higiene. |
| Notas de release | `xfetch dev release notes` | Borrador de notas desde commits convencionales desde el último tag. |
| Puertos expuestos | `xfetch dev project ports` | Lee `EXPOSE` y entradas `ports` de Compose en archivos de contenedor. |
| Explicar CI | `xfetch dev ci explain` | Resume jobs, matriz y triggers de workflows desde archivos locales. |

### Límite con la capa `security`

La capa `security` es dueña de la colección de inventario, la firma/verificación
con OpenSSH, la comparación de reportes y la metadata de archivos (permisos,
owner, mode, inode, tamaños, timestamps). El hashing, la generación de
manifiestos, el escaneo de secretos y el manejo de claves SSH también pertenecen
allí. `dev` puede apuntar a archivos pero no debe leer secretos, hashear ni
firmar artefactos, ni reportar metadata de seguridad, por eso esas candidatas
quedan deliberadamente fuera de esta lista.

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
