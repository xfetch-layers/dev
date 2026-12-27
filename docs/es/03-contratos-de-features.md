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
- realiza acceso de solo lectura al sistema de archivos, acota la salida de
  subprocesos y documenta cualquier límite por archivo o de salida;
- no escribe archivos del proyecto, no instala herramientas, no usa red y no
  imprime secretos (incluidos los valores de archivos `.env`).

## `project`

**Propósito:** reportar datos del proyecto actual sin modificarlo.

**Comandos:** `detect` (por defecto), `doctor`, `readme`, `license`,
`editorconfig`, `structure`, `gitignore`, `env`, `todo`, `scripts`, `languages`,
`frameworks`, `size`, `container`, `ports`, `workspace`, `deps`, `ci`.

**Entradas:** el directorio del proyecto (`cwd` del request), más `--limit` para
`scripts`, `languages`, `frameworks`, `todo` y `size` (ilimitado por defecto) y
`--json` en todos.

**Salidas:** comprobaciones legibles o un objeto JSON por comando. `doctor`
agrega las comprobaciones individuales.

**Garantías:**
- La detección se basa en archivos marcadores como `Cargo.toml`,
  `package.json`, `pyproject.toml`, `go.mod`, `CMakeLists.txt` y lockfiles.
- Las lecturas omiten directorios pesados o generados; los recorridos de
  proyecto no tienen tope de archivos ni de profundidad, y `scripts`,
  `languages`, `frameworks`, `todo` y `size` usan `--limit` solo para limitar
  la salida listada.
- `ports` lista argumentos `EXPOSE` de Dockerfiles raíz (`Dockerfile*` /
  `*.Dockerfile`) y entradas `ports:` de archivos Compose raíz (strings cortas
  y valores `target:` de formato largo), en orden de escaneo; los archivos de
  contenedor malformados o ilegibles se omiten.
- `workspace` descubre workspaces Cargo (`Cargo.toml` `[workspace].members`),
  Node (`package.json` `workspaces`), Go (`go.work` `use`) y Python
  (uv/Poetry `pyproject.toml`), informa miembros ordenados con `path`
  relativo, `name`, `version` y `ecosystem`, y fusiona versiones duplicadas de
  dependencias de manifiestos de miembro con duplicados de `Cargo.lock` raíz
  por `(ecosystem, nombre)`. Se admiten rutas exactas y patrones `prefijo/*`;
  los manifiestos de miembro ilegibles se omiten.
- `env` compara solo nombres de variables entre `.env`, `.env.example` y
  `.env.sample` (máximo 256 KiB por archivo) y nunca incluye valores en la
  salida.
- No se ejecuta ninguna herramienta del proyecto ni se escribe ningún archivo.

**Modos de fallo:** la ausencia de marcadores produce un informe mínimo, no un
crash; límites u opciones inválidos son errores de uso; manifiestos raíz
`Cargo.toml`, `package.json` o `pyproject.toml` malformados hacen que
`workspace` salga con `2` (la ausencia de workspace devuelve
`is_workspace: false` con salida `0`); los recorridos de proyecto son
ilimitados por defecto y `--limit` limita la salida listada.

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
`links`/`imports`/`lines`/`doc`, `--language`, `--total`, `--by-dir`/`--folders`,
`--summary` y `--metric` para `lines`, `--limit` para `doc`, `links`,
`hygiene`, `imports`, `lines` y `shell` (ilimitado por defecto), y `--json`.

**Salidas:** un resultado de texto o un informe JSON con `path`, `format`,
`valid` y `errors`; `doc --line` agrega contexto de líneas y `diagnostics` en
JSON; los totales y entradas de archivo/directorio de `lines` en JSON siempre
incluyen `lines` y `code_comments`, y `--by-dir` reemplaza `files` por
`directories`.

**Garantías:**
- Las lecturas de archivo son texto UTF-8; la mayoría de los comandos limita
  cada archivo a 4 MiB (hay límites documentados menores donde se indica),
  mientras `lines` cuenta cualquier archivo UTF-8 legible no binario sin
  importar su tamaño.
- `doc` valida árboles de directorio sin tope de archivos ni de profundidad y
  limita los documentos validados con `--limit`; el modo de archivo único ignora
  `--limit`; cada documento se limita a 4 MiB.
- Las comprobaciones Markdown son estructurales (fences, espaciado ATX,
  caracteres de control), no un lint completo de CommonMark.
- `shell` ejecuta el intérprete elegido solo con `-n`, o `shellcheck` si se usa
  `--shellcheck`; `--limit` limita los scripts comprobados y los archivos sin
  extensión de shell se inspeccionan por shebang solo hasta 64 KiB.
- `lines` acepta un archivo, un directorio o `--all`; cuenta todos los archivos
  UTF-8 legibles no binarios sin importar su tamaño (sin presupuesto de lectura
  por archivo ni total), imprime un bloque por archivo con nombre y extensión
  como encabezado, o por directorio inmediato con `--by-dir`/`--folders` (cada
  directorio incluye `files: N`), y delega la clasificación de líneas en
  `reviewers::count`. Los archivos de texto desconocidos se cuentan sin
  sintaxis de comentario. `--language` filtra por clave de lenguaje detectada,
  `--total` agrega totales a los bloques de archivo o directorio con la métrica
  de texto elegida, `--metric` selecciona `code`, `code-comments` (alias
  `code+comments`, `code_comments`), `blank` o `all` (alias `lines`), y
  `--summary` imprime solo totales agregados en texto y omite los arreglos de
  archivos/directorios en JSON. `--limit` limita los bloques de archivo o
  directorio listados mientras los totales cubren todos los archivos contados
  (summary ignora el límite para los totales). Los recorridos de directorio no
  tienen tope de archivos ni de profundidad.
- `imports` recorre archivos JavaScript/TypeScript con un recorrido de directorio
  sin tope, limita cada archivo a 4 MiB, comprueba que los especificadores
  relativos y absolutos tengan destino y reporta paquetes bare, URLs y alias
  como externos. La extracción y resolución se delegan en `reviewers::imports`;
  `--limit` limita los archivos comprobados y no hay tope de cantidad de
  imports.
- `manifest` valida la estructura y versiones semver de `Cargo.toml` /
  `package.json` sin ejecutar gestores de paquetes.
- `links` extrae enlaces de Markdown, HTML, CSS, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, documentos
  estructurados JSON/YAML e iCalendar, ignora URLs externas y resuelve rutas
  relativas y anclas, incluidas las de archivos destino cuyo formato las
  define. Los recorridos de directorio no tienen tope de archivos ni de
  profundidad; `--limit` limita los archivos comprobados y no hay tope de
  cantidad de enlaces.
- `hygiene` (alias `file-hygiene`) escanea archivos de texto con el mismo
  recorrido de directorio sin tope y lectura de 4 MiB por archivo que
  `links`/`imports` (`--limit` limita los archivos comprobados en modo de
  directorio) y delega en `reviewers::hygiene` (`check_file` y `check_files`)
  los chequeos de BOM, CRLF, espacios/tabulaciones finales, falta de salto de
  línea final y líneas mayores que `--max-line` (por defecto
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
  del crate `reviewers`; la capa posee el parseo de argumentos, lecturas de
  archivos, resolución de rutas y renderizado de salida.
- No se modifica nada ni se usa red.

**Modos de fallo:** los documentos inválidos y los enlaces/imports rotos salen
con `2`; los errores de documento incluyen errores con línea en el informe JSON;
opciones inválidas de `lines` (`--metric` desconocido, valor faltante de
métrica/límite/lenguaje, `--limit` inválido) salen con `2`. Un intérprete
ausente para `shell` se reporta como error.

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
`LayerRequest`), `--all`/`--unlimited`, `--limit` (ilimitado por defecto),
`--max-files`, `--max-depth` (ilimitado por defecto), `--hidden`/`-a`,
`--dirs-only`/`-d`, `--no-ignore`, `--follow-symlinks`, `--size`, `--metadata`,
`--stats`, `--details`/`-l`/`--info`, `--ext`/`--extension`, `--exclude-ext`,
`--include`, `--exclude`, `--min-size`, `--max-size`, `--sort
name|size|modified`, `--dirs-first`, `--root-label`, `--no-root`,
`--size-format human|bytes`, `--icons`, `--glyphs`/`--no-glyphs`/`--ascii`, y
`--json` o `--jsonl` (alias `--ndjson`; `--json` y `--jsonl` son mutuamente
excluyentes). Las opciones con valor también aceptan `--flag=valor`.

**Salidas:** árbol de texto con conectores Unicode o ASCII, iconos opcionales,
línea de raíz personalizada u omitida, tamaños de archivo y de directorio
recursivos (humanos o bytes crudos), sufijo opcional en línea de `--details`
(`kind, size, modified-UTC, rw|ro`), bloques de metadatos/estadísticas y
errores; un objeto JSON con `path`, `entries`, `truncated`, `truncated_by`,
`tree`, `errors` y `metadata`/`stats` opcionales; o líneas JSONL con un objeto
`"record":"entry"` por entrada (`name`, `path`, `kind`, `depth` y `size`,
`metadata`, `target`, `glyph` y `language` opcionales) seguidas de un objeto
`"record":"summary"` (`path`, `entries`, `truncated`, `truncated_by`, `errors`
y `stats` y `metadata` de raíz opcionales). Las entradas JSON incluyen `size`,
`metadata` y `target` cuando corresponde, y `glyph` más `language` opcional
cuando los iconos están activos. Las líneas de entrada JSONL llevan los mismos
campos opcionales más `depth`.

**Garantías:**
- El recorrido por defecto no tiene tope de archivos ni de profundidad.
  `--limit` (entradas), `--max-files` (archivos regulares/seguidos) y
  `--max-depth` (profundidad de entradas con las de nivel superior en
  profundidad 1) son topes explícitos opt-in. Las entradas se ordenan por
  `name` (por defecto), `size` (descendente) o `modified` (más recientes
  primero), con opción de agrupar directorios primero.
- `--all` incluye entradas ocultas, desactiva la lista de directorios pesados,
  activa conectores Unicode e iconos, y emite la salida de texto en streaming
  mediante `dirrs::visit` cuando no se indica `--json`, `--jsonl` ni `--size`
  (`--details` funciona en la ruta de streaming). Los límites son ilimitados
  por defecto; un `--limit`/`--max-files`/`--max-depth` explícito se respeta.
  `--json` y `--size` usan el modelo de árbol completo.
- `--details` (alias `-l`, `--info`) agrega un sufijo en línea
  `  (kind, size, modified-UTC, rw|ro)` después de cualquier destino de enlace
  en texto, recolecta metadatos de entradas y raíz para que JSON/JSONL incluyan
  objetos `metadata`, y no imprime el bloque de texto `metadata:` salvo que
  también se indique `--metadata`. No activa `--size`: con `--size`, los tamaños
  en línea usan `Entry.size` (totales recursivos de directorios y tamaños de
  archivo); si no, usan `Metadata.len` (longitud de metadatos de la plataforma
  para directorios, tamaño en bytes para archivos, metadatos del enlace cuando no
  se sigue). Funciona con y sin `--all`; `--all --details` sin `--json`, `--jsonl`
  ni `--size` sigue emitiendo texto en streaming mediante `dirrs::visit`.
- `--jsonl` (alias `--ndjson`) escribe un objeto JSON compacto por línea:
  registros `entry` (con `path` relativa a la raíz y `depth` `1` en el nivel
  superior) seguidos de un registro `summary`. `--jsonl` es mutuamente excluyente
  con `--json` (error de uso, salida `2`). Con `--all` y sin `--size`, JSONL emite
  en streaming mediante `dirrs::visit`; con `--size` (incluido `--all --size
  --jsonl`), usa el árbol completo de `dirrs::scan` para que los totales
  recursivos de directorios aparezcan en el `size` de la entrada; sin `--all`,
  emite en streaming salvo que se indique `--size`. Filtrado, orden, límites,
  manejo/ciclos de enlaces, directorios omitidos, errores y códigos de salida se
  comparten con la ruta normal de tree; el recorrido es ilimitado por defecto y
  los límites explícitos se respetan, mientras `--all` sigue desactivando la
  lista de directorios pesados.
- `--root-label`, `--no-root`, `--size-format` y el estilo de conectores afectan
  solo a la salida de texto; los tamaños y longitudes de metadatos JSON/JSONL son
  bytes crudos y los valores son estructurados (`kind`, timestamps).
  `--no-glyphs`/`--ascii` desactiva los iconos, así que JSON/JSONL incluyen
  `glyph`/`language` solo cuando los iconos están activos.
- Las entradas ocultas se omiten salvo con `--hidden` o `--all`; la lista de
  directorios pesados se aplica salvo con `--no-ignore` o `--all`.
- Los enlaces simbólicos se muestran como `name -> target` sin seguirse por
  defecto; `--follow-symlinks` clasifica los enlaces por destino e informa
  ciclos de directorios en `errors`.
- Los filtros de extensión no distinguen mayúsculas/minúsculas y aceptan punto
  inicial opcional; `--include` coincide con nombres que no son directorios
  (`*`, `?`) y `--exclude` poda directorios coincidentes; los filtros de tamaño
  se aplican a archivos regulares/seguidos con sufijos de bytes o binarios
  K/M/G/T.
- El escaneo, las visitas en streaming, los metadatos, las estadísticas, el
  modelo del árbol y el renderizado de texto base se delegan al crate externo
  `dirrs` (`scan`, `visit`, `Tree`, `Entry`, `Metadata`, `Stats`,
  `render_text_with`, `format_size`); la capa posee el parseo CLI, la resolución
  de rutas, el mapeo de filtros/opciones, la búsqueda de iconos mediante el
  helper de lenguajes del proyecto, la presentación de texto en
  streaming/con iconos/con detalles y el renderizado JSON/JSONL. `reviewers`
  sigue siendo una librería de texto pura en memoria sin acceso al sistema de
  archivos y no cambia; los metadatos del sistema de archivos y el escaneo
  quedan en `dirrs`.
- Después del árbol y del marcador de truncado opcional, los bloques `--stats`,
  `--metadata` y `errors:` se agregan en ese orden; la ruta de streaming
  recolecta líneas de metadatos y estadísticas/errores resumidos para los mismos
  bloques.
- Los errores no fatales de recorrido del escaneo/streaming de `dirrs` se exponen
  en JSON (incluidos los motivos de `truncated_by`: `entries`, `files`, `depth` o
  `null`) y en un bloque de texto `errors:`.
- Solo lectura y offline; los escaneos realizan únicamente lecturas del sistema
  de archivos.

**Modos de fallo:** raíces ausentes, que no son directorio o ilegibles, flags
desconocidos, valores faltantes, valores inválidos de
`--limit`/`--max-files`/`--max-depth`/`--sort`/`--size-format`/tamaño,
`--min-size` mayor que `--max-size`, combinar `--json` con `--jsonl` y dos rutas
salen con `2`.

## Límites

- La inspección de Git está en la capa `git` separada, no en `dev`.
- El inventario de seguridad, hashing, firma y metadatos de archivos están en
  la capa `security`.
- `dev` puede apuntar a archivos pero no debe exponer secretos, hashear ni firmar
  artefactos.
