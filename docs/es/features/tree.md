# feature tree

[English](../../en/features/tree.md)

Muestra el árbol de directorios del proyecto actual o de una ruta indicada
usando la librería externa `dirrs`. Solo lectura y offline.

## Morfología de comandos

```text
xfetch dev tree [ruta] [--all] [--limit N] [--max-files N] [--max-depth N] [--hidden] [--dirs-only] [--no-ignore] [--size] [--metadata] [--stats] [--details] [--ext LIST] [--exclude-ext LIST] [--include GLOB] [--exclude GLOB] [--min-size SIZE] [--max-size SIZE] [--sort name|size|modified] [--dirs-first] [--follow-symlinks] [--root-label LABEL] [--no-root] [--size-format human|bytes] [--icons] [--glyphs|--no-glyphs|--ascii] [--json|--jsonl]
```

Las opciones con valor aceptan la forma `--flag valor` o `--flag=valor`.

Argumentos y opciones:

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `[ruta]` | directorio | raíz del proyecto (`cwd`) | Relativa al directorio de trabajo del `LayerRequest` |
| `--all`, `--unlimited` | flag | off | Modo de árbol completo: incluye entradas ocultas, recorre directorios ignorados y activa conectores Unicode e iconos; en texto emite entradas en streaming si no se indica `--json`, `--jsonl` ni `--size`. Los límites de entradas y profundidad siguen siendo ilimitados por defecto; los límites explícitos se respetan |
| `--limit <N>` | entero | ilimitado | Máximo de entradas; acepta `--limit=<N>`. Por defecto es ilimitado, sin recorte máximo |
| `--max-files <N>` | entero | ninguno | Máximo de archivos regulares/seguidos; los directorios y los enlaces no seguidos no cuentan |
| `--max-depth <N>` | entero | ninguno | Profundidad máxima de entradas; las entradas de nivel superior tienen profundidad `1`. Por defecto es ilimitada; un valor explícito se respeta aunque se use `--all` |
| `--hidden`, `-a` | flag | off | Incluye entradas ocultas: nombres con punto y banderas de ocultación de la plataforma (`UF_HIDDEN` en macOS, atributo oculto en Windows) |
| `--dirs-only`, `-d` | flag | off | Lista solo directorios, omitiendo archivos y enlaces no seguidos |
| `--no-ignore` | flag | off | No omite los directorios pesados por defecto (`.git`, `target`, `node_modules`, ...) |
| `--size` | flag | off | Muestra tamaños de archivo y totales recursivos de directorios en texto y JSON; con `--details`, selecciona `Entry.size` para el tamaño en línea |
| `--metadata` | flag | off | Muestra metadatos portables de la raíz y las entradas en texto y JSON/JSONL |
| `--stats` | flag | off | Muestra totales de archivos, directorios, enlaces y bytes |
| `--details`, `-l`, `--info` | flag | off | Muestra un sufijo en línea con tipo, tamaño, fecha de modificación (UTC) y `rw`/`ro`; recolecta metadatos para JSON/JSONL pero no imprime el bloque de metadatos salvo que también se indique `--metadata`; no activa `--size` |
| `--ext`, `--extension <LIST>` | lista | ninguna | Solo archivos con estas extensiones; sin distinguir mayúsculas/minúsculas, punto inicial opcional, separadas por comas y repetible |
| `--exclude-ext <LIST>` | lista | ninguna | Omite archivos con estas extensiones; mismas reglas de lista que `--ext` |
| `--include <GLOB>` | glob | ninguno | Solo entradas que no son directorios y que coinciden con este patrón de nombre (`*`, `?`); repetible |
| `--exclude <GLOB>` | glob | ninguno | Omite las entradas coincidentes; los directorios coincidentes se podan; repetible |
| `--min-size <SIZE>` | tamaño | ninguno | Tamaño mínimo para archivos regulares/seguidos (inclusivo) |
| `--max-size <SIZE>` | tamaño | ninguno | Tamaño máximo para archivos regulares/seguidos (inclusivo) |
| `--sort name\|size\|modified` | clave | `name` | Orden en cada nivel; `mtime` se acepta como alias de `modified` |
| `--dirs-first` | flag | off | Agrupa directorios antes que archivos en cada nivel, conservando el orden elegido dentro de cada grupo |
| `--follow-symlinks` | flag | off | Sigue enlaces simbólicos, los clasifica por su destino e informa ciclos de directorios en `errors` |
| `--root-label <LABEL>` | texto | ninguno | Reemplaza la línea de raíz en la salida de texto; JSON sigue informando la raíz resuelta en `path` |
| `--no-root` | flag | off | Omite la línea de raíz en la salida de texto; JSON no cambia |
| `--size-format human\|bytes` | formato | `human` | Formato de tamaños en texto; `raw` se acepta como alias de `bytes`; en JSON los tamaños son siempre bytes crudos |
| `--icons` | flag | off | Muestra iconos Nerd Font en texto y agrega `glyph`/`language` en JSON; requiere conectores con glifos |
| `--glyphs` | flag | on | Usa conectores Unicode de dibujo de caja |
| `--no-glyphs` | flag | off | Usa conectores ASCII y desactiva los iconos, aunque se indique `--icons` o `--all` |
| `--ascii` | flag | off | Alias de `--no-glyphs` |
| `--json` | flag | off | Imprime un objeto JSON; mutuamente excluyente con `--jsonl` |
| `--jsonl`, `--ndjson` | flag | off | Imprime un objeto JSON compacto por línea (registros de entrada más un registro resumen final); emite en streaming mediante `dirrs::visit` salvo que se indique `--size`; mutuamente excluyente con `--json` |
| `-h`, `--help` | flag | off | Muestra la ayuda del comando |

`xfetch dev tree` sin ruta escanea la raíz del proyecto actual. El recorrido es
ilimitado por defecto (sin tope de archivos ni de profundidad); `--limit`,
`--max-files` y `--max-depth` son topes explícitos opt-in.

## Modo de árbol completo y streaming

`--all` (alias `--unlimited`) activa el modo de árbol completo:

- Incluye las entradas ocultas.
- Desactiva la lista por defecto de directorios pesados.
- Los límites de entradas y profundidad siguen siendo ilimitados por defecto;
  un `--limit`, `--max-files` o `--max-depth` explícito se respeta (los valores
  nunca se recortan).
- Activa los conectores Unicode y los iconos. Un `--no-glyphs`/`--ascii`
  explícito sigue desactivando tanto los conectores Unicode como los iconos.
- Cuando no se indica `--json`, `--jsonl` ni `--size`, la salida de texto emite
  las entradas en streaming mediante `dirrs::visit` en lugar de construir un
  árbol propio; `--details` funciona en esta ruta de streaming. La ruta de
  streaming sigue aplicando filtros, límites, orden y manejo de enlaces
  simbólicos, y recolecta líneas de metadatos más estadísticas y errores
  resumidos para los bloques finales.
- Con `--json`, o con `--size` en cualquier modo de salida, la capa usa el
  modelo de árbol completo de `dirrs::scan` (ilimitado salvo que se indique un
  límite explícito). `--jsonl` emite en streaming mediante `dirrs::visit` salvo
  que se indique `--size`, en cuyo caso usa ese árbol (ver Salida JSONL). Por
  eso `--size` sigue permitiendo el recorrido completo mientras calcula totales
  recursivos de directorios.

Los iconos se resuelven por entrada:

- Los directorios usan un glifo de carpeta.
- Los enlaces simbólicos no seguidos usan un glifo de enlace.
- Los archivos usan el glifo del lenguaje reconocido por el helper de lenguajes
  del proyecto (`project::languages::icon_for_path`); JSON agrega además una
  clave `language` con el identificador del lenguaje.
- El resto de archivos usa un glifo genérico de archivo.

Los iconos de texto usan glifos Nerd Font. Los iconos se desactivan cuando se
eligen conectores ASCII (`--no-glyphs` o `--ascii`), porque los iconos requieren
conectores con glifos. En JSON, los iconos agregan una cadena `glyph` a cada
entrada y una cadena `language` opcional para los archivos reconocidos.

## Recorrido, filtros y orden

Comportamiento común:

- Las rutas se resuelven contra el directorio de trabajo del `LayerRequest`.
- `<ruta>` debe existir y ser un directorio; una ruta ausente, un archivo o una
  raíz ilegible salen con código `2`.
- Las entradas se ordenan en cada nivel según `--sort`; por defecto, por nombre
  de archivo ascendente.
- Las entradas ocultas se omiten salvo que se indique `--hidden`. Una entrada
  está oculta cuando su nombre empieza con `.` o, mediante `dirrs`, cuando la
  plataforma la marca como oculta (`UF_HIDDEN` en macOS y el atributo oculto del
  sistema de archivos en Windows).
- Los directorios pesados que omiten los recorridos de project se omiten por
  defecto: `.git`, `target`, `node_modules`, `.venv`, `venv`, `dist`, `build`,
  `.next`, `.cache`, `vendor`, `.tox`, `.mypy_cache`, `.pytest_cache` y
  `__pycache__`. `--no-ignore` desactiva esta lista sin cambiar los demás
  valores por defecto; `--all` también la desactiva.
- Los enlaces simbólicos se muestran como `name -> target` y no se siguen por
  defecto; su `kind` es `symlink` y `--dirs-only` los omite.
  `--follow-symlinks` sigue enlaces a directorios y archivos, clasifica cada
  enlace por su destino (por ejemplo, un enlace a un directorio pasa a ser
  `directory` y se desciende en él) e informa ciclos de directorios como errores
  no fatales con un mensaje que contiene `cycle`. Los enlaces rotos siguen siendo
  entradas `symlink`.
- Los directorios hijos ilegibles se tratan como vacíos y se registran en
  `errors`; una raíz ilegible es un error.
- `--limit 0` no lista entradas y marca el árbol como truncado cuando existen
  entradas visibles.
- `--max-depth` cuenta la profundidad de las entradas con las de nivel superior
  en profundidad `1`. Las entradas más allá del límite se omiten y
  `truncated_by` pasa a `depth` cuando `dirrs` detecta descendientes omitidos.
- `--max-files` cuenta archivos regulares y enlaces a archivo seguidos. Al
  alcanzar el límite, el recorrido se detiene y `truncated_by` pasa a `files`.
- Los errores de `--limit`, `--max-files` y `--max-depth` son errores de uso
  (salida `2`); los valores no enteros se rechazan.
- Los errores no fatales de recorrido del escaneo/streaming de `dirrs` siempre
  se exponen en JSON y se imprimen en un bloque de texto `errors:` si existen.

Filtros:

- Las extensiones se comparan sin distinguir mayúsculas/minúsculas, el punto
  inicial es opcional, y `--ext`/`--extension` y `--exclude-ext` aceptan listas
  separadas por comas y pueden repetirse. Los elementos vacíos y el espacio
  alrededor se ignoran.
- Los patrones de nombre usan glob con `*` (cualquier secuencia) y `?` (un
  carácter), comparados contra el nombre de la entrada. `--include` y
  `--exclude` son repetibles y toman un patrón por valor.
- `--include` se aplica solo a entradas que no son directorios; los directorios
  se siguen mostrando. `--exclude` omite archivos y enlaces coincidentes y poda
  los directorios coincidentes (no se visitan sus descendientes).
- Los filtros de tamaño se aplican solo a archivos regulares/seguidos. Los
  directorios se siguen recorriendo y listando. Los valores son bytes o sufijos
  binarios `K`/`M`/`G`/`T` (sin distinguir mayúsculas/minúsculas, con formas
  opcionales `B`/`iB`, por ejemplo `512`, `4K`, `10M`, `2G`, `1T`). Ambos límites
  son inclusivos. `--min-size` mayor que `--max-size` es un error de uso.

Orden:

- `name` (por defecto): nombre de archivo ascendente.
- `size`: tamaño descendente. Los directorios se ordenan por el tamaño de sus
  metadatos de plataforma antes de calcular cualquier total recursivo; los
  tamaños ausentes se comparan como `0`; los empates se resuelven por nombre.
- `modified`: fecha de modificación más reciente primero; los empates se
  resuelven por nombre.
- `--dirs-first` agrupa directorios antes que archivos en cada nivel y conserva
  el orden elegido dentro de cada grupo. También se aplica en streaming y en el
  renderizado de texto.

## Salida de texto

```text
/path/to/project
├── README.md
└── src
    ├── lib.rs
    └── main.rs
```

Con `--ascii` o `--no-glyphs`:

```text
/path/to/project
|-- README.md
`-- src
    |-- lib.rs
    `-- main.rs
```

Con `--root-label DEMO`, la primera línea es `DEMO` en lugar de la ruta raíz
resuelta. Con `--no-root`, la línea de raíz se omite y la primera entrada empieza
en la columna cero. Con `--icons`, cada entrada lleva su glifo y un espacio como
prefijo; los glifos son caracteres Nerd Font, así que hace falta una Nerd Font
para renderizarlos.

Con `--size`, archivos y directorios agregan su tamaño usando unidades binarias
(`B`, `KiB`, `MiB`, `GiB`, `TiB`) por defecto; los tamaños de directorio son
totales recursivos de los archivos listados:

```text
/path/to/project
├── README.md  (2.2 KiB)
└── src  (12.4 KiB)
```

Con `--size-format bytes`, los tamaños se imprimen como bytes crudos:

```text
/path/to/project
├── README.md  (2300 B)
└── src  (12698 B)
```

Cuando se omiten entradas por `--limit`, `--max-files` o `--max-depth`, se
agrega una línea final (el marcador de texto no indica el motivo del recorte):

```text
... truncated at 300 entries
```

Con `--metadata`, se agrega un bloque de metadatos después del árbol (la raíz
se muestra como `.`; los timestamps son segundos Unix o `null`):

```text
metadata:
  .: len=4096 readonly=false modified=1766000000 accessed=1766000000 created=null
  README.md: len=2300 readonly=false modified=1766000000 accessed=1766000000 created=null
```

Con `--stats`, se agrega una línea resumen:

```text
stats: 12 file(s), 3 dir(s), 0 symlink(s), 42000 byte(s)
```

La parte de bytes solo se imprime cuando los tamaños están disponibles (por
ejemplo con `--size`); si no, la línea termina después del conteo de enlaces.

Si el escaneo recolectó errores hijos no fatales, un bloque de texto `errors:`
lista líneas `<ruta>: <mensaje>`.

Después del árbol (y de su marcador de truncado si existe), los bloques
opcionales se agregan en este orden: `--stats`, luego `--metadata`, luego
`errors:`. La ruta de streaming de `--all` recolecta las líneas de metadatos
durante el recorrido y usa las estadísticas y errores resumidos, pero emite los
mismos bloques en el mismo orden.

## Detalles de entradas (`--details`)

`--details` (alias `-l` y `--info`) anota cada entrada de texto y recolecta
metadatos portables de la raíz y de cada entrada:

- En la salida de texto, después de cualquier sufijo `-> target`, cada línea de
  entrada agrega `  (kind, size, modified-UTC, rw|ro)`, por ejemplo:

  ```text
  main.rs  (file, 13 B, 2026-12-27 14:10:00Z, rw)
  ```

  `kind` es `directory`, `file` o `symlink`; `size` usa `--size-format`
  (`human` por defecto o `bytes`); `modified` es UTC `YYYY-MM-DD HH:MM:SSZ`;
  `rw` significa escribible y `ro` solo lectura. Los campos no disponibles se
  imprimen como `-`.
- `--details` recolecta `metadata` para las entradas y la raíz, de modo que
  `--json` y `--jsonl` incluyen los mismos objetos `metadata` que `--metadata`.
  No agrega el bloque de texto `metadata:` salvo que también se indique
  `--metadata`.
- `--details` no activa `--size` ni los tamaños recursivos. Con `--size` activo,
  el tamaño en línea usa `Entry.size` (totales recursivos de directorios y
  tamaños de archivo del árbol completo). En caso contrario usa `Metadata.len`
  (longitud de metadatos de la plataforma para directorios, tamaño en bytes para
  archivos y metadatos del enlace cuando no se sigue). Por eso `--details --size`
  muestra tamaños recursivos de directorios, mientras que `--all --details` sin
  `--size` emite en streaming y muestra longitudes de metadatos de la plataforma.
- `--details` funciona con y sin `--all`. Con `--all`, la salida de texto sigue
  emitiendo en streaming mediante `dirrs::visit` cuando no se indican `--json`,
  `--jsonl` ni `--size`.
- En la salida JSON, `--details` agrega `metadata` (el mismo esquema que
  `--metadata`); el campo `size` sigue controlado por `--size`.

## Salida JSON

```json
{
  "path": "/path/to/project",
  "entries": 3,
  "truncated": false,
  "truncated_by": null,
  "tree": [
    { "name": "README.md", "path": "README.md", "kind": "file" },
    {
      "name": "src",
      "path": "src",
      "kind": "directory",
      "children": [
        { "name": "lib.rs", "path": "src/lib.rs", "kind": "file" }
      ]
    }
  ],
  "errors": []
}
```

- `path` es la ruta raíz resuelta.
- `entries` es la cantidad de entradas listadas (sin contar la raíz).
- `truncated` es verdadero cuando se omitieron entradas visibles por un límite
  de entradas, de archivos o de profundidad.
- `truncated_by` es el primer límite que causó el truncado: `"entries"`,
  `"files"`, `"depth"` o `null`.
- `tree` contiene las entradas de nivel superior; las entradas de directorio
  siempre llevan un arreglo `children`.
- `kind` es `file`, `directory` o `symlink`.
- La `path` de cada entrada es relativa a la raíz con separador `/`.
- Con `--size`, las entradas de archivo y directorio incluyen `size` en bytes;
  los tamaños de directorio son totales recursivos de los archivos listados. Los
  tamaños JSON son siempre bytes crudos, independientemente de `--size-format`.
- Las entradas alcanzadas mediante un enlace simbólico incluyen `target` cuando
  se puede leer el destino del enlace; esto también aplica a enlaces seguidos.
- Con `--icons` (y conectores con glifos), cada entrada incluye una cadena
  `glyph`; los archivos con lenguaje reconocido incluyen además `language`.
- `errors` lista errores no fatales de recorrido como `{ path, kind, message }`;
  `kind` es el nombre de depuración del tipo de error de E/S subyacente (por
  ejemplo `PermissionDenied` u `Other`).
- Con `--stats`, `stats` de nivel superior contiene `files`, `directories`,
  `symlinks` y `bytes` (`null` cuando los tamaños no están disponibles; activa
  `--size` para recolectarlos).
- Con `--metadata` o `--details`, `metadata` de nivel superior describe la raíz y
  cada entrada tiene `metadata` con `len`, `readonly`, `modified`, `accessed` y
  `created` (timestamps en segundos Unix o `null`). `--details` agrega estos
  objetos sin imprimir el bloque de metadatos de texto; `metadata.len` es la
  longitud cruda de metadatos de la plataforma, mientras que `size` de la entrada
  sigue controlado por `--size`.

`--json` usa el modelo de árbol completo; el recorrido es ilimitado por defecto
salvo que se indique un límite explícito, y con `--all` incluye entradas ocultas
y normalmente ignoradas. `--json` no se puede combinar con `--jsonl` (error de
uso, salida `2`).
`--root-label`, `--no-root` y `--size-format` afectan solo a la salida de texto.

## Salida JSONL

`--jsonl` (alias `--ndjson`) imprime un objeto JSON compacto por línea. Es
mutuamente excluyente con `--json`; combinarlos es un error de uso (salida `2`).
Las líneas de entrada van seguidas de una línea resumen final. Por ejemplo, con
`--size`, `--metadata` y `--stats`:

```json
{"record":"entry","name":"README.md","path":"README.md","kind":"file","depth":1,"size":2300,"metadata":{"len":2300,"readonly":false,"modified":1766000000,"accessed":1766000000,"created":null}}
{"record":"summary","path":"/path/to/project","entries":1,"truncated":false,"truncated_by":null,"errors":[],"stats":{"files":1,"directories":0,"symlinks":0,"bytes":2300},"metadata":{"len":4096,"readonly":false,"modified":1766000000,"accessed":1766000000,"created":null}}
```

- Los registros de entrada tienen `"record":"entry"`, `name`, `path` (relativa a
  la raíz), `kind`, `depth` (nivel superior `1`), más `size` opcional cuando se
  recolectan tamaños (`--size`), `metadata` cuando se recolectan metadatos
  (`--metadata` o `--details`), `target` para enlaces simbólicos, y `glyph` más
  `language` opcional cuando los iconos están activos (`--icons`/`--all` y
  conectores con glifos). `size` y `metadata.len` son bytes crudos; `metadata`
  usa el mismo esquema que JSON.
- La línea final es `"record":"summary"` con `path` (raíz resuelta), `entries`,
  `truncated`, `truncated_by` y `errors`, más `stats` opcional cuando se indica
  `--stats` y `metadata` opcional de la raíz cuando se recolectan metadatos. Las
  entradas de `errors` son `{ path, kind, message }`; `stats` es `{ files,
  directories, symlinks, bytes }` con `bytes` `null` salvo que los tamaños estén
  disponibles.
- Con `--all` y sin `--size`, JSONL emite las entradas en streaming mediante
  `dirrs::visit` (sin árbol completo). Con `--size` (incluidos `--all --size
  --jsonl` y `--size --jsonl` sin `--all`), usa el árbol completo de
  `dirrs::scan` para poder incluir totales recursivos de directorios en el `size`
  de cada entrada. Sin `--all`, JSONL también emite en streaming salvo que se
  indique `--size`.
- El filtrado, orden, límites, seguimiento/ciclos de enlaces simbólicos,
  directorios omitidos, errores no fatales y códigos de salida se comparten con la
  ruta normal de tree; los límites son ilimitados por defecto y los límites
  explícitos se respetan, mientras `--all` sigue desactivando la lista de
  directorios pesados.
- `--root-label`, `--no-root`, `--size-format` y el estilo de conectores
  (`--glyphs`/`--no-glyphs`/`--ascii`) afectan solo a la salida de texto; los
  valores JSON/JSONL son bytes crudos y cadenas estructuradas. `--no-glyphs`/
  `--ascii` también desactiva los iconos, así que JSONL incluye `glyph`/`language`
  solo cuando los iconos están activos.

## Errores y códigos de salida

El código de salida es `0` para un escaneo exitoso o `--help`. Los errores de
validación salen con `2`:

- flags desconocidos;
- valores faltantes para opciones con valor;
- valores inválidos de `--limit`, `--max-files`, `--max-depth`, `--sort`,
  `--size-format`, `--min-size` o `--max-size` (incluidos no enteros, sufijos
  desconocidos y desbordamiento);
- `--min-size` mayor que `--max-size`;
- `--json` combinado con `--jsonl` (`--json and --jsonl cannot be combined`);
- dos rutas;
- raíz ausente, que no es directorio o ilegible.

Los errores hijos no fatales no cambian el código de salida; se informan en
`errors` de JSON y en el bloque de texto `errors:`. Los valores de `--limit` no
se recortan; se acepta cualquier entero no negativo válido.

## Nota de implementación

El escaneo, el visitante en streaming, el modelo del árbol, los metadatos, las
estadísticas y el renderizador de texto base vienen de `dirrs` (`scan`, `visit`,
`Tree`, `Entry`, `Metadata`, `Stats`, `render_text_with`, `format_size`); la
capa posee el parseo de argumentos, la resolución de rutas, el mapeo de filtros
y opciones, la presentación de texto en streaming/con iconos/con detalles y el
renderizado JSON y JSONL. La búsqueda de iconos delega en el clasificador de
lenguajes del proyecto. `reviewers` sigue siendo una librería de texto pura en
memoria sin acceso al sistema de archivos y no cambia; los metadatos del sistema
de archivos y el escaneo quedan en `dirrs`.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [tree en inglés](../../en/features/tree.md)
