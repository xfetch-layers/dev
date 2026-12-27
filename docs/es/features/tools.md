# feature tools

[English](../../en/features/tools.md)

Versiones de herramientas instaladas, datos del entorno y comprobación de pins
de toolchain. Solo lectura y offline.

## Morfología de comandos

```text
xfetch dev tools [versions|list] [--json]
xfetch dev tools versions [--json]
xfetch dev tools list [--json]
xfetch dev tools env [--json]
xfetch dev tools path [nombre...] [--json]
xfetch dev tools paths [nombre...] [--json]
xfetch dev tools toolchain [--json]
```

`xfetch dev tools` sin subcomando es el comando `versions` por defecto. `list`
es alias de `versions` y `paths` es alias de `path`. Si el primer argumento
empieza con `-`, se reenvía a `versions`, por lo que `xfetch dev tools --json`
funciona.

Formas de ayuda:

- `xfetch dev tools --help` (o `-h`, `help`) muestra la ayuda de la feature.
- `xfetch dev tools <comando> --help` muestra la ayuda del comando.

Todos los subcomandos aceptan `-h`/`--help` y `--json`. Opciones o subcomandos
desconocidos salen con `2`. `toolchain` no recibe rutas; los archivos de pins se leen
desde la raíz del proyecto resuelta a partir del directorio de trabajo del
`LayerRequest`.

## `tools` / `tools versions` / `tools list`

```text
xfetch dev tools [versions|list] [--json]
```

Ejecuta una lista fija de comandos de versión e informa la primera línea no
vacía de la salida (primero stdout, luego stderr):

| Herramienta | Comando |
| --- | --- |
| `rustc` | `rustc --version` |
| `cargo` | `cargo --version` |
| `git` | `git --version` |
| `node` | `node --version` |
| `npm` | `npm --version` |
| `pnpm` | `pnpm --version` |
| `yarn` | `yarn --version` |
| `python3` | `python3 --version` |
| `pip3` | `pip3 --version` |
| `go` | `go version` |
| `java` | `java -version` |
| `docker` | `docker --version` |
| `make` | `make --version` |
| `cmake` | `cmake --version` |
| `bun` | `bun --version` |
| `deno` | `deno --version` |
| `uv` | `uv --version` |
| `rustup` | `rustup --version` |
| `terraform` | `terraform version` |
| `kubectl` | `kubectl version --client` |
| `helm` | `helm version --short` |
| `podman` | `podman --version` |
| `just` | `just --version` |
| `task` | `task --version` |
| `shellcheck` | `shellcheck --version` |

Las herramientas ausentes, las que no se pueden lanzar y los comandos que
terminan con error (por ejemplo el stub `/usr/bin/java` de macOS sin runtime de
Java) aparecen como `not found` en texto y `null` en JSON. Las herramientas
ausentes nunca hacen fallar el comando.

Salida de texto:

```text
rustc: rustc 1.97.0 (abc123 2026-01-01)
cargo: cargo 1.97.0
git: git version 2.56.1
node: not found
```

La salida JSON es un objeto indexado por todos los nombres de herramienta de
arriba; los valores son strings o `null`.

```json
{
  "rustc": "rustc 1.97.0 (abc123 2026-01-01)",
  "cargo": "cargo 1.97.0",
  "git": "git version 2.56.1",
  "node": null
}
```

Sale con `0` salvo argumentos de uso inválidos.

## `tools env`

```text
xfetch dev tools env [--json]
```

Resume datos del entorno sin imprimir valores secretos:

| Campo | Origen |
| --- | --- |
| `os` | SO objetivo de Rust (`std::env::consts::OS`) |
| `arch` | Arquitectura objetivo de Rust |
| `family` | Familia objetivo de Rust |
| `shell` | `SHELL` o `null` |
| `terminal` | `TERM` o `null` |
| `lang` | `LANG` o `null` |
| `lc_all` | `LC_ALL` o `null` |
| `timezone` | `TZ` o `null` |
| `ci` | Detección de proveedor CI (abajo) |
| `path_entries` | Número de entradas en `PATH` |
| `secret_env_vars` | Cantidad de nombres de variables de entorno no vacías que contienen `KEY`, `TOKEN`, `SECRET`, `PASS`, `CREDENTIAL` o `AUTH` (sin distinguir mayúsculas); nunca se imprimen nombres ni valores |

La detección de CI comprueba, en orden: `GITHUB_ACTIONS` (`github`),
`GITLAB_CI` (`gitlab`), `CIRCLECI` (`circleci`), `TRAVIS` (`travis`),
`JENKINS_URL` (`jenkins`), `BUILDKITE` (`buildkite`), `TF_BUILD` (`azure`),
`DRONE` (`drone`), luego `CI=true` o `CI=1` (`unknown`), si no `local`.

Salida de texto:

```text
os: linux (x86_64, unix)
shell: /usr/bin/zsh
terminal: xterm-256color
lang: en_US.UTF-8
lc_all: unset
timezone: unset
ci: local
path entries: 12
secret-like env vars set: 3
```

Salida JSON:

```json
{
  "os": "linux",
  "arch": "x86_64",
  "family": "unix",
  "shell": "/usr/bin/zsh",
  "terminal": "xterm-256color",
  "lang": "en_US.UTF-8",
  "lc_all": null,
  "timezone": null,
  "ci": "local",
  "path_entries": 12,
  "secret_env_vars": 3
}
```

Sale con `0` salvo argumentos de uso inválidos.

## `tools path`

```text
xfetch dev tools path [nombre...] [--json]
xfetch dev tools paths [nombre...] [--json]
```

`paths` es alias de `path`. Localiza cada ejecutable indicado (por defecto: todas las herramientas de la
tabla de versiones) en las entradas de `PATH`, conservando solo archivos
ejecutables. Las instalaciones duplicadas se marcan.

La salida de texto imprime `name: path`, `name: not found` o `name: N matches`
seguido de cada ruta, y luego una línea `duplicates: N`. El JSON devuelve
entradas en `tools` con `name`, `paths` y `duplicate`, más un contador
`duplicates`. Sale con `0` salvo argumentos inválidos.

## `tools toolchain`

```text
xfetch dev tools toolchain [--json]
```

Lee pins de toolchain desde la raíz del proyecto y los compara con las
herramientas instaladas:

| Fuente del pin | Herramienta | Valor |
| --- | --- | --- |
| `rust-toolchain.toml` | `rust` | `toolchain.channel` |
| `rust-toolchain` | `rust` | primera línea no vacía (se usa cuando `rust-toolchain.toml` no tiene channel) |
| `.nvmrc`, `.node-version` | `node` | primera línea no vacía |
| `.python-version` | `python` | primera línea no vacía |
| `.ruby-version` | `ruby` | primera línea no vacía |
| `.tool-versions` | plugin mapeado | segundo campo separado por espacios por línea; `nodejs`→`node`, `python`→`python`, `golang`→`go`, `ruby`→`ruby`, `rust`→`rust`, cualquier otro→`other` |
| `go.mod` | `go` | primera línea que empieza con `go ` |
| `package.json` | `node` | `engines.node` |

Las versiones instaladas vienen de `rustc --version`, `node --version`,
`python3 --version`, `ruby --version` y `go version`. Un pin coincide cuando la
versión esperada normalizada (recortada, sin `v` inicial, en minúsculas) está
contenida en la salida instalada en minúsculas, o cuando alguna parte numérica
o con puntos de la versión esperada está contenida en la salida instalada. Las
herramientas ausentes o los pins sin coincidencia cuentan como desajustes; el
comando igualmente sale con `0`.

Salida de texto (sin pins):

```text
no pinned toolchain files found
```

Salida de texto (con pins):

```text
pinned tools: 2  mismatches: 1

rust     expected 1.97.0        installed rustc 1.97.0 (...)     ok         (rust-toolchain.toml)
node     expected 22            installed not found              mismatch   (.nvmrc)
```

Salida JSON:

```json
{
  "pins": 2,
  "mismatches": 1,
  "toolchain": [
    {
      "tool": "rust",
      "expected": "1.97.0",
      "source": "rust-toolchain.toml",
      "installed": "rustc 1.97.0 (...)",
      "matches": true
    },
    {
      "tool": "node",
      "expected": "22",
      "source": ".nvmrc",
      "installed": null,
      "matches": false
    }
  ]
}
```

Sale con `0` aunque haya desajustes; el uso inválido sale con `2`.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [tools en inglés](../../en/features/tools.md)
