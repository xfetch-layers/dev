# Contratos de features de dev

La capa `dev` es un crate feature-first con seis slices verticales bajo
`src/features/`. Cada feature implementa el trait interno `Feature` (`name`,
`summary`, `run`, `describe`) y expone un `static FEATURE`; el runner de
`layer.rs` maneja el protocolo y delega.

Esta página define lo que promete cada feature. La sintaxis detallada y la
morfología completa de comandos están en [Uso](02-uso.md) y en las referencias
de features bajo [features/](features/) ([project](features/project.md),
[tools](features/tools.md), [review](features/review.md),
[release](features/release.md), [summary](features/summary.md),
[check](features/check.md)); el layout de módulos está en
[Estructura de la capa](estructura.md).

## Contrato común

Cada feature:

- acepta `-h`/`--help` e imprime su propia ayuda;
- acepta `--json` cuando produce datos estructurados;
- imprime resultados en stdout y diagnósticos en stderr;
- resuelve rutas relativas contra el directorio de trabajo del `LayerRequest`;
- devuelve código de salida `2` para entrada inválida o fallos de validación;
- hace solo lecturas acotadas y salida de subprocesos acotada;
- no escribe archivos del proyecto, no instala herramientas, no usa red y no lee
  secretos.

## `project`

**Propósito:** reportar datos del proyecto actual sin modificarlo.

**Comandos:** `detect` (por defecto), `doctor`, `readme`, `license`,
`editorconfig`, `structure`, `gitignore`, `todo`, `scripts`, `languages`, `frameworks`, `size`, `container`,
`workspace`, `deps`, `ci`.

**Entradas:** el directorio del proyecto (`cwd` del request), más `--limit` para
`size` (por defecto 15) y `--json` en todos.

**Salidas:** comprobaciones legibles o un objeto JSON por comando. `doctor`
agrega las comprobaciones individuales.

**Garantías:**
- La detección se basa en archivos marcadores como `Cargo.toml`,
  `package.json`, `pyproject.toml`, `go.mod`, `CMakeLists.txt` y lockfiles.
- Las lecturas omiten directorios pesados o generados y están acotadas.
- No se ejecuta ninguna herramienta del proyecto ni se escribe ningún archivo.

**Modos de fallo:** la ausencia de marcadores produce un informe mínimo, no un
crash; límites inválidos son errores de uso; `size` y `todo` no recorren árboles
sin límite.

## `tools`

**Propósito:** reportar herramientas instaladas, datos del entorno y pins de
toolchain.

**Comandos:** `versions`/`list` (por defecto), `env`, `toolchain`.

**Entradas:** el entorno actual y PATH; `--json` para salida estructurada.

**Salidas:** una línea por herramienta o un objeto indexado por nombre; `env`
imprime OS, shell, terminal, CI, locale y PATH; `toolchain` imprime la
comparación entre pins e instalación.

**Garantías:**
- Las herramientas ausentes no hacen fallar el comando; JSON usa `null`.
- Las variables de entorno que parecen secretos nunca se imprimen.
- Las versiones salen del comando de versión de cada herramienta.
- No se instala nada ni se usa red.

**Modos de fallo:** un comando de versión roto degrada a `not found`/`null` en
lugar de abortar el informe.

## `review`

**Propósito:** validar documentos y scripts del proyecto.

**Comandos:** `doc`, `links`, `shell`, `changelog`, `toc`, `schema check`.

**Entradas:** una o más rutas, `--format` y `--line` para `doc`, `--shell`
para `shell`, `--check` para `toc`, `--schema` para `schema check` y `--json`.

**Salidas:** un resultado de texto o un informe JSON con `path`, `format`,
`valid` y `errors`; `doc --line` agrega contexto de líneas y `diagnostics` en
JSON.

**Garantías:**
- Los archivos están limitados a 4 MiB y deben ser UTF-8 válido.
- Las comprobaciones Markdown son estructurales (fences, espaciado ATX,
  caracteres de control), no un lint completo de CommonMark.
- `shell` ejecuta el intérprete elegido solo con `-n`.
- `links` extrae enlaces de Markdown, HTML, CSS, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, documentos
  estructurados JSON/YAML e iCalendar, ignora URLs externas y resuelve rutas
  relativas y anclas, incluidas las de archivos destino cuyo formato las
  define.
- `doc --all`, `links --all` y `all`/`--all` prefijan cada línea de resultado
  con la ruta del documento; `all` combina validación de documentos y enlaces.
- `schema check` soporta el subconjunto documentado de JSON Schema con un
  documento JSON estricto y un schema JSON o YAML.
- Los chequeos puros de texto (validadores de formato y diagnósticos
  estructurados, helpers de enlaces y encabezados, validación de instancias JSON
  Schema, validación de changelog y validación de EditorConfig) vienen del crate
  `reviewers`; la capa posee el parseo de argumentos, lecturas acotadas,
  resolución de rutas y renderizado de salida.
- No se modifica nada ni se usa red.

**Modos de fallo:** los documentos inválidos salen con `2` e incluyen errores con
línea en el informe JSON. Un intérprete ausente para `shell` se reporta como
error.

## `release`

**Propósito:** verificar que el release está listo y que las versiones son
consistentes.

**Comandos:** `check` (por defecto), `semver [version]`.

**Entradas:** `Cargo.toml`, `xfetch-layer.json`, `index.json`, `CHANGELOG.md`.

**Salidas:** resultado de check o JSON; `semver` valida una versión o todas las
de los manifiestos.

**Garantías:**
- Versiones desalineadas o manifiestos ausentes hacen fallar el check.
- Una entrada de changelog ausente es una advertencia.
- No se crea tag, commit ni publicación.
- Las comprobaciones de limpieza y tag de Git pertenecen a la capa `git`
  (`xfetch git release <version>`).

**Modos de fallo:** versiones semver inválidas salen con `2`; versiones
desalineadas o ausentes devuelven un check fallido con los motivos.

## `summary`

**Propósito:** resumen de proyecto y herramientas en una sola llamada.

**Entradas:** el directorio del proyecto y el entorno local.

**Salidas:** líneas legibles o un objeto JSON con `project` y `tools`.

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
- La detección cubre Cargo, scripts de Node, Ruff/pytest y Make.
- Solo se ejecutan comandos detectados; no se instala nada.
- La salida está acotada; los comandos corren desde la raíz del proyecto.
- `--run` sale con `2` si algún comando falla.

**Modos de fallo:** los programas ausentes se reportan como no disponibles; un
comando fallido incluye su stderr en el informe.

## Límites

- La inspección de Git está en la capa `git` separada, no en `dev`.
- El inventario de seguridad, hashing, firma y metadatos de archivos están en
  la capa `security`.
- `dev` puede apuntar a archivos pero no debe leer secretos, hashear ni firmar
  artefactos.
