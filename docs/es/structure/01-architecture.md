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
xfetch dev tree src
```

Las features son módulos de un mismo crate. No son capas independientes y no
tienen entradas de catálogo independientes. Añadir una feature es actualizar la
misma capa `dev`. Los chequeos puros de texto vienen del crate externo
`reviewers` ([rscluster/reviewers](https://github.com/rscluster/reviewers)):
validadores de formato y diagnósticos estructurados, conteo genérico de líneas
de código/comentario, extracción de enlaces y anclas, encabezados Markdown,
validación de instancias JSON Schema, validación semántica de Keep a Changelog y
EditorConfig, higiene de archivos de texto plano y extracción de claves dotenv.
Es una librería sin dependencias ni IO, declarada como
`reviewers = "0.1.3"` desde crates.io para producción y releases; el desarrollo
local puede apuntar temporalmente a un checkout del workspace cuya ruta depende
del layout. Cuando la capa se configura con el hook
`post_render`, `layer.rs` agrega el resumen de `review lines` (`code: N` y
`comments: N`) a la salida renderizada con la misma primitiva
`reviewers::count`. El escaneo de árboles de directorios, las visitas en
streaming, el modelo del árbol, los metadatos/estadísticas y el renderizado de
texto base vienen del crate externo `dirrs` (`scan`, `visit`, `Tree`, `Entry`,
`render_text_with`, `format_size`); el slice `tree` posee el parseo CLI y el
renderizado de texto (incluido `--details`), JSON y JSONL. `reviewers` sigue
siendo una librería pura en memoria sin acceso al sistema de archivos y no
cambia. El estado de git vive en la capa `git`
independiente publicada
desde `xfetch-layers/git`; usá `xfetch git ...` para los comandos de repositorio.

## Por qué este modelo

- Una instalación, una actualización, una versión.
- Parseo de argumentos, salida JSON, ayuda y tests compartidos.
- Sin ruido de catálogo: una entrada, `dev`.
- Los límites de cada feature quedan dentro de `src/features/`; el código puro
  reutilizable vive en el crate externo `reviewers`.
- La capa puede crecer sin multiplicar repositorios ni pasos de instalación.

## Arquitectura y patrón de diseño

La capa es un **monolito modular** pragmático organizado **feature-first**
(package-by-feature, no package-by-layer). Cada directorio de primer nivel bajo
`src/features/` es una rebanada vertical que es dueña de los comandos, el
parseo, la IO y la salida de un dominio de desarrollo. Añadir una feature añade
una rebanada; no añade un crate, un repositorio ni una entrada de catálogo.

Dentro de una rebanada el código sigue cuatro ideas:

1. **Fachada de módulo.** Una carpeta de feature expone una superficie chica y
   estable desde su `mod.rs`. El `mod.rs` de la feature posee la implementación
   de `Feature`, el dispatch de comandos y la ayuda del nivel feature. Las
   fachadas de grupo como `health/mod.rs` solo declaran submódulos y reexportan
   con `pub(crate) use` lo que otro código puede usar; los módulos de feature
   reexportan solo sus puntos de entrada curados. Las rutas de los comandos se
   mantienen estables aunque la implementación se divida, así los refactors
   quedan locales.
2. **Una responsabilidad por módulo.** Cada subcomando vive en su propia carpeta
   con el nombre del comando (`doctor/mod.rs`, `container/mod.rs`,
   `check/mod.rs`, ...), con módulos de apoyo cortos dentro cuando hace falta
   (`detect.rs`, `render.rs`, `options.rs`). Los chequeos puros de texto se
   delegan al crate `reviewers`. Los helpers
   compartidos por comandos hermanos quedan al lado de esas carpetas (`files.rs`,
   `paths.rs`); los helpers compartidos por toda la feature viven en la raíz de
   la feature (`walk.rs`, `format.rs`, `versions.rs`) en lugar de un `utils`
   cajón de sastre. El parseo compartido de flags CLI vive en `util/args.rs`.
3. **Command pattern.** Cada feature implementa el trait `Feature` (`name`,
   `summary`, `run`, `describe`) y expone un `static FEATURE`. La función
   `execute` de la feature parsea el primer argumento y despacha al subcomando
   correspondiente; `describe` devuelve la metadata `LayerCommand` que usan el
   `--help` y el registro de la capa, y reutiliza `summary()` como descripción.
   La ayuda es gradual: `xfetch dev --help` lista features, la ayuda de una
   feature lista sus comandos y la de un comando muestra solo su uso y sus
   opciones.
4. **Collect → model → render.** La colección de datos (filesystem, subprocesos
   acotados) está separada del parseo y de la presentación. Los comandos arman
   un modelo/DTO chico y luego lo renderizan como texto o JSON. Los parsers y
   validadores están aislados de la IO.

Convenciones:

- Los tests viven junto al módulo que prueban en un `tests.rs` hermano
declarado con `#[cfg(test)] mod tests;`. No se usan módulos de tests inline.
- El texto de ayuda se separa por nivel en archivos `help.rs`:
  `features/help.rs` para la capa, `<feature>/help.rs` para una feature y
  `<command>/help.rs` para un comando. Los módulos de comando poseen el
  parseo/dispatch y llaman a su `help.rs`.
- **El código queda libre de Markdown.** La documentación de features vive en
  `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`; no hay
  archivos `.md` bajo `src/`.
- **Un subcomando = una carpeta con su nombre.** La carpeta del comando contiene
  `mod.rs` y sus módulos de apoyo; la fachada del módulo queda en el nivel de la
  feature o del grupo.
- Los límites y constantes viven en el módulo que los posee.
- `main.rs`, `layer.rs`, `registry.rs` y `feature.rs` quedan finos; el código de
  una feature no los edita para un comando normal.
- `util/` también está dividido por concern (`args`, `process`, `fs`,
  `toolchain`, `semver`) y se reexporta mediante una fachada, así los call
  sites siguen usando `util::project_root`, `util::parse_json_args` y rutas
  similares. El parser compartido de `--json`/ayuda vive en `util/args.rs` para
  comandos con solo flags JSON/ayuda; los comandos con opciones extra las
  manejan localmente usando `util::is_help` y las mismas convenciones.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure. Es un **monolito modular feature-first con
fachadas de módulo y dispatch explícito de comandos**, con código y
documentación de features en árboles separados.
