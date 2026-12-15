# feature review

[English](../../en/features/review.md)

Valida documentos, enlaces Markdown, scripts shell, changelogs, tablas de
contenido y JSON contra un subconjunto de JSON Schema. Solo lectura y offline.

## Morfología de comandos

```text
xfetch dev review doc <ruta> [--format auto|json|jsonc|toml|markdown] [--json]
xfetch dev review links <ruta> [--json]
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--json]
xfetch dev review changelog [ruta] [--json]
xfetch dev review toc <ruta> [--check] [--json]
xfetch dev review schema check <doc> --schema <archivo> [--json]
```

`xfetch dev review --help` (o `-h`, `help`) muestra la ayuda de la feature.
Ejecutar `xfetch dev review` sin comando es un error de uso. Todos los
subcomandos aceptan `-h`/`--help`, soportan `--json` y salen con código `2` ante
fallos de validación.

Comportamiento común:

- `doc`, `links`, `changelog` y `toc` aceptan una ruta; `shell` acepta una o
  más rutas; `schema` acepta un documento más un archivo de schema.
- Las rutas relativas se resuelven contra el directorio de trabajo del
  `LayerRequest`.
- Los archivos están limitados a 4 MiB salvo que un comando documente un límite
  menor y deben ser UTF-8 válido.
- Los resultados de texto van a stdout. Los errores de argumentos y acceso a
  archivos se devuelven como errores (salida `2`, diagnóstico por stderr); los
  informes de validación se escriben en stdout y salen con `2` si son inválidos.
- No se modifica nada ni se usa la red. Solo `review shell` ejecuta un programa
  externo y solo con `-n` (comprobación de sintaxis).

## `review doc`

```text
xfetch dev review doc <ruta> [--format auto|json|jsonc|toml|markdown] [--json]
```

Valida un documento. `--format` acepta `auto`, `json`, `jsonc`, `toml`,
`markdown` o `md`; se soportan tanto `--format <valor>` como
`--format=<valor>`. Si se omite o es `auto`, el formato se infiere por la
extensión:

| Extensión | Formato |
| --- | --- |
| `.json` | `json` |
| `.jsonc` | `jsonc` |
| `.toml` | `toml` |
| `.md`, `.markdown` | `markdown` |

Una extensión desconocida con `auto` es un error. La ruta debe existir, ser un
archivo y tener como máximo 4 MiB. Un UTF-8 inválido se informa como error de
validación, no de acceso. Rutas posicionales extra, ruta faltante o formato no
soportado salen con `2`.

Comprobaciones por formato:

- `json`: parseo JSON estricto (`serde_json`).
- `jsonc`: elimina comentarios (`json_comments`) y luego parsea como JSON
  estricto.
- `toml`: parseo TOML.
- `markdown`: comprobación estructural solamente, no un linter CommonMark:
  - los bloques de código abiertos con tres o más backticks o tildes deben
    cerrarse con un fence del mismo carácter y longitud al menos igual; un
    fence sin cerrar se reporta en su línea de apertura;
  - los encabezados ATX en la columna 0 necesitan un espacio o tabulador
    después de los `#` (salvo vacío) y como máximo seis `#`;
  - se rechazan caracteres de control distintos de tabulador.

Salida de texto: `ok: <ruta> (<formato>)` o `invalid: <ruta> (<formato>)`
seguido de líneas `- <error>`.

Informe JSON:

```json
{
  "path": "README.md",
  "format": "markdown",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

Los errores de parsers JSON/TOML llevan el prefijo `JSON:` o `TOML:`. El código
de salida es `0` cuando `valid` es true y `2` en caso contrario.

## `review links`

```text
xfetch dev review links <ruta> [--json]
```

Comprueba enlaces Markdown relativos y anclas de encabezado. `<ruta>` puede ser
un archivo Markdown o un directorio; los directorios se recorren hasta 500
archivos Markdown (`.md`, `.markdown`), profundidad 12, omitiendo `.git`,
`target`, `node_modules` y `vendor`. No encontrar archivos Markdown es un error.
Cada archivo se lee hasta 4 MiB.

Comportamiento:

- Los bloques de código con fence (líneas que empiezan con ` ``` `) se ignoran.
- Los enlaces se extraen de definiciones de referencia (`[label]: target`) y de
  enlaces inline (corchete de cierre seguido de `(` y el destino), incluidos
  destinos entre ángulos envueltos en `<` y `>`.
- Los destinos externos se ignoran: `http://`, `https://`, `mailto:`, `tel:`,
  `ftp:`, `//`, `data:`.
- Las cadenas de consulta y los fragmentos `#anchor` se separan del destino.
- Un `#anchor` del mismo archivo debe coincidir con un slug de encabezado. Los
  slugs son alfanuméricos ASCII en minúscula; espacios, `-` y `_` se colapsan a
  `-`; otros caracteres se descartan; los encabezados repetidos llevan sufijos
  `-1`, `-2`, ...
- Un destino de ruta relativa debe existir en disco; los enlaces a otro archivo
  no verifican anclas.
- Se cuentan como máximo 5000 enlaces.

Salida de texto: `ok: N link(s) in M file(s)`, o `N broken link(s) of T in M
file(s)` seguido de líneas `file:line link (reason)`.

Informe JSON:

```json
{
  "files": 3,
  "links": 42,
  "broken": [
    {
      "file": "docs/guide.md",
      "line": 7,
      "link": "missing.md",
      "reason": "missing file"
    }
  ]
}
```

`reason` es `missing file` o `missing anchor`. El código de salida es `0`
cuando no hay enlaces rotos y `2` en caso contrario.

## `review shell`

```text
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--json]
```

Comprueba sintaxis de scripts shell con `<shell> -n`. Se requiere una o más
rutas; cada una puede ser archivo o directorio. `--shell` usa `bash` por
defecto, también acepta `sh` y `zsh`, y soporta `--shell <valor>` y
`--shell=<valor>`. El intérprete debe existir en `PATH`; un intérprete no
soportado o ausente es un error.

Archivos recogidos:

- archivos con extensión `.sh`, `.bash` o `.zsh`;
- archivos de hasta 64 KiB cuya primera línea empieza con `#!` y contiene `sh`;
- los directorios se recorren recursivamente omitiendo `.git`, `target`,
  `node_modules` y `vendor`;
- se comprueban como máximo 200 archivos entre todas las rutas.

Si no se encuentran scripts shell, el comando da error. Cada archivo se pasa a
`<shell> -n <archivo>`; no se ejecuta nada. La salida capturada se acota a
96 KiB.

Salida de texto: `ok: N script(s)`, o `invalid: X of N script(s)` seguido de la
ruta y stderr de cada archivo fallido.

Informe JSON:

```json
{
  "files": 2,
  "invalid": 1,
  "results": [
    {
      "path": "/path/to/script.sh",
      "valid": false,
      "error": "script.sh: line 3: syntax error"
    }
  ]
}
```

`error` es `null` cuando es válido. El código de salida es `0` cuando `invalid`
es cero y `2` en caso contrario (incluidos errores de argumentos o intérprete).

## `review changelog`

```text
xfetch dev review changelog [ruta] [--json]
```

Valida un archivo Keep a Changelog. La ruta por defecto es `CHANGELOG.md`; el
archivo se lee hasta 256 KiB y los bloques de código con fence se ignoran.

Reglas:

- Se requiere un título de primer nivel `# ...` (que empiece con `# `).
- Los encabezados de versión `## ` se parsean como `[version]` o como el primer
  token separado por espacios; una versión entre corchetes puede ir seguida de
  una fecha entre paréntesis.
- `Unreleased` (sin distinguir mayúsculas) no necesita fecha.
- Otras versiones necesitan una fecha `YYYY-MM-DD` con mes 1–12, día 1–31 y año
  >= 1970.
- Las secciones de cambios `### ` deben ser `Added`, `Changed`, `Deprecated`,
  `Removed`, `Fixed` o `Security` (sin distinguir mayúsculas; se permite texto
  después de ` - `).
- Título faltante, encabezados de versión vacíos, fechas faltantes o inválidas
  y secciones desconocidas son errores.

Salida de texto: `ok: <ruta> (N version(s))`, o `invalid: <ruta>` seguido de
líneas `- <error>`.

Informe JSON:

```json
{
  "path": "/path/to/CHANGELOG.md",
  "valid": true,
  "versions": [
    { "version": "Unreleased", "date": null },
    { "version": "0.2.0", "date": "2026-12-15" }
  ],
  "errors": []
}
```

El código de salida es `0` cuando es válido y `2` en caso contrario.

## `review toc`

```text
xfetch dev review toc <ruta> [--check] [--json]
```

Imprime una tabla de contenido de un archivo Markdown o, con `--check`, verifica
enlaces de ancla del mismo archivo. El archivo se lee hasta 4 MiB.

Los encabezados son líneas que empiezan con uno a seis `#` (fuera de bloques de
código con fence) seguidos de un título no vacío. Los slugs usan el mismo
algoritmo que `review links`: alfanuméricos ASCII en minúscula, espacios/`-`/`_`
colapsados a `-`, encabezados repetidos con sufijos `-1`, `-2`, ...

Sin `--check` el comando renderiza viñetas Markdown con indentación de dos
espacios:

```text
- [Dev layer overview](#dev-layer-overview)
  - [Features](#features)
```

Salida JSON sin `--check`:

```json
{
  "path": "/path/to/README.md",
  "headings": [
    { "level": 1, "text": "Dev layer overview", "slug": "dev-layer-overview" }
  ],
  "toc": "- [Dev layer overview](#dev-layer-overview)"
}
```

Con `--check`, cada enlace de ancla del mismo archivo (`#...`) en el archivo sin
procesar se compara con los slugs de encabezados conocidos; las anclas
faltantes se listan en `missing_anchors`. Salida JSON con `--check`:

```json
{
  "path": "/path/to/README.md",
  "headings": 2,
  "missing_anchors": ["does-not-exist"]
}
```

Salida de texto con `--check`: `ok: N heading(s), all anchors resolve`, o
`N missing anchor(s)` seguido de líneas `- #anchor`. El código de salida es `0`
cuando todas las anclas resuelven y `2` en caso contrario (incluidos errores de
ruta faltante). Sin `--check`, el código de salida es `0`.

## `review schema check`

```text
xfetch dev review schema check <doc> --schema <archivo> [--json]
```

Valida un documento JSON contra un subconjunto de JSON Schema. La acción
literal `check` es obligatoria; `--schema` es obligatorio y acepta
`--schema <archivo>` o `--schema=<archivo>`. Se acepta exactamente una ruta de
documento. Ambos archivos se leen hasta 4 MiB, deben ser UTF-8 válido y se
parsean como JSON estricto; los errores de parseo o acceso se informan como
errores (salida `2`, stderr).

Palabras clave de schema soportadas:

- `type`: un nombre de tipo o un arreglo de nombres; nombres soportados:
  `object`, `array`, `string`, `number`, `integer`, `boolean`, `null` (nombres
  desconocidos coinciden con cualquier valor);
- `required`, `properties`, `additionalProperties: false` para objetos;
- `items` para arreglos;
- `enum`, `const` para cualquier valor;
- `minLength`, `maxLength` medidos en caracteres para strings;
- `minimum`, `maximum` para números.

Las rutas de error usan notación `$`, `$.key` y `$[index]`. Salida de texto:
`ok: <doc> matches <schema>`, o `invalid: <doc>` seguido de líneas `- <error>`.

Informe JSON:

```json
{
  "document": "/path/to/manifest.json",
  "schema": "/path/to/schema.json",
  "valid": false,
  "errors": ["$: missing required property 'version'"]
}
```

El código de salida es `0` cuando es válido y `2` en caso contrario.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [review en inglés](../../en/features/review.md)
