# feature review

[English](../../en/features/review.md)

Valida documentos, contratos de API y schema, enlaces entre archivos, higiene
de archivos de texto plano, imports relativos de JavaScript/TypeScript, scripts
shell, changelogs, tablas de contenido y JSON contra un subconjunto de JSON
Schema. Solo lectura y offline.

## Morfología de comandos

```text
xfetch dev review doc <ruta> [--all] [--format auto|<formato>] [--limit N] [--json] [--line]
xfetch dev review links <ruta> [--all] [--limit N] [--json]
xfetch dev review hygiene <ruta> [--max-line N] [--limit N] [--json]
xfetch dev review file-hygiene <ruta> [--max-line N] [--limit N] [--json]
xfetch dev review imports <ruta> [--all] [--limit N] [--json]
xfetch dev review lines <ruta> [--language <lista>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <lista>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
xfetch dev review manifest [ruta] [--json]
xfetch dev review all <ruta> [--json] [--line]
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--shellcheck] [--limit N] [--json]
xfetch dev review changelog [ruta] [--json]
xfetch dev review toc <ruta> [--check] [--json]
xfetch dev review schema check <doc> --schema <archivo> [--json]
```

`xfetch dev review --help` (o `-h`, `help`) muestra la ayuda de la feature.
Ejecutar `xfetch dev review` sin comando es un error de uso. Todos los
subcomandos aceptan `-h`/`--help`, soportan `--json` y salen con código `2` ante
fallos de validación.

Comportamiento común:

- `doc`, `links`, `hygiene` (alias `file-hygiene`), `imports`, `lines`,
  `manifest`, `all`, `changelog` y `toc` aceptan una ruta; `shell` acepta una o
  más rutas; `schema` acepta un documento más un archivo de schema.
  `lines` acepta un archivo o directorio, o `--all` para recorrer el directorio
  actual.
- Las rutas relativas se resuelven contra el directorio de trabajo del
  `LayerRequest`.
- La mayoría de los comandos limita la lectura por archivo a 4 MiB (hay límites
  documentados menores donde se indica, como 256 KiB para `changelog`) y exige
  UTF-8 válido; `review lines` cuenta cualquier archivo UTF-8 legible no binario
  sin importar su tamaño.
- Los recorridos de directorio no tienen tope de archivos ni de profundidad.
  `--limit N` (o `--limit=N`) limita los archivos listados o comprobados por
  `doc` (modos de directorio), `links`, `hygiene`, `imports`, `lines` y
  `shell` (para `lines`, archivos o directorios listados); por defecto es
  ilimitado.
- Los resultados de texto van a stdout. Los errores de argumentos y acceso a
  archivos se devuelven como errores (salida `2`, diagnóstico por stderr); los
  informes de validación se escriben en stdout y salen con `2` si son inválidos.
- No se modifica nada ni se usa la red. Solo `review shell` ejecuta un programa
  externo: `<shell> -n` (comprobación de sintaxis) o `shellcheck` con
  `--shellcheck`.

## `review doc`

```text
xfetch dev review doc <ruta> [--all] [--format auto|<formato>] [--limit N] [--json] [--line]
```

Valida un documento, o todos los documentos que coincidan con el formato dentro
de un directorio. `--format` acepta `auto` o cualquiera de los formatos de la
tabla; se soportan tanto `--format <valor>` como `--format=<valor>`. Si se omite
o es `auto`, el formato se infiere por el nombre o la extensión (sin distinguir
mayúsculas):

`--line` agrega contexto de código fuente a los errores de validación: cada
error cuyo mensaje incluye un número de línea se muestra con las líneas
anterior, errónea y siguiente del archivo, marcando la línea errónea con `>`.
Con `--json`, `--line` agrega un arreglo `diagnostics` cuyas entradas contienen
`message`, `line`, `source` y `context` (`line` y `text` por línea de contexto).

| Extensiones / nombres | Formato |
| --- | --- |
| `.openapi`, `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` | `openapi` |
| `.asyncapi`, `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` | `asyncapi` |
| `.jsonschema`, `.schema`, `*.schema.json`, `*.schema.yaml`, `*.schema.yml` | `jsonschema` |
| `.json`, `.geojson`, `.webmanifest`, `.ipynb`, `.har`, `.avsc` | `json` |
| `.jsonc` | `jsonc` |
| `.json5` | `json5` |
| `.jsonl`, `.ndjson` | `jsonl` |
| `.toml`, `Cargo.lock` | `toml` |
| `.yaml`, `.yml` | `yaml` |
| `.md`, `.markdown`, `.mdown`, `.mkd`, `.mdx` | `md` |
| `.xml`, `.xhtml`, `.xsl`, `.xslt`, `.rss`, `.atom`, `.plist`, `.csproj`, `.vbproj`, `.fsproj`, `.props`, `.targets`, `.xaml`, `.xsd`, `.wsdl`, `.resx`, `.gpx`, `.kml`, `.xul`, `.xht` | `xml` |
| `.svg` | `svg` |
| `.ini`, `.cfg`, `.conf`, `.editorconfig`, `.desktop`, `.gitconfig`, `.npmrc` | `ini` |
| `.properties` | `properties` |
| `.env`, `.env.*`, `*.env` | `env` |
| `.csv` | `csv` |
| `.tsv`, `.tab` | `tsv` |
| `.hcl`, `.tf`, `.tfvars`, `.nomad` | `hcl` |
| `.kdl` | `kdl` |
| `.graphql`, `.gql` | `graphql` |
| `.sql`, `.ddl`, `.dml` | `sql` |
| `.proto` | `proto` |
| `.html`, `.htm`, `.shtml` | `html` |
| `.rst`, `.rest` | `rst` |
| `.adoc`, `.asciidoc` | `adoc` |
| `.org` | `org` |
| `.tex`, `.latex`, `.sty`, `.cls` | `tex` |
| `.typ` | `typ` |
| `.txt`, `.text`, `.log` | `text` |
| `.po`, `.pot` | `po` |
| `.bib`, `.bibtex` | `bib` |
| `.diff`, `.patch` | `diff` |
| `.srt` | `srt` |
| `.vtt` | `vtt` |
| `.ics`, `.ical`, `.ifb` | `ics` |
| `.css`, `.scss`, `.less` | `css` |
| `.dockerfile`, `.containerfile`, `Dockerfile`, `Containerfile` | `dockerfile` |
| `.ron` | `ron` |

Un archivo se valida con el formato inferido o explícito. Un directorio exige
`--all` o un `--format` explícito (no `auto`) y valida todos los archivos que
coincidan, recorriendo sin tope de archivos ni de profundidad y omitiendo
`.git`, `target`, `node_modules` y `vendor`. `--limit N` (o `--limit=N`) limita
los documentos validados en modos de directorio (`--all` o un `--format`
explícito); por defecto es ilimitado, y el modo de archivo único no se ve
afectado por `--limit`. Con `--all`, cada archivo se valida con su formato
inferido y cada resultado de texto empieza por la ruta del documento
(`ruta: ok (formato)` o `ruta: - error`); si también se indica `--format`, sirve
de filtro. En JSON, cada resultado incluye su `format`. Una extensión
desconocida con `auto`, un directorio sin coincidencias, rutas posicionales
extra, ruta faltante o formato no soportado salen con `2`. Cada documento se
limita a 4 MiB; un UTF-8 inválido se informa como error de validación, no de
acceso. Un BOM UTF-8 se ignora.

Comprobaciones por formato (los validadores vienen del crate externo `reviewers`, puro `std` sin dependencias externas):

- `openapi`: OpenAPI 3.x en JSON o YAML; comprueba `info`, `paths`,
  operaciones, parámetros de path, `operationId` duplicados, responses,
  `components.schemas` y resuelve punteros `$ref` internos.
- `asyncapi`: AsyncAPI 2.x/3.x en JSON o YAML; comprueba versiones, channels,
  parámetros de plantilla, operaciones, messages/payload schemas, components y
  resuelve punteros `$ref` internos.
- `jsonschema`: JSON Schema en JSON o YAML; comprobaciones estructurales y
  resolución de `$ref` internos.
- `json`: parseo JSON estricto con detección de claves duplicadas.
- `jsonc`: elimina comentarios (respetando strings) y luego parsea como JSON
  estricto.
- `json5`: parseo JSON5 (comentarios, comas finales, comillas simples, claves
  sin comillas, hexadecimal, `Infinity` y `NaN`).
- `jsonl`: un valor JSON estricto por línea no vacía.
- `toml`: tablas, array-of-tables, tablas inline, arrays, strings y detección
  de claves duplicadas.
- `yaml`: parsea todos los documentos del stream, incluidas mappings,
  sequences, colecciones flow, anclas y aliases, con detección de duplicados.
- `xml`: scanner XML bien formado con tags, atributos, comentarios, CDATA,
  processing instructions, DOCTYPE, entidades y una única raíz.
- `svg`: XML bien formado, raíz `<svg>`, IDs únicos y resolución de
  referencias internas `href="#id"` / `url(#id)`.
- `ini`: secciones, claves, delimitadores clave/valor, continuaciones y
  comillas.
- `properties`: rechaza claves vacías, continuación al final del archivo y
  claves duplicadas.
- `env`: líneas `KEY=VALUE`, `export ` opcional, nombres de variable válidos,
  valores con comillas simples/dobles balanceadas (una o varias líneas) y
  claves duplicadas.
- `csv` / `tsv`: campos entrecomillados estilo RFC 4180, comillas sin cerrar y
  cantidad de campos consistente entre registros.
- `hcl`: strings, heredocs, comentarios y delimitadores balanceados.
- `kdl`: strings, raw strings, comentarios, type annotations y nodos
  balanceados.
- `graphql`: parseo de query o schema con detección de campos/tipos/argumentos
  duplicados y fragments sin resolver.
- `sql`: parser consciente de tokens con comentarios, strings, paréntesis
  balanceados, balance de statements y comprobación de `SELECT`/`FROM`
  incompletos.
- `proto`: mensajes, enums, oneofs, services y extensions de proto2/proto3,
  nombres/números de campo duplicados y numeración de enums reservada.
- `html`: anidamiento de tags con elementos void/de cierre opcional,
  comentarios, declaraciones, atributos/IDs duplicados y referencias sin
  resolver `href="#id"`/`for`.
- `rst`: ancho del subrayado de títulos, labels duplicados y referencias
  internas sin resolver (`name_`, `:ref:`).
- `adoc`: balance de delimitadores de bloque (`----`, `....`, `====`, `****`,
  `____`, `++++`, `////`, `|===`; comentarios omitidos), anclas duplicadas y
  referencias cruzadas sin resolver (`<<id>>`, `xref:id[...]`).
- `org`: balance `#+BEGIN_*` / `#+END_*`, anclas duplicadas (`#+NAME:`,
  `:CUSTOM_ID:`, `<<target>>`) y enlaces `[[#id]]` sin resolver.
- `tex`: balance de llaves, emparejamiento `\begin{env}` / `\end{env}`, labels
  duplicados y referencias de la familia `\ref` sin resolver.
- `typ`: balance de delimitadores (`()`, `[]`, `{}`) ignorando strings y
  comentarios, anclas `<label>` duplicadas y referencias `@label` sin resolver.
- `md`: comprobación de salud estructural, no un linter CommonMark:
  - se exige un encabezado de nivel 1 (`# Título`);
  - los niveles de encabezado no pueden saltar más de un nivel y se reportan
    anclas de encabezado duplicadas;
  - los bloques de código abiertos con tres o más backticks o tildes deben
    cerrarse con un fence del mismo carácter y longitud al menos igual; un
    fence sin cerrar se reporta en su línea de apertura;
  - los spans de código inline abiertos con una secuencia de backticks deben
    cerrarse con una secuencia de la misma longitud (pueden ocupar varias
    líneas);
  - los marcadores de énfasis `*`/`**`, `_`/`__` y `~~` deben estar balanceados
    por párrafo; se ignoran los bullets de listas, los separadores temáticos y
    los guiones bajos intra-palabra;
  - el front matter YAML delimitado por `---` se omite;
  - los encabezados ATX en la columna 0 necesitan un espacio o tabulador
    después de los `#` (salvo vacío) y como máximo seis `#`;
  - las tablas con pipes necesitan fila delimitadora y cantidad de columnas
    consistente;
  - los enlaces de referencia y footnotes definidos deben resolver y las
    definiciones deben usarse;
  - se rechazan caracteres de control distintos de tabulador.
- `po`: entradas gettext (`msgctxt`, `msgid`, `msgid_plural`, `msgstr`,
  `msgstr[N]`), entradas duplicadas y consistencia de placeholders/plurales.
- `bib`: entradas BibTeX, claves únicas, valores balanceados y separadores de
  campos.
- `diff`: encabezados de hunk y conteos de líneas de unified diff.
- `srt` / `vtt`: tiempos de cues, orden y cabeceras/estructura requeridas.
- `ics`: envoltura `VCALENDAR`, emparejamiento `BEGIN`/`END`, `UID` único,
  fechas y propiedades requeridas del evento.
- `css`: comentarios, strings, bloques/paréntesis balanceados y declaraciones.
- `dockerfile`: instrucciones válidas, requisito de `FROM`, aliases de etapa,
  nombres de etapa duplicados y referencias `COPY --from`.
- `ron`: parseo estructural de structs, tuplas, listas, mapas, strings y
  comentarios anidados.
- `text`: rechaza caracteres de control distintos de tabulador.

Salida de texto para un archivo: `ok: <ruta> (md)` o `invalid: <ruta> (md)`
seguido de líneas `- <error>`. Con `--line`, cada error con número de línea
conocido se acompaña de las líneas anterior, errónea y siguiente:

```text
invalid: README.md (md)
- line 2: unclosed fenced code block
    1 | # Title
  > 2 | ```
    3 |
```

Salida para un directorio: `ok: N file(s) in <ruta> (md)` o
`invalid: X of N file(s) in <ruta> (md)` seguido de cada archivo inválido y
sus errores.

Informe JSON para un archivo:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

Informe JSON para un directorio:

```json
{
  "path": "docs",
  "format": "md",
  "valid": false,
  "files": 3,
  "invalid": 1,
  "results": [
    {
      "path": "docs/guide.md",
      "valid": false,
      "errors": ["missing level-1 heading (use '# Title')"]
    }
  ]
}
```

Cuando se combina `--line` con `--json`, cada informe incluye además un
arreglo `diagnostics` con entradas `message`, `line`, `source` y `context`.

Los errores de parseo de los validadores JSON y TOML llevan el prefijo `JSON:`
o `TOML:`. El código de salida es `0` cuando todos los archivos validados son
válidos y `2` en caso contrario.

## `review links`

```text
xfetch dev review links <ruta> [--all] [--limit N] [--json]
```

Comprueba enlaces relativos entre archivos y anclas. `<ruta>` puede ser un
archivo soportado o un directorio; los directorios se recorren sin tope de
archivos ni de profundidad, omitiendo `.git`, `target`, `node_modules` y
`vendor`. No encontrar archivos soportados es un error. `--limit N` (o
`--limit=N`) limita los archivos comprobados; por defecto es ilimitado. Cada
archivo se lee hasta 4 MiB.

Formatos soportados y enlaces extraídos:

- Markdown (`.md`, `.markdown`): definiciones de referencia (`[label]: target`)
  y enlaces inline (corchete de cierre seguido de `(` y el destino), incluidos
  destinos entre ángulos envueltos en `<` y títulos opcionales. Se ignoran el
  front matter, los bloques de código con fence y los code spans inline.
- HTML: atributos `href` y `src`, omitiendo comentarios, declaraciones y el
  contenido raw de `script`/`style`. Las anclas provienen de atributos `id` y de
  `name` en `<a>`.
- CSS (`.css`, `.scss`, `.less`): `url(...)` y `@import`, omitiendo comentarios
  y contenidos de cadenas; las referencias de solo fragmento `url(#...)` no se
  cuentan.
- SVG y XML: atributos `href`, `xlink:href` (cualquier `*:href` con namespace)
  y `src`. Las anclas provienen de atributos `id`.
- reStructuredText (`.rst`, `.rest`): hipervínculos embebidos
  (`` `texto <destino>`_ ``), directivas image/figure/include/literalinclude,
  destinos independientes (`.. _name: target`, `.. __: target`, `__ target`),
  referencias internas (`target_`, `` `target`_ ``, `:ref:`) y roles Sphinx
  `:doc:`/`:download:`. Las anclas provienen de etiquetas explícitas y slugs de
  encabezado.
- AsciiDoc (`.adoc`, `.asciidoc`): macros `link:`, `xref:`, `<<target>>`,
  `image::`, `image:` e `include::`. Las anclas provienen de `[[id]]`, `[#id]`,
  `anchor:id[]` e IDs de encabezado.
- Org (`.org`): enlaces `[[target]]` a archivos, URLs, custom IDs y titulares.
  Las anclas provienen de `#+NAME:`, `:CUSTOM_ID:`, `:ID:`, destinos de radio
  `<<target>>` y titulares.
- TeX (`.tex`, `.latex`, `.sty`, `.cls`): `\href`, `\url`, `\nolinkurl`,
  `\includegraphics`, `\input`, `\include`, `\lstinputlisting`,
  `\verbatiminput`, `\hyperref`, `\hyperlink` y referencias a etiquetas
  (`\ref`, `\eqref`, `\pageref`, `\autoref`, `\vref`, `\cref`, `\Cref`,
  `\nameref`). Las anclas provienen de `\label` y `\hypertarget`.
- Typst (`.typ`): `#link`, `#image`, `#include`, `#import` (se omiten imports
  de paquetes que empiezan con `@`), `#read`, `#bibliography`, `#ref(<label>)`
  y referencias `@label`. Las anclas provienen de `<label>`.
- BibTeX (`.bib`, `.bibtex`): campos `url` y `file`, y apariciones de
  `\url{...}` dentro de valores de campos.
- Protocol Buffers (`.proto`): rutas de `import`, `import public` e
  `import weak`.
- Documentos estructurados (OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5,
  JSON Lines y YAML): destinos `$ref` sin fragmento; las referencias `#...` del
  mismo archivo se ignoran aquí y las maneja `review doc`.
- iCalendar (`.ics`, `.ical`, `.ifb`): valores de propiedades `URL`, `SOURCE`,
  `ATTACH`, `IMAGE` y `CONFERENCE`.

Comportamiento:

- Los destinos externos se ignoran: `http://`, `https://`, `mailto:`, `tel:`,
  `ftp:`, `//`, `data:`, `javascript:` y `blob:`.
- Las cadenas de consulta y los fragmentos `#anchor` se separan del destino.
- Un `#anchor` del mismo archivo se valida contra las anclas de cada formato:
  slugs de encabezado Markdown, `id` y `<a name>` HTML, `id` SVG/XML,
  etiquetas/slugs de encabezado RST, anclas explícitas/IDs de encabezado
  AsciiDoc, nombres/custom IDs/IDs/destinos de radio/titulares Org,
  `\label`/`\hypertarget` TeX y `<label>` Typst. Los slugs Markdown son
  alfanuméricos ASCII en minúscula; espacios, `-` y `_` se colapsan a `-`;
  otros caracteres se descartan; los encabezados repetidos llevan sufijos
  `-1`, `-2`, ...
- Un destino de ruta relativa debe existir en disco. Si el destino existe,
  incluye un `#anchor` y su formato detectado define anclas (Markdown, HTML,
  SVG, XML, reStructuredText, AsciiDoc, Org, TeX o Typst), el ancla se valida
  contra las anclas del archivo destino; los destinos de otros formatos o
  ilegibles se tratan como existentes sin verificar anclas.
- Los enlaces no tienen tope por cantidad.
- Con `--all`, se muestran todos los enlaces extraídos, incluidos los válidos y
  externos, como `file:line target (status)`. El estado es `ok`, `external`,
  `missing file` o `missing anchor`.

Salida de texto: `ok: N link(s) in M file(s)`, o `N broken link(s) of T in M
file(s)` seguido de líneas `file:line link (reason)`. Con `--all`, se muestra
cada enlace como `file:line target (status)` y la ruta del documento siempre va
al principio.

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

`reason` es `missing file` o `missing anchor`. Con `--all`, el informe también
incluye `valid` y un arreglo `entries` con `file`, `line`, `link` y `status` para
cada enlace. El código de salida es `0` cuando no hay enlaces rotos y `2` en caso
contrario.

## `review hygiene`

```text
xfetch dev review hygiene <ruta> [--max-line N] [--limit N] [--json]
xfetch dev review file-hygiene <ruta> [--max-line N] [--limit N] [--json]
```

Comprueba higiene de texto plano usando `reviewers::hygiene` (`check_file` para
un archivo y `check_files` para lotes de directorio; la librería posee los
chequeos, los informes por archivo y la agregación). `file-hygiene` es un
alias. `<ruta>` puede ser un archivo o directorio con el mismo recorrido de
directorio sin tope y lectura de 4 MiB por archivo que `review links` (los
binarios y no UTF-8 se omiten en directorios, mientras un archivo explícito
inválido es error). `--limit N` (o `--limit=N`) limita los archivos comprobados
en modo de directorio; por defecto es ilimitado, y un archivo explícito único
siempre se comprueba. `--max-line N` (o `--max-line=N`) fija la longitud máxima
de línea en caracteres (por defecto `DEFAULT_MAX_LINE_LENGTH`, 120); cero o un
valor no numérico es error de uso.

Comprobaciones, en orden de salida: BOM UTF-8 inicial en la línea 1, finales de
línea CRLF por línea, espacios o tabulaciones finales por línea, líneas más
largas que `--max-line` caracteres y falta de salto de línea final en la última
línea de un archivo no vacío. Los tipos de problema son `bom`, `crlf`,
`trailing-whitespace`, `long-line` y `missing-final-newline`.

Informe JSON para un archivo:

```json
{
  "path": "/path/to/file",
  "max_line": 120,
  "valid": false,
  "issues": [
    { "line": 2, "kind": "trailing-whitespace", "message": "line 2: trailing whitespace" }
  ]
}
```

Informe JSON para un directorio (solo los archivos con problemas aparecen en
`results`):

```json
{
  "path": "/path/to/dir",
  "max_line": 120,
  "valid": false,
  "files": 3,
  "invalid": 1,
  "issues": 2,
  "results": [
    {
      "path": "src/lib.rs",
      "valid": false,
      "issues": [
        { "line": 2, "kind": "crlf", "message": "line 2: CRLF line ending" }
      ]
    }
  ]
}
```

`files` es la cantidad de archivos de texto escaneados, `invalid` los archivos
con problemas y `issues` el total de problemas. La salida de texto para un
archivo es `ok: <ruta>` o `invalid: <ruta>` seguida de líneas `- <mensaje>`.
Para un directorio es `ok: N file(s) in <ruta>` o
`invalid: X of N file(s) in <ruta>` seguida de la ruta de cada archivo afectado
y sus líneas `- <mensaje>`. El código de salida es `0` limpio y `2` si hay
problemas.

## `review imports`

```text
xfetch dev review imports <ruta> [--all] [--limit N] [--json]
```

Comprueba imports relativos en archivos fuente JavaScript y TypeScript usando
`reviewers::imports`. `<ruta>` puede ser un archivo soportado o un directorio;
los directorios se recorren sin tope de archivos ni de profundidad, omitiendo
`.git`, `target`, `node_modules` y `vendor`. Las extensiones soportadas son
`.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`, `.tsx`, `.mts` y `.cts`. No encontrar
archivos soportados es un error. `--limit N` (o `--limit=N`) limita los
archivos comprobados; por defecto es ilimitado. Cada archivo se lee hasta
4 MiB.

La extracción reconoce declaraciones `import`, reexportaciones `export ... from`,
llamadas `require()` e `import()` dinámico; ignora comentarios, contenido de
strings/regex y accesos miembro. Los paquetes bare, especificadores `node:*`,
URLs y alias de rutas se clasifican como externos; solo los especificadores
relativos y absolutos se resuelven en disco. La resolución prueba la ruta
exacta, extensiones fuente, fallbacks `index.*` y reemplazos TypeScript para
`.js`/`.jsx`/`.mjs`/`.cjs` después de quitar `?query` y `#fragment`.

Los imports no tienen tope por cantidad. Con `--all`, se muestra cada import
extraído, incluidos los válidos y externos, como
`archivo:línea [kind] especificador (estado)`, con estado `ok`, `external` o
`missing`.

Salida de texto: `ok: N import(s) in M file(s)`, o
`N broken import(s) of T in M file(s)` seguido de líneas
`archivo:línea [kind] especificador (missing file)`.

Informe JSON:

```json
{
  "files": 3,
  "imports": 12,
  "broken": [
    {
      "file": "src/index.ts",
      "line": 2,
      "import": "./missing",
      "kind": "import",
      "reason": "missing file"
    }
  ]
}
```

`kind` es `import`, `export`, `require` o `dynamic`. Con `--all`, el informe
también contiene `valid` y un arreglo `entries` con `file`, `line`, `import`,
`kind` y `status` para cada import. El código de salida es `0` cuando no hay
imports rotos y `2` en caso contrario.

## `review lines`

```text
xfetch dev review lines <ruta> [--language <lista>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <lista>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
```

Cuenta líneas de código, comentario y vacías por archivo o por directorio
inmediato. `<ruta>` puede ser un archivo o un directorio; el directorio se
recorre recursivamente con un recorrido sin tope de archivos ni de profundidad
(omite la lista compartida de directorios pesados como `.git`, `target`,
`node_modules`, `.venv`, `venv`, `dist`, `build`, `.next`, `.cache`, `vendor`,
`.tox`, `.mypy_cache`, `.pytest_cache` y `__pycache__`). `--all` recorre todos
los archivos bajo el directorio actual y no se puede combinar con una ruta.

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `<ruta>` | archivo o directorio | obligatorio salvo con `--all` | Relativa al directorio de trabajo del `LayerRequest` |
| `--all` | flag | off | Cuenta todos los archivos bajo el directorio actual |
| `--language <lista>` | claves separadas por comas | todas | También acepta `--language=<lista>` y repetición; claves desconocidas son error |
| `--by-dir`, `--folders` | flag | off | Agrega conteos por directorio inmediato (ruta relativa del padre; `.` para archivos en la raíz); cada directorio incluye `files: N` |
| `--summary` | flag | off | Imprime solo totales agregados en texto; en JSON omite los arreglos de archivos/directorios; el listado y `--limit` no cambian los totales |
| `--metric <nombre>` | `code`, `code-comments`, `blank`, `all` | por defecto (`code` + `comments`) | Solo texto; también acepta `--metric=<nombre>`; alias `code+comments`, `code_comments` y `lines`; nombres inválidos son error |
| `--total` | flag | off | Agrega totales a los bloques de archivo o directorio en texto, con la métrica elegida |
| `--limit N` | entero | ilimitado | También acepta `--limit=N`; limita solo los bloques de archivo o directorio listados (ilimitado por defecto, sin recorte máximo) |
| `--json` | flag | off | Imprime un objeto JSON |

Se cuentan todos los archivos UTF-8 legibles no binarios sin importar su
tamaño; no hay presupuesto de lectura de 1 MiB por archivo ni de 64 MiB total.
Se omiten binarios (byte NUL en los primeros 4096 bytes) y archivos UTF-8
inválidos. Los directorios y `--all` usan el mismo recorrido de directorio sin
tope (sin tope de archivos ni de profundidad; se omiten directorios pesados). La
clasificación de líneas viene de `reviewers::count`: los comentarios de línea y
bloque se reconocen fuera de cadenas, las líneas vacías dentro de un bloque
cuentan como comentario y una línea con código antes o después de un comentario
cuenta como código. Los tokens de comentario se eligen por extensión o nombre
especial del archivo; los archivos de texto desconocidos se cuentan sin
sintaxis de comentario. `--language` conserva solo archivos cuya clave de
lenguaje detectada esté en la lista (por ejemplo `rust,python`); los archivos
sin lenguaje reconocido se omiten cuando hay filtro.

La salida de texto imprime un bloque por archivo, separados por una línea en
blanco, con el nombre y la extensión del archivo (la ruta relativa en recorridos
de directorio) como encabezado:

```text
src/lib.rs
code: 120
comments: 8

src/main.rs
code: 45
comments: 3
```

`--by-dir` (alias `--folders`) agrupa archivos por su directorio inmediato
usando la ruta relativa del padre, con `.` para archivos en la raíz, y agrega
una línea `files: N` por bloque de directorio:

```text
src
files: 2
code: 165
comments: 11
```

La métrica de texto por defecto mantiene las líneas `code:` y `comments:`.
`--metric` elige la etiqueta y el valor de texto mostrados por elemento y en el
bloque total: `code` imprime `code: N`, `code-comments` imprime
`code+comments: N` (alias `code+comments` y `code_comments`), `blank` imprime
`blank: N`, y `all` imprime `lines: N` (alias `lines`). `--total` agrega un
bloque `total` a la lista de archivos o directorios con la misma métrica.

`--summary` imprime solo los totales agregados, en este orden, e ignora el
listado y `--limit` para los totales:

```text
scanned: 42
files: 3
code: 1234
comments: 456
blank: 120
lines: 1810
code+comments: 1690
```

Los archivos se ordenan por ruta. El JSON siempre incluye los totales de nivel
superior (`scanned`, `count`, `code`, `comments`, `blank`, `lines` y
`code_comments`), y cada entrada de archivo o directorio también incluye
`lines` (`code + comments + blank`) y `code_comments` (`code + comments`). Por
defecto el JSON incluye el arreglo por archivo:

```json
{
  "scanned": 42,
  "count": 2,
  "code": 1234,
  "comments": 456,
  "blank": 120,
  "lines": 1810,
  "code_comments": 1690,
  "files": [
    { "path": "src/lib.rs", "code": 120, "comments": 8, "blank": 10, "lines": 138, "code_comments": 128 },
    { "path": "src/main.rs", "code": 45, "comments": 3, "blank": 4, "lines": 52, "code_comments": 48 }
  ]
}
```

Con `--by-dir`, el JSON emite `directories` (cada uno con `path`, `files`,
`code`, `comments`, `blank`, `lines` y `code_comments`) en lugar de `files`:

```json
{
  "scanned": 42,
  "count": 1,
  "code": 1234,
  "comments": 456,
  "blank": 120,
  "lines": 1810,
  "code_comments": 1690,
  "directories": [
    { "path": "src", "files": 2, "code": 165, "comments": 11, "blank": 8, "lines": 184, "code_comments": 176 }
  ]
}
```

Con `--summary`, el JSON conserva solo los totales de nivel superior (`count`
es la cantidad total de archivos contados) y omite tanto `files` como
`directories`. `scanned` es la cantidad de archivos devueltos por el recorrido
antes de los filtros; `count` es la cantidad de entradas listadas tras `--limit`
(archivos por defecto, directorios con `--by-dir`, o archivos contados con
`--summary`), y los totales `code`/`comments`/`blank`/`lines`/`code_comments`
cubren todos los archivos contados aunque el listado esté truncado. Un archivo
individual se reporta solo con su nombre de archivo. Salen con `2` los errores:
ruta faltante y `--all` juntos, ruta faltante sin `--all`, ruta inexistente,
archivo explícito excluido por `--language`, archivo explícito ilegible,
binario o UTF-8 inválido, opción desconocida, `--metric` faltante o inválido,
`--language` inválido o `--limit` inválido.

`review lines` es también la fuente del hook `post_render` de la capa: cuando la
capa se instala con `"hooks": ["post_render"]`, cada fetch agrega las líneas
agregadas `code: <N>` y `comments: <N>` a la salida renderizada.

## `review manifest`

```text
xfetch dev review manifest [ruta] [--json]
```

Valida manifiestos del proyecto sin ejecutar gestores de paquetes. Sin ruta
revisa `Cargo.toml` y `package.json` en la raíz del proyecto (debe existir al
menos uno). `Cargo.toml` debe ser TOML válido y, si existe tabla `[package]`,
contener `package.name` y una `package.version` semver válida. `package.json`
debe ser JSON válido con `name` string y `version` semver válida.

La salida de texto imprime una línea `[ok]`/`[bad]` por manifiesto con ruta y
versión, seguida de errores. El JSON devuelve `valid` y un arreglo `manifests`
con `path`, `kind`, `valid`, `version` y `errors`. El código de salida es `2`
cuando algún manifiesto es inválido.

## `review all`

```text
xfetch dev review all <ruta> [--json] [--line]
xfetch dev review --all <ruta> [--json] [--line]
```

Ejecuta `review doc --all` y `review links --all` sobre la misma ruta. Las líneas
de texto de ambas comprobaciones empiezan por la ruta del documento, de modo que
los enlaces y los errores de validación se pueden atribuir directamente. El JSON
agrupa el informe de documentos en `documents` y el de enlaces en `links`, con un
indicador `valid` en la raíz. Sale con `2` si algún documento es inválido o algún
enlace está roto.

## `review shell`

```text
xfetch dev review shell <ruta>... [--shell bash|sh|zsh] [--shellcheck] [--limit N] [--json]
```

Comprueba sintaxis de scripts shell con `<shell> -n` o `shellcheck`. Se requiere una o más
rutas; cada una puede ser archivo o directorio. `--shell` usa `bash` por
defecto, también acepta `sh` y `zsh`, y soporta `--shell <valor>` y
`--shell=<valor>`. El intérprete debe existir en `PATH`; un intérprete no
soportado o ausente es un error. `--shellcheck` requiere `shellcheck` en `PATH`
y lo ejecuta en lugar del chequeo sintáctico del intérprete; la forma del
informe JSON no cambia. `--limit N` (o `--limit=N`) limita los scripts
comprobados; por defecto es ilimitado.

Archivos recogidos:

- archivos con extensión `.sh`, `.bash` o `.zsh`;
- los archivos sin esas extensiones solo se inspeccionan por shebang cuando
  tienen hasta 64 KiB; la primera línea debe empezar con `#!` y contener `sh`;
- los directorios se recorren recursivamente sin tope de archivos ni de
  profundidad, omitiendo `.git`, `target`, `node_modules` y `vendor`;
- no hay tope fijo de cantidad de scripts; `--limit` limita los scripts
  comprobados.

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
archivo se lee hasta 256 KiB y los bloques de código con fence se ignoran. La
validación pura vive en `reviewers::changelog`.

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
    { "version": "0.1.0", "date": "2026-12-15" }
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

Los encabezados son líneas cuyo inicio recortado tiene uno a seis `#` (fuera
del front matter YAML y de bloques de código con fence de comillas invertidas o
tildes) seguidos de un título no vacío. El escaneo y los slugs vienen de
`reviewers::formats::md::headings`, compartidos con `review links`:
alfanuméricos ASCII en minúscula, espacios/`-`/`_` colapsados a `-`,
encabezados repetidos con sufijos `-1`, `-2`, ...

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

Con `--check`, los enlaces de ancla del mismo archivo (`#...`) extraídos del
Markdown (se ignoran front matter, bloques de código con fence y código inline)
se comparan con los slugs de encabezados conocidos; las anclas faltantes se
listan en `missing_anchors`. Salida JSON con `--check`:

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
documento. Ambos archivos se leen hasta 4 MiB y deben ser UTF-8 válido. El
documento se parsea como JSON estricto y el schema puede ser JSON o YAML; los
errores de parseo o acceso se informan como errores (salida `2`, stderr). La
validación de instancias la aporta el crate externo `reviewers`
(`validate_instance`).

Palabras clave de schema soportadas:

- `type`: un nombre de tipo o un arreglo de nombres; nombres soportados:
  `object`, `array`, `string`, `number`, `integer`, `boolean`, `null` (nombres
  desconocidos coinciden con cualquier valor);
- `required`, `properties`, `additionalProperties: false` para objetos;
- `items` para arreglos;
- `enum`, `const` para cualquier valor;
- `minLength`, `maxLength` medidos en caracteres para strings;
- `minimum`, `maximum` para números;
- esquemas booleanos (`true` acepta cualquier valor, `false` rechaza todos).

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
