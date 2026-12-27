# feature project

[English](../../en/features/project.md)

Detección de proyecto, comprobaciones de salud, higiene, inventarios y datos
del ecosistema para el proyecto actual. Todos los comandos son de solo lectura
y offline.

## Morfología de comandos

```text
xfetch dev project [detect|project] [--json]
xfetch dev project doctor [--json]
xfetch dev project readme [--json]
xfetch dev project license [--json]
xfetch dev project editorconfig [--json]
xfetch dev project structure [--json]
xfetch dev project gitignore [--json]
xfetch dev project env [--json]
xfetch dev project todo [--limit N] [--json]
xfetch dev project scripts [ruta] [--json] [--type <lista>] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project languages [ruta] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project frameworks [ruta] [--primary] [--kind <lista>] [--limit N] [--glyphs|--no-glyphs] [--json]
xfetch dev project size [--limit N] [--json]
xfetch dev project container [--json]
xfetch dev project ports [--json]
xfetch dev project workspace [--json]
xfetch dev project deps [--json]
xfetch dev project ci [--json]
```

`xfetch dev project` sin subcomando es alias de `xfetch dev project detect`.
También se acepta `project project` como alias de `detect`. Si el primer
argumento empieza con `-`, se reenvía a `detect`, por lo que
`xfetch dev project --json` funciona.

Formas de ayuda:

- `xfetch dev project --help` (o `-h`, `help`) muestra la ayuda de la feature.
- `xfetch dev project <comando> --help` muestra la ayuda del comando.

Todos los subcomandos aceptan `-h`/`--help` y `--json`; solo los comandos
listados arriba aceptan opciones adicionales.

## Comportamiento común

- La raíz del proyecto es el directorio de trabajo del `LayerRequest` (`cwd`).
- Las rutas relativas se resuelven contra ese directorio de trabajo.
- Solo lectura y offline: ningún comando de project instala herramientas,
  escribe archivos ni usa la red.
- Los recorridos de proyecto no tienen tope de archivos ni de profundidad,
  ignoran enlaces simbólicos y omiten `.git`, `target`, `node_modules`,
  `.venv`, `venv`, `dist`, `build`, `.next`, `.cache`, `vendor`, `.tox`,
  `.mypy_cache`, `.pytest_cache` y `__pycache__`. `scripts`, `languages`,
  `frameworks`, `todo` y `size` aceptan `--limit N` para limitar los resultados
  listados; sin él son ilimitados.
- Los resultados van a stdout; los diagnósticos a stderr.
- El código de salida `0` significa éxito; `2` significa uso inválido o fallo
  de validación. `readme`, `license`, `editorconfig` y `structure` devuelven
  `2` cuando falla su validación; `workspace` devuelve `2` ante manifiestos
  raíz de workspace malformados y `ports` devuelve `2` solo por errores de uso.

## `project` / `project detect`

```text
xfetch dev project [detect] [--json]
```

Informa el nombre del proyecto, la raíz canónica, los archivos marcadores, los
lenguajes detectados y los gestores de paquetes.

Marcadores: `.git`, `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`,
`pom.xml`, `build.gradle`, `build.gradle.kts`, `CMakeLists.txt`, `Makefile`,
`Dockerfile`, `docker-compose.yml`, `docker-compose.yaml`, `compose.yml`,
`compose.yaml`.

Marcadores de lenguaje: `Cargo.toml` (Rust), `package.json`
(JavaScript/TypeScript), `tsconfig.json` (TypeScript), `pyproject.toml`,
`requirements.txt`, `setup.py` (Python), `go.mod` (Go), `pom.xml` (Java),
`build.gradle` (Java/Kotlin), `build.gradle.kts` (Kotlin), `CMakeLists.txt`,
`Makefile` (C/C++), `Gemfile` (Ruby), `composer.json` (PHP), `mix.exs`
(Elixir).

Marcadores de gestor: `Cargo.lock` (cargo), `package-lock.json` (npm),
`pnpm-lock.yaml` (pnpm), `yarn.lock` (yarn), `bun.lockb`/`bun.lock` (bun),
`poetry.lock` (poetry), `uv.lock` (uv), `Pipfile.lock` (pipenv),
`requirements.txt` (pip), `go.mod` (go modules), `Gemfile.lock` (bundler),
`composer.lock` (composer). Los valores se deduplican y ordenan.

Salida de texto:

```text
project: my-app
root: /path/to/my-app
languages: Rust
managers: cargo
markers: .git, Cargo.toml
```

Salida JSON:

```json
{
  "project": "my-app",
  "root": "/path/to/my-app",
  "languages": ["Rust"],
  "managers": ["cargo"],
  "markers": [".git", "Cargo.toml"]
}
```

Las listas vacías se muestran como `none` en texto. La ausencia de marcadores
produce un informe mínimo con código de salida `0`, no un error.

## `project doctor`

```text
xfetch dev project doctor [--json]
```

Agrega comprobaciones de salud en un único informe:

| Comprobación | Condición de éxito |
| --- | --- |
| `readme` | Existe un README en la raíz (`readme*` sin extensión o con `.md`, `.markdown`, `.rst`, `.txt`) |
| `license` | Existe un archivo raíz que empieza con `LICENSE`, `LICENCE` o `COPYING` |
| `gitignore` | `.gitignore` es un archivo |
| `editorconfig` | `.editorconfig` es un archivo |
| `ci` | Se detecta al menos un archivo de configuración de CI |
| `lockfile` | Existe al menos un lockfile conocido |

También lee los pins de toolchain (ver `tools toolchain`) y los compara con las
herramientas instaladas. `warnings` cuenta las comprobaciones fallidas más los
pins de toolchain desajustados o ausentes. La inspección del repositorio Git no
forma parte de `dev`; usa la capa `git` (`xfetch git status`).

La salida de texto empieza con `project:`, `root:` y `warnings:`, seguida de
líneas `[ok]`/`[warn]` y un bloque `toolchain:` opcional.

Salida JSON:

```json
{
  "project": "my-app",
  "root": "/path/to/my-app",
  "languages": ["Rust"],
  "managers": ["cargo"],
  "warnings": 1,
  "checks": [
    { "check": "readme", "status": "ok", "detail": "README.md" }
  ],
  "toolchain": [
    {
      "tool": "rust",
      "expected": "1.97.0",
      "source": "rust-toolchain.toml",
      "installed": "rustc 1.97.0",
      "matches": true
    }
  ]
}
```

Las entradas de `checks` siempre usan `status: "ok"` o `"warn"`. El comando
sale con `0` aunque haya advertencias.

## `project readme`

```text
xfetch dev project readme [--json]
```

Lee el README raíz (primera coincidencia ordenada llamada `readme*` con
extensión `md`, `markdown`, `rst`, `txt` o sin extensión) hasta 256 KiB y
comprueba:

- obligatorias: `title` (empieza con `#`), `install`, `usage`
  (`usage`, `getting started` o `quick start`), `license`;
- opcionales: `contributing`, `tests`, `badges`.

El comando es válido solo cuando pasan las cuatro comprobaciones obligatorias.
Si no existe README, informa `valid: false` con
`errors: ["no README file found"]` y sale con `2`.

Salida JSON (README encontrado):

```json
{
  "path": "/path/to/README.md",
  "valid": true,
  "checks": {
    "title": true,
    "install": true,
    "usage": true,
    "license": true,
    "contributing": false,
    "tests": false,
    "badges": false
  }
}
```

La salida de texto imprime la ruta del README y una línea `[ok]`/`[warn]` por
comprobación. El código de salida es `2` cuando `valid` es false.

## `project license`

```text
xfetch dev project license [--json]
```

Busca el archivo de licencia en la raíz (`LICENSE*`, `LICENCE*` o `COPYING*`),
lee hasta 16 KiB y detecta: `AGPL`, `LGPL`, `GPL`, `Apache-2.0`, `MPL-2.0`,
`MIT`, `BSD`, `ISC`, `Unlicense`.

Luego lee la licencia del manifiesto desde `Cargo.toml` (`package.license`) o,
si no existe, desde `package.json` (`license`). El resultado es inconsistente
solo cuando existen a la vez una licencia detectada y una del manifiesto y el
primer token del manifiesto (longitud mayor que dos) no aparece en el nombre de
la licencia detectada.

Salida JSON:

```json
{
  "license_file": "/path/to/LICENSE",
  "detected": "GPL",
  "manifest": "GPL-3.0-only",
  "consistent": true,
  "valid": true
}
```

`license_file`, `detected` y `manifest` pueden ser `null`. Los archivos
ausentes no son errores por sí solos; el comando sale con `2` solo cuando ambos
valores existen y son inconsistentes. La salida de texto imprime
`license file:`, `detected:`, `manifest:` y `consistent: yes|no`.

## `project editorconfig`

```text
xfetch dev project editorconfig [--json]
```

Si no existe `.editorconfig`, el comando devuelve válido con código `0` y
`note: "no .editorconfig"`. En caso contrario lee hasta 256 KiB y valida
(mediante `reviewers::editorconfig::validate`):

- el archivo empieza con `root = true` antes de cualquier sección;
- las cabeceras de sección usan `[nombre]` con nombre no vacío;
- las propiedades usan `clave = valor` dentro de una sección;
- valores conocidos: `indent_style` (`tab`, `space`), `end_of_line` (`lf`,
  `crlf`, `cr`), `charset` (`utf-8`, `utf-8-bom`, `latin1`, `utf-16be`,
  `utf-16le`), `trim_trailing_whitespace` e `insert_final_newline` (`true`,
  `false`), `indent_size`, `max_line_length` y `tab_width` (número o `tab`).

Los comentarios empiezan con `#` o `;`. Los errores incluyen número de línea
cuando corresponde.

Salida JSON:

```json
{
  "path": "/path/to/.editorconfig",
  "valid": false,
  "sections": 2,
  "errors": ["line 4: indent_style must be tab or space"]
}
```

Salida de texto: `ok: <ruta> (N section(s))` o `invalid: <ruta>` seguido de una
línea `- <error>` por problema. El código de salida es `2` cuando es inválido.

## `project structure`

```text
xfetch dev project structure [--json]
```

Comprueba los archivos esperados para el tipo de proyecto detectado:

- Siempre: `README`, `LICENSE`, `.gitignore`.
- Rust: `Cargo.toml`, `src/{main,lib}.rs`.
- JavaScript/TypeScript o TypeScript: `package.json`, `src/` o
  `index.{js,ts}`.
- Python: `pyproject.toml / requirements.txt`.
- Go: `go.mod`, `main.go` o `cmd/`.

Cada entrada es una ruta nombrada con un booleano `present`. Las entradas
ausentes se listan en `missing`.

Salida JSON:

```json
{
  "languages": ["Rust"],
  "checks": [
    { "path": "README", "present": true },
    { "path": "Cargo.toml", "present": true }
  ],
  "missing": [],
  "complete": true
}
```

La salida de texto imprime `[ok] <ruta>` o `[missing] <ruta>` por comprobación.
El código de salida es `0` cuando `complete` es true, si no `2`.

## `project gitignore`

```text
xfetch dev project gitignore [--json]
```

Lee el `.gitignore` raíz (vacío si falta) y sugiere patrones para los lenguajes
detectados:

| Ecosistema | Patrones sugeridos |
| --- | --- |
| `macOS` | `.DS_Store` |
| `generic` | `*.log` |
| `Rust` | `/target` |
| `Node` | `node_modules`, `.env` |
| `Python` | `__pycache__`, `.venv`, `*.pyc` |
| `JVM` | `build/`, `.gradle/` |
| `Go` | `*.test` |

`present` es true cuando existe `.gitignore`; `patterns` es el número de
entradas no vacías y no comentadas leídas. Cada sugerencia lleva su
`ecosystem` y si ya está presente. Siempre sale con `0`.

Salida JSON:

```json
{
  "present": true,
  "patterns": 2,
  "suggested": [
    { "pattern": "/target", "ecosystem": "Rust", "present": false }
  ],
  "missing": ["/target"]
}
```

## `project env`

```text
xfetch dev project env [--json]
```

Compara las claves de variables entre `.env`, `.env.example` y `.env.sample`
en la raíz del proyecto usando `reviewers::formats::env::keys`; los valores
nunca se imprimen. Cada archivo regular existente se lee hasta 256 KiB como
UTF-8 (los ausentes se ignoran; un archivo ilegible, demasiado grande o no
UTF-8 es un error).

La plantilla es el primer archivo presente en este orden: `.env.example`,
`.env.sample`, `.env`. Cada otro archivo presente se compara contra ella:
`missing` lista claves de la plantilla ausentes en ese archivo y `extra` lista
claves de ese archivo ausentes en la plantilla. Las claves son únicas en orden
de primera aparición; se omiten comentarios, líneas vacías, nombres inválidos y
líneas dentro de valores entrecomillados multilínea, y se acepta el prefijo
opcional `export `.

Salida JSON:

```json
{
  "template": ".env.example",
  "files": [
    { "path": ".env", "keys": 2 },
    { "path": ".env.example", "keys": 2 }
  ],
  "missing": [
    { "file": ".env", "key": "DATABASE_URL" }
  ],
  "extra": [
    { "file": ".env", "key": "LOCAL_ONLY" }
  ],
  "in_sync": false
}
```

Sin archivos env el informe es `template: null`, arreglos vacíos e
`"in_sync": true` más `"note": "no env files"`; la salida de texto imprime
`no .env, .env.example or .env.sample`. En caso contrario la salida de texto
imprime `template: <nombre>`, una línea `<nombre>: N key(s)` por archivo
presente y `in sync` o bloques `missing:`/`extra:` con entradas
`  <archivo>: <CLAVE>`. El comando siempre sale con `0` salvo errores de uso o
lectura.

## `project todo`

```text
xfetch dev project todo [--limit N] [--json]
```

Recorre el proyecto con el walker compartido (sin tope de archivos ni de
profundidad) y escanea archivos de texto UTF-8 legibles (omitiendo archivos con
un byte NUL en los primeros 4096 bytes) buscando `TODO`, `FIXME`, `HACK` y `XXX`
en ese orden de precedencia. Un marcador solo se reconoce si no está precedido
por un carácter alfanumérico ASCII o `_`. `--limit N` (o `--limit=N`) limita las
coincidencias recogidas; por defecto es ilimitado. No hay tope de tamaño por
archivo.

Salida JSON:

```json
{
  "scanned": 42,
  "matches": 1,
  "items": [
    {
      "file": "src/main.rs",
      "line": 12,
      "marker": "TODO",
      "text": "// TODO: remove this"
    }
  ]
}
```

`text` es la línea recortada truncada a 200 caracteres. `scanned` es el número
de archivos recorridos y `matches` es el número de elementos listados tras
`--limit`. La salida de texto lista `file:line: [MARKER] text`, o informa que no
se encontraron marcadores con el número de archivos escaneados. El código de
salida es `0` tanto si hay marcadores como si no; un `--limit` inválido sale con
`2`.

## `project scripts`

```text
xfetch dev project scripts [ruta] [--json] [--type <lista>] [--limit N] [--glyphs|--no-glyphs]
```

Lista archivos script detectados por nombre especial, extensión o shebang.

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `[ruta]` | directorio | raíz del proyecto | Como máximo un directorio posicional; debe existir y ser directorio |
| `--json` | flag | off | Imprime JSON |
| `--type <lista>` | claves de tipo separadas por coma | todas | También acepta `--type=<lista>`; lista vacía o tipo desconocido es error |
| `--limit N` | entero | ilimitado | También acepta `--limit=N`; limita los scripts listados (ilimitado por defecto, sin recorte máximo) |
| `--glyphs` | flag | on | Muestra un glifo Nerd Font antes de cada nombre |
| `--no-glyphs` | flag | off | Oculta glifos en la salida de texto |

Claves de tipo canónicas y alias aceptados:

| Clave de tipo | Alias |
| --- | --- |
| `sh` | `shell` |
| `ps1` | `powershell`, `pwsh` |
| `bat` | `batch`, `cmd` |
| `vbs` | `vbscript` |
| `python` | `py` |
| `ruby` | `rb` |
| `node` | `js`, `ts`, `javascript`, `typescript` |
| `php` | |
| `perl` | `pl` |
| `lua` | |
| `nu` | `nushell` |
| `r` | |
| `julia` | `jl` |
| `tcl` | `expect` |
| `awk` | |
| `sed` | |
| `applescript` | |
| `script` | `other` |

Orden de detección:

1. Los nombres especiales `Rakefile` y `Gemfile` se detectan como `ruby`.
2. Las extensiones conocidas se detectan por tipo; por ejemplo `sh`, `bash`,
   `zsh`, `ksh`, `dash`, `csh`, `tcsh`, `fish` corresponden a `sh`; `js`,
   `mjs`, `cjs`, `ts`, `mts`, `cts` a `node`; `py`, `pyw` a `python`; `ps1`,
   `psm1`, `psd1` a `ps1`; `bat`, `cmd` a `bat`; `vbs`, `vbe` a `vbs`; `rb`,
   `rake` a `ruby`; `pl`, `pm` a `perl`; `tcl`, `exp`, `expect` a `tcl`;
   `applescript`, `scpt`, `command` a `applescript`. Las extensiones restantes
   corresponden a `php`, `lua`, `nu`, `r`, `jl` (`julia`), `awk` y `sed`.
3. Los archivos con extensión desconocida se leen hasta 256 bytes; una primera
   línea que empieza con `#!` se registra como `interpreter` (truncada a 120
   caracteres) y se clasifica por su programa (incluidos envoltorios
   `/usr/bin/env` y sufijos de versión del intérprete). Un programa shebang
   desconocido corresponde a `script`.

Los archivos que no coinciden con nombre/extensión conocidos ni con shebang se
omiten. Los resultados se ordenan por ruta relativa y se truncan a `--limit`
cuando se indica. No hay tope de recolección de scripts y el walk compartido
del proyecto no tiene tope de archivos ni de profundidad; `scanned` cubre todos
los archivos recorridos.

Glifos: `sh`, `nu`, `script` usan U+F120; `ps1`, `bat`, `vbs` U+F17A; `python`
U+F3E2; `ruby` U+F3A5; `node` U+F3D3; `php` U+F457; `r` U+F4F7;
`applescript` U+F179; `perl`, `lua`, `julia`, `tcl`, `awk`, `sed` U+F121.

Salida de texto (con `--no-glyphs`):

```text
2 script file(s) in 18 files scanned

deploy.sh
  scripts/deploy.sh
setup.sh
  setup.sh
```

Sin scripts: `no script files found (N files scanned)`.

Salida JSON:

```json
{
  "scanned": 18,
  "count": 1,
  "scripts": [
    {
      "name": "deploy.sh",
      "path": "scripts/deploy.sh",
      "type": "sh",
      "interpreter": null,
      "glyph": "\uf120"
    }
  ]
}
```

`path` es relativo a la raíz escaneada. `interpreter` es la línea shebang solo
cuando el tipo se detectó por shebang; en caso contrario es `null`. Sale con
`2` por errores de uso: ruta que no es directorio, opción desconocida,
`--limit` inválido, valor faltante para `--type`/`--limit`, tipo de script
desconocido o dos rutas posicionales.

## `project languages`

```text
xfetch dev project languages [ruta] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
```

Cuenta archivos, bytes y líneas por lenguaje.

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `[ruta]` | directorio | raíz del proyecto | Como máximo un directorio posicional; debe existir y ser directorio |
| `--primary` | flag | off | Muestra solo el lenguaje predominante (ignora `--limit`) |
| `--json` | flag | off | Imprime JSON |
| `--limit N` | entero | ilimitado | También acepta `--limit=N`; limita los lenguajes listados (ilimitado por defecto, sin recorte máximo) |
| `--glyphs` | flag | on | Muestra un glifo Nerd Font por lenguaje |
| `--no-glyphs` | flag | off | Oculta glifos en la salida de texto |

Los lenguajes se clasifican primero por nombre especial y luego por extensión.
Nombres especiales: `Dockerfile`, `Dockerfile.*`, `Dockerfile-*` (Dockerfile);
`CMakeLists.txt` (CMake); `Makefile`, `GNUmakefile`, `BSDMakefile` (Makefile);
`Rakefile`, `Gemfile`, `Vagrantfile`, `Fastfile`, `Podfile` (Ruby);
`.bashrc`, `.bash_profile`, `.bash_login`, `.profile`, `.zshrc`, `.zshenv`,
`.zprofile`, `.kshrc` (Shell).

Extensiones por lenguaje:

| Lenguaje (clave) | Extensiones |
| --- | --- |
| Rust (`rust`) | `rs` |
| Python (`python`) | `py`, `pyw`, `pyi` |
| JavaScript (`javascript`) | `js`, `mjs`, `cjs`, `jsx` |
| TypeScript (`typescript`) | `ts`, `mts`, `cts`, `tsx` |
| Go (`go`) | `go` |
| C (`c`) | `c`, `h` |
| C++ (`cpp`) | `cpp`, `cc`, `cxx`, `hpp`, `hh`, `hxx`, `h++`, `c++` |
| C# (`csharp`) | `cs` |
| Java (`java`) | `java` |
| Kotlin (`kotlin`) | `kt`, `kts` |
| Swift (`swift`) | `swift` |
| Ruby (`ruby`) | `rb`, `rake`, `gemspec` |
| PHP (`php`) | `php` |
| Shell (`shell`) | `sh`, `bash`, `zsh`, `fish`, `ksh`, `dash`, `csh`, `tcsh` |
| HTML (`html`) | `html`, `htm`, `xhtml` |
| CSS (`css`) | `css`, `scss`, `sass`, `less`, `styl`, `stylus` |
| Lua (`lua`) | `lua` |
| Haskell (`haskell`) | `hs`, `lhs` |
| Zig (`zig`) | `zig` |
| Elixir (`elixir`) | `ex`, `exs` |
| Dart (`dart`) | `dart` |
| R (`r`) | `r`, `rmd` |
| Scala (`scala`) | `scala`, `sc` |
| JSON (`json`) | `json`, `jsonc`, `json5` |
| YAML (`yaml`) | `yml`, `yaml` |
| TOML (`toml`) | `toml` |
| Markdown (`markdown`) | `md`, `mdx`, `markdown` |
| XML (`xml`) | `xml`, `xsd`, `xsl`, `xslt`, `svg` |
| SQL (`sql`) | `sql` |
| Dockerfile (`dockerfile`) | `dockerfile` (más los nombres especiales de arriba) |
| Makefile (`makefile`) | `mk` (más los nombres especiales de arriba) |
| CMake (`cmake`) | `cmake` (más `CMakeLists.txt`) |

Las líneas se cuentan para cada archivo reconocido no binario mayor que 0 bytes,
omitiendo archivos con un byte NUL en los primeros 4096 bytes; no hay
presupuesto de lectura por archivo ni total. Los bytes y conteos de archivos
siguen incluyendo todos los archivos reconocidos. El orden es bytes descendente,
luego archivos descendente, luego clave ascendente. `percent` es la proporción
de bytes totales redondeada a un decimal.

Salida de texto (con `--no-glyphs`):

```text
1 language(s) in 3 files  (1.2 KiB, 42 lines)

Rust     1.2 KiB  100.0%  3 files  42 lines
```

Sin lenguajes detectados: `no languages detected (N files scanned)`.

Salida JSON:

```json
{
  "scanned": 18,
  "count": 2,
  "total_files": 3,
  "total_bytes": 1234,
  "total_lines": 42,
  "languages": [
    {
      "name": "Rust",
      "key": "rust",
      "glyph": "\ue7a8",
      "files": 3,
      "bytes": 1234,
      "lines": 42,
      "percent": 100.0
    }
  ]
}
```

`count` es el número de elementos listados tras `--primary`/`--limit`, mientras
que `total_*` cubre todos los lenguajes detectados. Sale con `2` por errores de
uso: ruta que no es directorio, opción desconocida, `--limit` inválido, valor
faltante para `--limit` o dos rutas posicionales.

## `project frameworks`

```text
xfetch dev project frameworks [ruta] [--primary] [--kind <lista>] [--limit N] [--glyphs|--no-glyphs] [--json]
```

Detecta frameworks y herramientas a partir de manifiestos y nombres de archivo
de configuración.

| Argumento / opción | Valores | Por defecto | Notas |
| --- | --- | --- | --- |
| `[ruta]` | directorio | raíz del proyecto | Como máximo un directorio posicional; debe existir y ser directorio |
| `--primary` | flag | off | Muestra solo el primer framework tras filtrar y ordenar |
| `--json` | flag | off | Imprime JSON |
| `--kind <lista>` | tipos separados por coma | todos | También acepta `--kind=<lista>`; lista vacía o tipo desconocido es error |
| `--limit N` | entero | ilimitado | También acepta `--limit=N`; limita los frameworks listados (ilimitado por defecto, sin recorte máximo) |
| `--glyphs` | flag | on | Muestra un glifo Nerd Font por framework |
| `--no-glyphs` | flag | off | Oculta glifos en la salida de texto |

Tipos: `frontend`, `backend`, `mobile`, `desktop`, `ml`, `ui`, `build`,
`testing`. Glifos por tipo: frontend U+E736, backend U+F233, mobile U+F3CD,
desktop U+F108, ml U+F1C0, ui U+F1FC, build U+F085, testing U+F0AD. Una entrada
de framework puede sobrescribir el glifo de su tipo (por ejemplo React, Vue.js,
Angular y Android).

Manifiestos analizados para dependencias:

| Manifiesto | Secciones leídas |
| --- | --- |
| `package.json` | `dependencies`, `devDependencies`, `peerDependencies`, `optionalDependencies` |
| `composer.json` | `require`, `require-dev` |
| `Cargo.toml` | tablas de dependencias |
| `pyproject.toml` | dependencias del proyecto y grupos de tool/dependencias |
| `requirements.txt`, `*-requirements.txt`, `requirements-*.txt` | líneas de requisitos |
| `go.mod` | entradas `require` |
| `Gemfile` | declaraciones de gemas |

Los manifiestos heurísticos (`pom.xml`, `build.gradle`, `build.gradle.kts`,
`pubspec.yaml`, `mix.exs`, `*.csproj`, `Package.swift`) se buscan por tokens
del catálogo en el texto en minúsculas. Los patrones de configuración coinciden
con el nombre de archivo en minúsculas cuando es igual al patrón o empieza por
él (por ejemplo `next.config.`, `vite.config.`, `tailwind.config.`,
`tauri.conf.json`, `components.json`).

Entradas del catálogo detectables por tipo:

| Tipo | Frameworks |
| --- | --- |
| `frontend` | React, Next.js, Vue.js, Nuxt, Angular, Svelte, SvelteKit, Astro, SolidJS, Preact, Remix, Ember, Blazor |
| `backend` | Axum, Actix Web, Rocket, Warp, Express, Fastify, Koa, NestJS, Hono, Django, Flask, FastAPI, Gin, Echo, Fiber, Chi, GORM, Spring Boot, Quarkus, Micronaut, Laravel, Symfony, Rails, Sinatra, Phoenix, Vapor, ASP.NET Core |
| `mobile` | React Native, Expo, Flutter, Ionic, Android, .NET MAUI |
| `desktop` | Electron, Tauri, Bevy, egui, JavaFX |
| `ml` | PyTorch, TensorFlow, scikit-learn, Streamlit |
| `ui` | Tailwind CSS, Bootstrap, Material UI, Chakra UI, Ant Design, shadcn/ui |
| `build` | Vite, Webpack, Rollup, esbuild, Nx, Turborepo |
| `testing` | pytest, Jest, Vitest, Playwright, Cypress, RSpec, JUnit |

Cada framework conserva sus fuentes: ruta de manifiesto o configuración, `kind`
de fuente (`manifest` o `config`) y versión opcional. Una versión distinta se
muestra como texto, varias versiones distintas como `multiple`, y ninguna como
`null` (`-` en texto). La evidencia en texto es la primera ruta de origen, o
`<ruta> (+N more)` cuando hay varias fuentes, tras ordenar por ruta y luego
tipo. Los frameworks se ordenan por orden de tipo, luego cantidad de fuentes
descendente, luego nombre.

Salida de texto (con `--no-glyphs`):

```text
2 framework(s) in 1 manifest(s)  (4 files scanned)

React      frontend  19.0.0  package.json
Vite       build     6.0.0   package.json (+1 more)
```

Sin detecciones: `no frameworks detected (N files scanned)`.

Salida JSON:

```json
{
  "scanned": 4,
  "manifests": 1,
  "count": 1,
  "frameworks": [
    {
      "name": "React",
      "key": "react",
      "kind": "frontend",
      "glyph": "\ue7ba",
      "version": "19.0.0",
      "sources": [
        { "path": "package.json", "kind": "manifest", "version": "19.0.0" }
      ]
    }
  ]
}
```

`manifests` cuenta los archivos de manifiesto reconocidos durante el escaneo.
Sale con `2` por errores de uso: ruta que no es directorio, opción desconocida,
`--limit` inválido, valor faltante para `--limit`/`--kind`, tipo desconocido o
dos rutas posicionales.

## `project size`

```text
xfetch dev project size [--limit N] [--json]
```

Muestra los archivos más grandes y directorios de primer nivel por bytes usando
el walk del proyecto (sin tope de archivos ni de profundidad). `--limit N` (o
`--limit=N`, ilimitado por defecto) limita ambas listas sin recorte máximo. La
suma de tamaños de todos los archivos recorridos se informa en `total_bytes`.

La salida de texto usa tamaños binarios legibles (`B`, `KiB`, `MiB`, `GiB`,
`TiB`) y las secciones `largest files:` y `largest directories:`.

Salida JSON:

```json
{
  "files": 42,
  "total_bytes": 1048576,
  "top_files": [
    { "path": "src/main.rs", "size_bytes": 2048 }
  ],
  "top_dirs": [
    { "path": "src", "size_bytes": 8192 }
  ]
}
```

Los directorios de primer nivel se agrupan por el primer componente de la ruta
relativa. Un `--limit` inválido sale con `2`.

## `project container`

```text
xfetch dev project container [--json]
```

Detecta configuración de contenedores en la raíz del proyecto:

- archivos raíz cuyo nombre empieza con `Dockerfile` o termina con
  `.Dockerfile`; para cada uno registra `stages` (número de líneas `FROM`),
  `base_images` (argumentos de imagen de `FROM`), `expose` (argumentos de
  `EXPOSE`), `user` (último valor de `USER` o `null`) y `has_cmd` (`CMD` o
  `ENTRYPOINT` presente);
- archivos Compose: `docker-compose.yml`, `docker-compose.yaml`, `compose.yml`,
  `compose.yaml`;
- `devcontainer`: `.devcontainer/devcontainer.json` o `devcontainer.json`;
- `dockerignore`: `.dockerignore`.

Salida JSON:

```json
{
  "dockerfiles": [
    {
      "path": "Dockerfile",
      "stages": 1,
      "base_images": ["rust:1.97"],
      "expose": ["8080"],
      "user": "app",
      "has_cmd": true
    }
  ],
  "compose": ["compose.yaml"],
  "devcontainer": false,
  "dockerignore": true
}
```

La salida de texto es `no container configuration found` cuando no hay
Dockerfiles ni Compose; si no, lista resúmenes de Dockerfile, archivos compose
y los booleanos `.dockerignore`/`devcontainer`. Siempre sale con `0` salvo
argumentos de uso inválidos.

## `project ports`

```text
xfetch dev project ports [--json]
```

Lista puertos expuestos o publicados por archivos de contenedor en la raíz del
proyecto:

- Dockerfiles cuyo nombre empieza con `Dockerfile` o termina con
  `.Dockerfile` (ordenados por ruta), emitiendo cada argumento de `EXPOSE`;
- archivos Compose en este orden fijo: `docker-compose.yml`,
  `docker-compose.yaml`, `compose.yml`, `compose.yaml`, emitiendo entradas de
  las listas `ports:` de cada servicio: cadenas cortas (por ejemplo
  `"8080:80"`) y valores `target:` de formato largo.

Las entradas se emiten en orden de escaneo (primero Dockerfiles, luego Compose).
`source` es el nombre relativo del archivo, `kind` es `dockerfile` o `compose`,
`service` es el nombre del servicio Compose o `null` para Dockerfiles, y `port`
es la cadena de puerto tal como está escrita, sin comillas. Los archivos
malformados o ilegibles se omiten; los ausentes no son error.

Salida JSON:

```json
{
  "ports": [
    { "source": "Dockerfile", "kind": "dockerfile", "service": null, "port": "8080" },
    { "source": "compose.yaml", "kind": "compose", "service": "web", "port": "8080:80" },
    { "source": "compose.yaml", "kind": "compose", "service": "db", "port": "5432" }
  ]
}
```

La salida de texto imprime una línea `source: port (service)` por entrada,
omitiendo ` (service)` cuando service es `null`, o
`no exposed or published ports found`. Sale con `0` haya o no puertos; sale con
`2` solo por errores de uso.

## `project workspace`

```text
xfetch dev project workspace [--json]
```

Descubre workspaces Cargo, Node (npm/pnpm/yarn), Go y Python (uv/Poetry) en la
raíz del proyecto:

| Ecosistema | Declaración raíz | Manifiesto de miembro | Campos del miembro |
| --- | --- | --- | --- |
| `cargo` | `Cargo.toml` `[workspace].members` | `Cargo.toml` | `[package].name`, `[package].version` |
| `node` (npm/pnpm/yarn) | `package.json` `workspaces` (array u objeto `packages`) | `package.json` | `name`, `version` |
| `go` | rutas `use` de `go.work` (valor único o bloque `use (...)`) | `go.mod` | `module` como `name`, directiva `go` como `version` |
| `python` (uv/Poetry) | `pyproject.toml` `[tool.uv.workspace].members` y `[tool.poetry] packages` (`include`/`from` o entradas string) | `pyproject.toml` | `[project].name`/`version` o `[tool.poetry].name`/`version` |

Los patrones de miembro aceptan rutas relativas exactas y globs `prefijo/*`
(directorios hijos inmediatos que contienen el manifiesto del ecosistema); los
patrones se recortan y se ignora un `./` inicial. Los manifiestos de miembro
ilegibles o no parseables se omiten. Los miembros se ordenan por `path`
relativo, luego `ecosystem`, luego `name`; `ecosystems` lista los ecosistemas de
workspace detectados en orden de descubrimiento (Cargo, Node, Go, Python).

Las versiones de dependencias alimentan la detección de duplicados desde:

- `dependencies`, `dev-dependencies` y `build-dependencies` de miembros Cargo
  (string o tabla con `version`), más paquetes duplicados en un `Cargo.lock`
  raíz;
- `dependencies`, `devDependencies`, `peerDependencies` y
  `optionalDependencies` de miembros Node;
- entradas `require` de miembros Go (formato único o en bloque, versiones `v`);
- `[project].dependencies` y `[tool.poetry].dependencies` de Python
  (excluyendo `python`).

`duplicate_versions` fusiona esas fuentes por `(ecosystem, nombre de
dependencia)` y lista las entradas ordenadas por `ecosystem` y luego `name` con
más de una versión distinta, cada una con `versions` ordenadas.

Salida JSON cuando existe workspace:

```json
{
  "is_workspace": true,
  "ecosystems": ["cargo", "node"],
  "members": [
    { "path": "crates/api", "name": "api", "version": "0.1.0", "ecosystem": "cargo" },
    { "path": "packages/ui", "name": "@app/ui", "version": "1.2.0", "ecosystem": "node" }
  ],
  "duplicate_versions": [
    { "ecosystem": "cargo", "name": "syn", "versions": ["1.0.109", "2.0.90"] },
    { "ecosystem": "node", "name": "left-pad", "versions": ["1.0.0", "2.0.0"] }
  ]
}
```

Salida de texto:

```text
ecosystems: cargo, node
workspace members: 2
  crates/api (api 0.1.0, cargo)
  packages/ui (@app/ui 1.2.0, node)
duplicate dependency versions:
  cargo syn: 1.0.109, 2.0.90
  node left-pad: 1.0.0, 2.0.0
```

La salida de texto lista `ecosystems: ...`, `workspace members: N`, una línea
`  path (name version, ecosystem)` por miembro y luego
`no duplicate dependency versions` o `duplicate dependency versions:` con
líneas `  ecosystem name: versions`. Sin workspace, el texto es
`not a workspace` y el JSON tiene `is_workspace: false` con arreglos
`ecosystems`, `members` y `duplicate_versions` vacíos. Sale con `0` para proyectos que no son
workspace y con `2` por errores de uso, `Cargo.toml`, `package.json` o
`pyproject.toml` raíz malformados, o un archivo raíz de workspace ilegible.

## `project deps`

```text
xfetch dev project deps [--json]
```

Resume lockfiles en la raíz del proyecto:

| Gestor | Archivo | `entries` |
| --- | --- | --- |
| `cargo` | `Cargo.lock` | número de entradas `[[package]]` |
| `npm` | `package-lock.json` | tamaño del objeto `packages`, si no `dependencies`, si no conteo dev + prod |
| `pnpm` | `pnpm-lock.yaml` | líneas que empiezan con dos espacios y `/` o `'` |
| `yarn` | `yarn.lock` | líneas no indentadas que terminan con `:` |
| `poetry` | `poetry.lock` | líneas `[[package]]` |
| `uv` | `uv.lock` | líneas `[[package]]` |
| `pip` | `requirements.txt` | líneas no vacías y no comentadas |
| `go` | `go.sum` | líneas no vacías |
| `bundler` | `Gemfile.lock` | `null` (`?` en texto) |
| `composer` | `composer.lock` | conteo de paquetes (`packages`, `dependencies` o dev + prod) |

`mixed` es true cuando existe más de un lockfile de gestor.

Salida JSON:

```json
{
  "managers": [
    { "manager": "cargo", "file": "Cargo.lock", "entries": 42 }
  ],
  "mixed": false
}
```

La salida de texto imprime una fila por gestor o `no lockfiles found`, más
`warning: multiple ecosystems with lockfiles` cuando `mixed` es true. Siempre
sale con `0`.

## `project ci`

```text
xfetch dev project ci [--json]
```

Detecta archivos de configuración de CI: `.gitlab-ci.yml`,
`.circleci/config.yml`, `azure-pipelines.yml`, `Jenkinsfile`, `.travis.yml`,
`bitbucket-pipelines.yml`, `.drone.yml` y `.github/workflows/*.yml` / `*.yaml`.
Para workflows de GitHub extrae `name` (primera línea `name:`) y `triggers`
(valor inline de `on:` o claves de primer nivel indentadas).

Salida JSON:

```json
{
  "files": [".github/workflows/ci.yml"],
  "workflows": [
    {
      "path": ".github/workflows/ci.yml",
      "name": "CI",
      "triggers": ["push", "pull_request"]
    }
  ]
}
```

La salida de texto empieza con `CI configs: N`, lista los archivos y agrega
`  <ruta> -> <nombre> [trigger, ...]` para workflows con nombre. Sin archivos
imprime `no CI configuration found`. Siempre sale con `0`.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [project en inglés](../../en/features/project.md)
