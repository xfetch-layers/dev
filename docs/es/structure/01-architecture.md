# Arquitectura

[Índice de estructura](../estructura.md) · [English version](../../en/structure/01-architecture.md)

## Un repositorio, una capa, varias features

`xfetch-layers/dev` es **una sola capa**. Se instala una vez:

```bash
xfetch layer install dev
```

y expone un conjunto de features para desarrolladores:

```bash
xfetch dev project
xfetch dev tools
xfetch dev review doc <path> [--format ...]
xfetch dev release check
xfetch dev summary
xfetch dev check
```

Las features son módulos de un mismo crate. No son capas independientes y no
tienen entradas de catálogo independientes. Añadir una feature es actualizar la
misma capa `dev`. Los validadores de formato de documento puros viven en
`libs/reviewers`, un miembro del workspace puro `std` sin IO ni dependencias
externas. La capa declara `reviewers = "0.1.0"` como si estuviera publicado, con
un `[patch.crates-io]` temporal que apunta a la copia local del workspace; el
crate puede mudarse a su propio repositorio y publicarse en crates.io sin tocar
el código de las features. El estado de git vive en la capa
`git` independiente publicada desde `xfetch-layers/git`; usá `xfetch git ...`
para los comandos de repositorio.

## Por qué este modelo

- Una instalación, una actualización, una versión.
- Parseo de argumentos, salida JSON, ayuda y tests compartidos.
- Sin ruido de catálogo: una entrada, `dev`.
- Los límites de cada feature quedan dentro de `src/features/`; el código puro
  reutilizable vive en `libs/`.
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
2. **Una responsabilidad por módulo.** Cada subcomando vive en su propia carpeta
   con el nombre del comando (`doctor/mod.rs`, `container/mod.rs`,
   `check/mod.rs`, ...), con módulos de apoyo cortos dentro cuando hace falta
   (`validate.rs`, `detect.rs`, `render.rs`, `options.rs`). Los helpers
   compartidos por comandos hermanos quedan al lado de esas carpetas (`args.rs`,
   `files.rs`, `paths.rs`); los helpers compartidos por toda la feature viven en
   la raíz de la feature (`walk.rs`, `format.rs`, `versions.rs`)
   en lugar de un `utils` cajón de sastre.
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
- **El código queda libre de Markdown.** La documentación de features vive en
  `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`; no hay
  archivos `.md` bajo `src/`.
- **Un subcomando = una carpeta con su nombre.** La carpeta del comando contiene
  `mod.rs` y sus módulos de apoyo; la fachada del módulo queda en el nivel de la
  feature o del grupo.
- Los límites y constantes viven en el módulo que los posee.
- `main.rs`, `layer.rs`, `registry.rs` y `feature.rs` quedan finos; el código de
  una feature no los edita para un comando normal.
- `util/` también está dividido por concern (`process`, `fs`, `toolchain`,
  `semver`) y se reexporta mediante una fachada, así los call sites siguen
  usando `util::project_root` y rutas similares.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure. Es un **monolito modular feature-first con
fachadas de módulo y dispatch explícito de comandos**, con código y
documentación de features en árboles separados.
