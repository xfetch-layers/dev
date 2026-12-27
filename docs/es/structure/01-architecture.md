# Arquitectura y modelo de programación

[Índice de estructura](../estructura.md) · [English version](../../en/structure/01-architecture.md)

Este capítulo define la constitución arquitectónica de la capa `dev` y la
estructura que sigue cada cambio. Adapta la estructura de código interna del
core de `xfetch` a una capa instalable: un crate, slices verticales de
features, dispatch explícito de comandos y dependencias delegadas. El
[Modelo de estructura objetivo](#modelo-de-estructura-objetivo) es el modelo que
deben seguir cada módulo nuevo, refactor y limpieza; el árbol actual converge a
él de forma progresiva.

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
tienen entradas de catálogo independientes. Añadir una feature actualiza la
misma capa `dev`. La capa conserva solo su parseo CLI, orquestación, I/O
acotada y presentación; los chequeos puros y las primitivas de árbol
reutilizables viven en crates externos propios (`reviewers`, `dirrs`,
`xfetch-layer-api`). El estado de Git vive en la capa `git` separada publicada
desde `xfetch-layers/git`; usá `xfetch git ...` para comandos de repositorio.

## Línea de base actual

- Una capa nativa instalable: `xfetch-layer-dev`, construida desde
  `src/main.rs`, Rust edición 2024, MSRV 1.97.0.
- `src/features/` contiene los slices de features; `src/features/mod.rs`,
  `feature.rs`, `layer.rs`, `registry.rs` y `help.rs` forman el núcleo de
  protocolo delgado.
- En esta revisión cada archivo `.rs` bajo `src/` está en o por debajo del
  objetivo de 100 líneas. No hay excepciones de tamaño registradas actualmente.
- Límites de dependencias reutilizables:
  - `reviewers = "0.1.3"`: validadores de documentos, diagnósticos, conteo de
    líneas, enlaces/anclas, encabezados Markdown, JSON Schema, changelog,
    EditorConfig, semver, higiene de texto plano, claves dotenv y parseo de
    imports en `std` puro; sin I/O ni acceso al sistema de archivos.
  - `dirrs = "0.1.2"`: escaneo/visita de árboles de directorios, modelos de
    árbol, metadatos, estadísticas, renderizado de texto base y formateo de
    tamaños.
  - `xfetch-layer-api = "0.3.3"`: protocolo request/response de capa, trait
    `Feature` y metadata de comandos de capa.
- Producción resuelve las dependencias desde crates.io. Los parches locales del
  workspace viven solo en un `.cargo/config.toml` ignorado por git y no deben
  commitearse.

## Por qué este modelo

- Una instalación, una actualización, una versión y una entrada de catálogo
  (`dev`).
- Parseo de argumentos, salida JSON, ayuda gradual y tests compartidos.
- Los límites de cada feature quedan dentro de `src/features/`; el código puro
  reutilizable vive en `reviewers`, `dirrs` o `xfetch-layer-api` en lugar de
  copiarse entre features.
- Los archivos quedan chicos y las carpetas aparecen solo cuando una
  responsabilidad real necesita dividirse.
- La capa crece sin multiplicar repositorios ni pasos de instalación.

## Constitución arquitectónica

Estas reglas son intencionalmente estrictas. Si un cambio necesita una
excepción, registrala en este capítulo y agregá un ítem de seguimiento en
[05 Candidatas y límites](05-candidates-and-boundaries.md) en lugar de esconderla
en el código.

1. **Capa primero, feature segundo.** `dev` es una capa y `src/features/` posee
   slices verticales (`project`, `tools`, `review`, `release`, `summary`,
   `check`, `tree`). Dentro de un slice, dividí por comando o responsabilidad
   (`options/`, `text/`, `json/`, `files.rs`, `render.rs`, `validate.rs`), nunca
   por capa sintáctica ("todos los structs", "todas las funciones"). Añadir una
   feature de desarrollo suma un slice, documentación, enlaces y tests; no suma
   un crate, repositorio ni entrada de catálogo salvo que deje de ser una
   feature de desarrollo.

2. **Una responsabilidad por archivo; objetivo de 100 líneas por defecto.**
   Mantené cada archivo `.rs` en un máximo de 100 líneas físicas (`wc -l`),
   incluidos los tests. Un archivo que supera las 100 líneas o mezcla flujos
   distintos se convierte en una carpeta con el mismo nombre: `foo.rs` pasa a
   `foo/mod.rs` más archivos hijos enfocados. Solo boilerplate estructural
   inevitable (imports grandes, datos de derives/tablas, datos embebidos o
   generados) puede superar las 100 líneas, y la excepción se registra en este
   capítulo; los archivos con lógica pesada deben dividirse. Los tests viven
   junto al módulo en `tests.rs` o `tests/`.

3. **División recursiva por responsabilidad; la profundidad sigue la
   necesidad.** Si un archivo hijo vuelve a crecer, repetí el mismo movimiento
   dentro de esa carpeta: `foo/bar.rs` pasa a `foo/bar/mod.rs` más hijos
   enfocados en su responsabilidad. No hay límite fijo de profundidad; las
   carpetas anidadas aparecen solo al dividir un archivo o responsabilidad real,
   nunca como niveles vacíos precreados. Los nombres de carpeta describen la
   responsabilidad (`options`, `parse`, `flags`, `traversal`, `filters`,
   `render`, `json`, `validate`, `run`, `tests`, ...), no cajones genéricos como
   `utils` o `misc`.

4. **`mod.rs` es una fachada.** Declara submódulos y reexporta solo la superficie
   interna de capa acotada que otros módulos necesitan. Conserva el cableado y
   la cola mínima, no la lógica de negocio. El `mod.rs` de una feature posee la
   implementación de `Feature`, el dispatch del primer argumento y la ayuda del
   nivel feature; las fachadas de grupo solo declaran submódulos y
   reexportaciones curadas con `pub(crate) use`. Las rutas de comandos se
   mantienen estables cuando la implementación se divide, así los refactors
   quedan locales.

5. **La visibilidad es una frontera.** Por defecto private. Usá `pub(super)`
   para helpers del padre/hermanos y `pub(crate)` solo para la API interna real
   compartida entre módulos o features. No amplíes la visibilidad solo porque el
   crate es binary-only. Una feature no debe entrar en submódulos privados de
   otra feature; los seams compartidos son funciones `pub(crate)` curadas como
   `project::walk`, `project::languages`, `project::detect_project` o
   `review::lines::summary`.

6. **Las dependencias apuntan hacia adentro y quedan dentro de la capa.** La
   dirección esperada es `main -> features::layer/registry -> feature execute ->
   módulos de comando -> módulos de apoyo`. La orquestación de comandos llama a
   helpers de parseo, recolección, validación y renderizado; los helpers no
   vuelven a llamar al dispatch de comandos ni al protocolo de capa. Dentro de
   una feature, `run`/`execute` compone módulos chicos; los módulos de apoyo de
   nivel inferior quedan portables y no importan `layer.rs`, `FeatureResult` ni
   helpers de salida CLI salvo que sean parte del contrato de
   presentación/resultado. La lógica pura transversal pertenece a
   `reviewers`/`dirrs`; el protocolo de capa pertenece a `xfetch-layer-api`.

7. **Modelo, I/O y renderizado están separados.** Los comandos recolectan datos
   del filesystem o de procesos, arman un modelo/DTO chico y luego renderizan
   texto, JSON o JSONL. Los módulos de feature poseen la recolección acotada de
   filesystem/procesos; los validadores de `reviewers` son puros y nunca hacen
   I/O; `dirrs` posee el escaneo/visita de árboles, metadatos, estadísticas y
   renderizado base; `tree` posee el parseo CLI y la presentación de texto, JSON
   y JSONL. `layer.rs` maneja el protocolo de capa y hooks, no lógica de
   dominio. Ningún renderizador hace sondas ocultas.

8. **Los errores convergen en el protocolo de capa.** Los helpers internos
   devuelven `Result<T, String>` o resultados de dominio; `Feature::run` de una
   feature devuelve `Result<FeatureResult, String>`; `layer.rs` mapea resultados
   a `LayerResponse` y exit codes. Los validadores devuelven exit code `2`
   cuando falla la validación. Las features no llaman a `process::exit`, y los
   validadores puros no imprimen. stdout lleva el resultado del comando; los
   diagnósticos quedan en stderr.

9. **Los detalles de plataforma e IO quedan en bordes y dependencias.** A
   diferencia del binario del core, `dev` no tiene carpeta `platform/`. Las
   diferencias de sistema operativo vienen de las dependencias propias (`dirrs`,
   `reviewers`, `xfetch-layer-api`) o de helpers mínimos `#[cfg(...)]` en el
   borde de `util/` y el descubrimiento de herramientas (`util/fs.rs`,
   `util/process/executable.rs`, `util/toolchain/versions.rs`,
   `tools/versions/catalog.rs`). La lógica de features queda portable. Las
   lecturas de archivos y la salida de subprocesos son acotadas; el acceso a red
   está prohibido salvo que un comando lo documente explícitamente; la capa
   permanece de solo lectura salvo que un comando indique lo contrario.

10. **La lógica pura reutilizable se mueve a crates de dependencia propios.**
    La validación de formatos de documento, diagnósticos, conteo de líneas,
    extracción de enlaces/imports, TOC Markdown, JSON Schema, changelog,
    EditorConfig, semver, higiene de texto plano y claves dotenv viven en
    `reviewers`. El escaneo/visita de árboles/modelos/metadatos/estadísticas/
    renderizado base viven en `dirrs`. El request/response de capa y el
    contrato `Feature` viven en `xfetch-layer-api`. La capa posee el parseo CLI,
    la orquestación de features, la I/O acotada y la salida de texto/JSON/JSONL.
    No dupliques lógica pura en features ni agregues I/O de filesystem a
    `reviewers`; cuando cambie su API, publicá la dependencia de forma
    independiente.

11. **Seguridad y límites son explícitos.** Nunca imprimas secretos (incluidos
    valores de archivos `.env`). Validá rutas y argumentos antes de leer. Los
    hooks de capa son opt-in; `post_render` agrega solo el resumen de `review
    lines` mediante `reviewers::count`. El conteo y el recorrido son ilimitados
    por defecto; cualquier tope es un flag explícito y documentado
    (`--limit`, `--max-files`, `--max-depth`, `--max-line`, ...), no una
    constante oculta. Las guardas de seguridad restantes (límites de lectura
    por archivo, captura acotada de subprocesos, saltos de binarios/UTF-8) siguen
    documentadas y nunca deben hacer que un comando afirme silenciosamente que
    sus resultados son completos.

12. **Las features son aditivas y propias de la capa.** Añadir una feature o
    comando queda dentro de `src/features/`, actualiza ambas documentaciones de
    feature (`docs/en/features/` y `docs/es/features/`), enlaces y tests. No
    edites `src/main.rs`, `src/features/layer.rs` ni `src/features/registry.rs`
    para un comando normal. Mantené las versiones publicadas de dependencias en
    `Cargo.toml` y usá parches locales solo en `.cargo/config.toml` ignorado por
    git.

13. **Los tests viajan con el código.** Los tests unitarios viven junto al
    módulo en un `tests.rs` o subárbol `tests/` hermano; las suites grandes
    dividen casos por responsabilidad bajo `tests/` mientras `tests.rs` sigue
    siendo la entrada del módulo. Los contratos de protocolo de capa y ayuda
    gradual viven bajo `src/features/layer/tests/`. No se usan módulos de tests
    inline. Los refactors preservan cobertura y mantienen verde toda la
    compuerta (`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D
    warnings`, `cargo test`).

La deuda conocida, las candidatas y los límites entre capas se registran en
[05 Candidatas y límites](05-candidates-and-boundaries.md).

## Modelo de estructura objetivo

Este modelo es la definición de estructura a seguir desde ahora. Cada módulo
nuevo, refactor y limpieza sigue estas reglas. La convergencia es progresiva:
aplicá el modelo cuando toques un área; no crees carpetas vacías ni hagas una
reescritura total de una vez.

### División recursiva por responsabilidad

- Una carpeta posee una responsabilidad; una carpeta anidada posee una
  subresponsabilidad con un nombre concreto.
- Cuando un archivo tiene más de 100 líneas o mezcla flujos, reemplazalo por una
  carpeta con el mismo nombre: `options.rs` pasa a `options/mod.rs` más archivos
  divididos por responsabilidad (`parse.rs`, `flags.rs`, `traversal.rs`,
  `filters.rs`, `display_options.rs`, `values.rs`).
- Dentro de esa carpeta, `mod.rs` es solo una fachada: declara submódulos y
  reexporta la superficie acotada; sin lógica de negocio.
- Si uno de los archivos nuevos crece por encima de 100 líneas, dividilo del
  mismo modo dentro de su propia carpeta; la recursión continúa a cualquier
  profundidad según necesidad.
- Las subcarpetas se crean solo cuando hay contenido real para dividir; sin
  niveles vacíos ni anidamiento especulativo.
- Las excepciones por encima de 100 líneas son solo para boilerplate estructural
  o datos generados/embebidos, y deben justificarse y registrarse en este
  capítulo; los archivos con lógica pesada deben dividirse.

Ejemplo actual de la forma (`src/features/tree/`):

```text
src/features/tree/
├── mod.rs          fachada: impl de Feature + dispatch
├── help.rs         uso y opciones del comando
├── options/
│   ├── mod.rs      struct Options + entrada de parseo
│   ├── parse.rs    loop de argumentos + validación
│   ├── flags.rs    flags booleanos
│   ├── traversal.rs --limit/--max-files/--max-depth
│   ├── filters.rs  filtros de extensión/nombre/tamaño
│   ├── display_options.rs --sort/--root-label/--size-format
│   └── values.rs   parsers de valores compartidos
├── scan.rs         Options -> dirrs::Options
├── text/
│   ├── mod.rs      dispatch de texto
│   ├── stream.rs   salida de texto en streaming
│   └── custom.rs   renderer custom de árbol con iconos/detalles
├── json/
│   ├── mod.rs      modelo JSON
│   ├── jsonl.rs    registros JSONL en streaming + resumen
│   ├── jsonl_entries.rs registros de entrada desde el modelo de árbol
│   └── shared.rs   helpers compartidos de valores JSON
├── display.rs      iconos y sufijos inline por entrada
├── summary.rs      bloques de stats/metadatos/errores
├── time.rs         formateo Unix/UTC
└── tests.rs        entrada de tests del módulo
    └── tests/      casos enfocados por responsabilidad
```

### Tests hermanos

Los tests unitarios viven junto al módulo en un `tests.rs` o carpeta `tests/`
hermana, nunca en módulos inline. Un módulo que pasa a carpeta conserva sus
tests en la misma carpeta (`tests.rs` o `tests/`). Los tests de protocolo de
capa, precedencia de ayuda y contratos entre features viven en
`src/features/layer/tests/`; esta capa no tiene un árbol de tests separado a
nivel de crate. Los fixtures quedan chicos y locales a los tests que los poseen.

### Sin Markdown en `src/`

Los archivos fuente contienen solo comentarios de código y doc comments. La
documentación de diseño, uso y mantenimiento vive bajo `docs/en/` y `docs/es/`;
no hay archivos Markdown bajo `src/`.

### Fronteras de plataforma y dependencias

`dev` no tiene un mapa de módulos de plataforma. El comportamiento específico
del sistema operativo se delega a los crates propios (`dirrs` para
filesystem/árbol, `reviewers` para reglas puras de texto, `xfetch-layer-api`
para protocolo) o queda aislado en helpers mínimos `#[cfg(...)]` en `util/` y el
descubrimiento de herramientas. Las carpetas de features no contienen
subcarpetas de plataforma ni lógica de negocio específica de OS. Esto mantiene
las features portables y enfoca la capa en orquestación CLI y presentación.

El mismo principio aplica a validación e internos de árbol: si un helper es puro
y reutilizable entre capas, movelo a su crate de dependencia propio en lugar de
hacer crecer un módulo `utils` local de la feature. Si necesita I/O para
ejecutarse, queda en la capa de recolección acotada de la feature y se inyecta
en los helpers puros.

### Disposición de documentación (objetivo)

```text
docs/
├── README.md                 índice bilingüe de documentación
├── en/
│   ├── structure.md          mapa de estructura en inglés
│   ├── structure/
│   │   ├── 01-architecture.md
│   │   ├── 02-code-layout.md
│   │   ├── 03-layer-and-release.md
│   │   ├── 04-development.md
│   │   └── 05-candidates-and-boundaries.md
│   └── features/             un archivo de morfología completa por feature
└── es/
    ├── estructura.md         mapa de estructura en español (espejo)
    ├── structure/            capítulos en español (espejo, mismos nombres)
    └── features/             archivos de features en español (espejo)
```

- `docs/README.md` indexa ambos idiomas.
- Las páginas en inglés son la fuente de autoría; las páginas en español las
  espejan bajo `es/` con los mismos capítulos y nombres de archivo de feature.
- Los capítulos de estructura contienen el modelo, layout actual, contrato de
  capa/release, flujo de desarrollo y límites pendientes. La documentación de
  features contiene morfología de comandos, opciones, salidas y contratos JSON.
- Un hecho, un hogar: los capítulos de estructura describen arquitectura y
  enlazan a las features para flags y contratos; las features se enlazan por
  nombre relativo; no vive Markdown bajo `src/`.

## Ejecución de comandos y flujo de datos

1. `main` llama a `features::run()`; `features::layer` lee el `LayerRequest`,
   maneja `describe`, `pre_fetch` y `post_render`, y despacha al registro de
   features.
2. La función `execute` de una feature maneja `-h`/`help`, parsea la primera
   acción posicional y llama al módulo de comando correspondiente.
3. Los módulos de comando parsean sus propias opciones, resuelven rutas contra
   el `cwd` del request y validan argumentos antes de la I/O.
4. Los módulos de recolección hacen lecturas acotadas de filesystem/procesos;
   los chequeos puros de texto van a `reviewers`; el escaneo/visita de árboles
   y el renderizado base van a `dirrs`.
5. Los comandos arman un modelo/DTO chico y renderizan texto, JSON o JSONL.
6. `FeatureResult` lleva el exit code y stdout; los diagnósticos quedan en
   stderr. `layer.rs` mapea el resultado a `LayerResponse`.
7. Cuando la capa se configura con el hook `post_render`, `layer.rs` agrega el
   resumen agregado de `review lines` (`code: N`, `comments: N`) a la salida
   renderizada usando `reviewers::count`.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure. Es un **monolito modular feature-first con
fachadas de módulo y dispatch explícito de comandos**, con código y
documentación de features en árboles separados y la lógica pura reutilizable
delegada a crates de dependencia propios.
