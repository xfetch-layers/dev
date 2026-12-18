# Contratos de features de dev

La capa `dev` es un crate feature-first con siete slices verticales bajo
`src/features/`. Cada feature implementa el trait interno `Feature` (`name`,
`summary`, `run`, `describe`) y expone un `static FEATURE`; el runner de
`layer.rs` maneja el protocolo y delega.

Esta página define lo que promete cada feature. La sintaxis detallada y la
morfología completa de comandos están en [Uso](02-uso.md) y en las referencias
de features bajo [features/](features/) ([project](features/project.md),
[tools](features/tools.md), [review](features/review.md),
[release](features/release.md), [summary](features/summary.md),
[check](features/check.md), [tree](features/tree.md)); el layout de módulos
está en
[Estructura de la capa](estructura.md).

## Contrato común

Cada feature:

- acepta `-h`/`--help` e imprime su propia ayuda;
- acepta `--json` cuando produce datos estructurados;
- imprime resultados en stdout y diagnósticos en stderr;
- resuelve rutas relativas contra el directorio de trabajo del `LayerRequest`;
- devuelve código de salida `2` para entrada inválida o fallos de validación;
- hace solo lecturas acotadas y salida de subprocesos acotada;
- no escribe archivos del proyecto, no instala herramientas, no usa red y no
  imprime secretos (incluidos los valores de archivos `.env`).

## `project`

**Propósito:** reportar datos del proyecto actual sin modificarlo.

**Comandos:** `detect` (por defecto), `doctor`, `readme`, `license`,
`editorconfig`, `structure`, `gitignore`, `env`, `todo`, `scripts`, `languages`,
`frameworks`, `size`, `container`, `workspace`, `deps`, `ci`.

**Entradas:** el directorio del proyecto (`cwd` del request), más `--limit` para
`size` (por defecto 15) y `--json` en todos.

**Salidas:** comprobaciones legibles o un objeto JSON por comando. `doctor`
agrega las comprobaciones individuales.

**Garantías:**
- La detección se basa en archivos marcadores como `Cargo.toml`,
  `package.json`, `pyproject.toml`, `go.mod`, `CMakeLists.txt` y lockfiles.
- Las lecturas omiten directorios pesados o generados y están acotadas.
- `env` compara solo nombres de variables entre `.env`, `.env.example` y
  `.env.sample` (máximo 256 KiB por archivo) y nunca incluye valores en la
  salida.
- No se ejecuta ninguna herramienta del proyecto ni se escribe ningún archivo.

**Modos de fallo:** la ausencia de marcadores produce un informe mínimo, no un
crash; límites inválidos son errores de uso; `size` y `todo` no recorren árboles
sin límite.

## Hooks de la capa

`dev` anuncia un hook, `post_render`. Cuando se habilita en la configuración
`layers`, el hook agrega dos líneas al contenido renderizado: `code: <N>` y
`comments: <N>`, agregadas con el mismo escaneo de `review lines --all` en el
`cwd` del request. `pre_fetch` no hace nada. El hook nunca hace fallar un fetch; un
directorio ausente o ilegible aporta conteos en cero.

## `tools`

**Propósito:** reportar herramientas instaladas, datos del entorno y pins de
toolchain.

**Comandos:** `versions`/`list` (por defecto), `env`, `path`, `toolchain`.

**Entradas:** el entorno actual y PATH, nombres opcionales para `path`; `--json`
para salida estructurada.

**Salidas:** una línea por herramienta o un objeto indexado por nombre; `env`
imprime OS, shell, terminal, CI, locale y PATH; `path` informa rutas resueltas e
instalaciones duplicadas; `toolchain` imprime la comparación entre pins e
instalación.

**Garantías:**
- Las herramientas ausentes no hacen fallar el comando; JSON usa `null`.
- Las variables de entorno que parecen secretos nunca se imprimen.
- Las versiones salen del comando de versión de cada herramienta.
- No se instala nada ni se usa red.

**Modos de fallo:** un comando de versión roto degrada a `not found`/`null` en
lugar de abortar el informe.

## `review`

**Propósito:** validar documentos y scripts del proyecto.

**Comandos:** `doc`, `links`, `hygiene` (alias `file-hygiene`), `imports`,
`lines`, `manifest`, `shell`, `changelog`, `toc`, `schema check`, `all`.

**Entradas:** una o más rutas, `--format` y `--line` para `doc`, `--shell` y
`--shellcheck` para `shell`, `--check` para `toc`, `--schema` para
`schema check`, `--max-line` para `hygiene`, `--all` para
`links`/`imports`/`lines`/`doc`, `--language`, `--total` y `--limit` para
`lines`, y `--json`.

**Salidas:** un resultado de texto o un informe JSON con `path`, `format`,
`valid` y `errors`; `doc --line` agrega contexto de líneas y `diagnostics` en
JSON.

**Garantías:**
- Los archivos están limitados a 4 MiB y deben ser UTF-8 válido.
- Las comprobaciones Markdown son estructurales (fences, espaciado ATX,
  caracteres de control), no un lint completo de CommonMark.
- `shell` ejecuta el intérprete elegido solo con `-n`, o `shellcheck` si se usa
  `--shellcheck`.
- `lines` acepta un archivo, un directorio o `--all`; lee archivos UTF-8 de hasta
  1 MiB cada uno con un presupuesto compartido de 64 MiB, imprime un bloque por
  archivo con nombre y extensión como encabezado y delega la clasificación de
  líneas en `reviewers::count`. Los archivos de texto desconocidos se cuentan sin
  sintaxis de comentario. `--language` filtra por clave de lenguaje detectada y
  `--total` agrega totales de código/comentario.
- `imports` recorre archivos JavaScript/TypeScript hasta 500 archivos, 5,000
  imports y profundidad 12, comprueba que los especificadores relativos y
  absolutos tengan destino y reporta paquetes bare, URLs y alias como externos.
  La extracción y resolución se delegan en `reviewers::imports`.
- `manifest` valida la estructura y versiones semver de `Cargo.toml` /
  `package.json` sin ejecutar gestores de paquetes.
- `links` extrae enlaces de Markdown, HTML, CSS, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, documentos
  estructurados JSON/YAML e iCalendar, ignora URLs externas y resuelve rutas
  relativas y anclas, incluidas las de archivos destino cuyo formato las
  define.
- `hygiene` (alias `file-hygiene`) escanea archivos de texto con los mismos
  límites que `links`/`imports` y delega en `reviewers::hygiene` (`check_file`
  y `check_files`) los chequeos de BOM, CRLF, espacios/tabulaciones finales,
  falta de salto de línea final y líneas mayores que `--max-line` (por defecto
  `DEFAULT_MAX_LINE_LENGTH`, 120). Sale con `2` si hay problemas.
- `doc --all`, `links --all`, `imports --all` y `all`/`--all` prefijan cada
  línea de resultado con la ruta del documento; `all` combina validación de
  documentos y enlaces.
- `schema check` soporta el subconjunto documentado de JSON Schema con un
  documento JSON estricto y un schema JSON o YAML.
- Los chequeos puros de texto (validadores de formato y diagnósticos
  estructurados, helpers de enlaces y encabezados, extracción y resolución de
  imports, validación de instancias JSON Schema, validación de changelog,
  validación de EditorConfig, higiene de archivos y claves de entorno) vienen
  del crate `reviewers`; la capa posee el parseo de argumentos, lecturas
  acotadas, resolución de rutas y renderizado de salida.
- No se modifica nada ni se usa red.

**Modos de fallo:** los documentos inválidos y los enlaces/imports rotos salen
con `2`; los errores de documento incluyen errores con línea en el informe JSON.
Un intérprete ausente para `shell` se reporta como error.

## `release`

**Propósito:** verificar que el release está listo y que las versiones son
consistentes.

**Comandos:** `check` (por defecto), `semver [version]`, `notes [version]`.

**Entradas:** `Cargo.toml`, `xfetch-layer.json`, `index.json`, `CHANGELOG.md`;
`--path` opcional para `notes`.

**Salidas:** resultado de check o JSON; `semver` valida una versión o todas las
de los manifiestos; `notes` extrae una sección del changelog como texto o JSON.

**Garantías:**
- Versiones desalineadas, valores semver inválidos o manifiestos ausentes hacen
  fallar el check.
- Una entrada de changelog ausente es una advertencia; `notes` sale con `2` si
  la sección no existe.
- No se crea tag, commit ni publicación.
- Las comprobaciones de limpieza y tag de Git pertenecen a la capa `git`
  (`xfetch git release <version>`).

**Modos de fallo:** versiones semver inválidas salen con `2`; versiones
desalineadas o ausentes devuelven un check fallido con los motivos.

## `summary`

**Propósito:** resumen de proyecto y herramientas en una sola llamada.

**Entradas:** el directorio del proyecto, el entorno local y `--lines`.

**Salidas:** líneas legibles o un objeto JSON con `project`, `tools` y totales
`lines` opcionales.

**Garantías:**
- Reutiliza la misma detección de solo lectura que `project` y `tools`.
- Las herramientas ausentes usan `null`.
- El estado de Git no se incluye; usa la capa `git` separada.

## `check`

**Propósito:** detectar y opcionalmente ejecutar formatters, linters y tests del
proyecto.

**Entradas:** `--list` (informe por defecto), `--run`, `--json`.

**Salidas:** comandos detectados con disponibilidad, resultados de ejecución
opcionales y estado de salida.

**Garantías:**
- La detección cubre Cargo, scripts de Node, Ruff/pytest, Make, Go, Just, Task,
  Gradle, Maven y builds CMake configurados.
- Solo se ejecutan comandos detectados; no se instala nada.
- La salida está acotada; los comandos corren desde la raíz del proyecto.
- `--run` sale con `2` si algún comando falla.

**Modos de fallo:** los programas ausentes se reportan como no disponibles; un
comando fallido incluye su stderr en el informe.

## `tree`

**Propósito:** mostrar un árbol de directorios del proyecto actual o de una
ruta indicada.

**Entradas:** ruta de directorio opcional (por defecto: `cwd` del
`LayerRequest`), `--limit` (por defecto 500, máximo 1000), `--hidden`/`-a`,
`--dirs-only`/`-d`, `--size`, `--metadata`, `--stats`,
`--glyphs`/`--no-glyphs`/`--ascii`, `--json`.

**Salidas:** árbol de texto con conectores Unicode o ASCII, tamaños opcionales
de archivo y de directorio recursivos, bloques de metadatos/estadísticas y
errores, u objeto JSON con `path`, `entries`, `truncated`, `tree`, `errors` y
`metadata`/`stats` opcionales.

**Garantías:**
- Toda la ruta se recorre recursivamente sin flag de profundidad, acotada por
  `--limit` y el límite interno de seguridad; las entradas se ordenan por
  nombre.
- Las entradas ocultas se omiten salvo con `--hidden`; los directorios pesados
  del proyecto se omiten siempre; los enlaces simbólicos se muestran sin
  seguirse.
- El escaneo, los metadatos, las estadísticas, el modelo del árbol y el
  renderizado de texto se delegan al crate externo `dirrs` (`scan`, `Tree`,
  `Entry`, `Metadata`, `Stats`, `render_text`); los metadatos y estadísticas
  se devuelven como datos desde la librería.
- Los errores no fatales de recorrido de `dirrs::Tree::errors` se exponen en
  JSON y en un bloque de texto `errors:`.
- Solo lectura y offline; los escaneos realizan únicamente lecturas acotadas.

**Modos de fallo:** rutas ausentes o que no son directorio, raíces ilegibles,
`--limit` inválido y flags desconocidos salen con `2`.

## Límites

- La inspección de Git está en la capa `git` separada, no en `dev`.
- El inventario de seguridad, hashing, firma y metadatos de archivos están en
  la capa `security`.
- `dev` puede apuntar a archivos pero no debe exponer secretos, hashear ni firmar
  artefactos.
