# feature tree

[English](../../en/features/tree.md)

Muestra el árbol de directorios del proyecto actual o de una ruta indicada
usando la librería externa `dirrs`. Solo lectura y offline.

## Morfología de comandos

```text
xfetch dev tree [ruta] [--limit N] [--hidden] [--dirs-only] [--size] [--metadata] [--stats] [--glyphs|--no-glyphs|--ascii] [--json]
```

Argumentos y opciones:

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `[ruta]` | directorio | raíz del proyecto (`cwd`) | Relativa al directorio de trabajo del `LayerRequest` |
| `--limit <N>` | entero | `500` | También acepta `--limit=<N>`; valores mayores que `1000` se limitan a `1000` |
| `--hidden`, `-a` | flag | off | Incluye entradas ocultas: nombres con punto y banderas de ocultación de la plataforma (`UF_HIDDEN` en macOS, atributo oculto en Windows) |
| `--dirs-only`, `-d` | flag | off | Lista solo directorios |
| `--size` | flag | off | Muestra tamaños de archivo y totales recursivos de directorios en texto y JSON |
| `--metadata` | flag | off | Muestra metadatos portables de la raíz y las entradas en texto y JSON |
| `--stats` | flag | off | Muestra totales de archivos, directorios, enlaces y bytes |
| `--glyphs` | flag | on | Usa conectores Unicode de dibujo de caja |
| `--no-glyphs` | flag | off | Usa conectores ASCII |
| `--ascii` | flag | off | Alias de `--no-glyphs` |
| `--json` | flag | off | Imprime un objeto JSON |
| `-h`, `--help` | flag | off | Muestra la ayuda del comando |

`xfetch dev tree` sin ruta escanea la raíz del proyecto actual. No hay flag de
profundidad: se recorre recursivamente todo el directorio o ruta, acotado por
`--limit` y un límite interno de seguridad de 64 niveles.

Comportamiento común:

- Las rutas se resuelven contra el directorio de trabajo del `LayerRequest`.
- `<ruta>` debe existir y ser un directorio; una ruta ausente o un archivo
  salen con código `2`.
- Las entradas se ordenan por nombre de archivo en cada nivel.
- Las entradas ocultas se omiten salvo que se indique `--hidden`. Una entrada
  está oculta cuando su nombre empieza con `.` o, mediante `dirrs`, cuando la
  plataforma la marca como oculta (`UF_HIDDEN` en macOS y el atributo oculto del
  sistema de archivos en Windows).
- Los directorios pesados que omiten los recorridos de project se omiten
  siempre: `.git`, `target`, `node_modules`, `.venv`, `venv`, `dist`, `build`,
  `.next`, `.cache`, `vendor`, `.tox`, `.mypy_cache`, `.pytest_cache` y
  `__pycache__`.
- Los enlaces simbólicos se muestran como `name -> target` y nunca se siguen;
  `--dirs-only` los omite.
- Los directorios hijos ilegibles se tratan como vacíos; una raíz ilegible es
  un error.
- `--limit 0` no lista hijos y marca el árbol como truncado cuando existen
  entradas visibles.
- `--metadata` expone `dirrs::Metadata` portable (`len`, `readonly` y
  timestamps opcionales `modified`/`accessed`/`created`) para la raíz y las
  entradas.
- `--stats` expone `dirrs::Stats` (`files`, `directories`, `symlinks`, `bytes`
  opcional) calculados sobre las entradas listadas.
- Los errores no fatales de recorrido de `dirrs::Tree::errors` siempre se
  exponen en JSON y se imprimen en un bloque de texto `errors:` si existen.
- El escaneo, los metadatos, el modelo del árbol, las estadísticas y el
  renderizado de texto vienen de `dirrs` (`scan`, `Tree`, `Entry`, `Metadata`,
  `Stats`, `render_text`); la capa posee el parseo de argumentos, la resolución
  de rutas y la presentación JSON/texto.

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

Con `--size`, archivos y directorios agregan su tamaño usando unidades binarias
(`B`, `KiB`, `MiB`, `GiB`, `TiB`); los tamaños de directorio son totales
recursivos de los archivos listados:

```text
/path/to/project
├── README.md  (2.3 KiB)
└── src  (12.4 KiB)
```

Cuando se omiten entradas por `--limit` o por el límite de seguridad, se
agrega una línea final:

```text
... truncated at 500 entries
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

Si el escaneo recolectó errores hijos no fatales, un bloque de texto `errors:`
lista líneas `<ruta>: <mensaje>`.

## Salida JSON

```json
{
  "path": "/path/to/project",
  "entries": 3,
  "truncated": false,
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
- `truncated` es verdadero cuando se omitieron entradas visibles por `--limit`
  o por el límite de seguridad.
- `tree` contiene las entradas de nivel superior; las entradas de directorio
  siempre llevan un arreglo `children`.
- `kind` es `file`, `directory` o `symlink`.
- La `path` de cada entrada es relativa a la raíz con separador `/`.
- Con `--size`, las entradas de archivo y directorio incluyen `size` en bytes;
  los tamaños de directorio son totales recursivos de los archivos listados.
- Las entradas de enlace simbólico incluyen `target` cuando se puede leer el
  destino.
- `errors` lista errores no fatales de recorrido como `{ path, kind, message }`.
- Con `--stats`, `stats` de nivel superior contiene `files`, `directories`,
  `symlinks` y `bytes` (`null` cuando los tamaños no están disponibles).
- Con `--metadata`, `metadata` de nivel superior describe la raíz y cada
  entrada tiene `metadata` con `len`, `readonly`, `modified`, `accessed` y
  `created` (timestamps en segundos Unix o `null`).

El código de salida es `0` para un escaneo exitoso y `2` para errores de uso,
`--limit` inválido, ruta ausente, ruta que no es directorio o raíz ilegible.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [tree en inglés](../../en/features/tree.md)
