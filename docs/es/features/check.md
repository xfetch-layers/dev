# feature check

[English](../../en/features/check.md)

Detecta formatters, linters y tests del proyecto y opcionalmente los ejecuta.
Por defecto el comando solo informa los comandos detectados; `--run` ejecuta
los comandos disponibles sin instalar nada.

## Morfología de comandos

```text
xfetch dev check [--list] [--run] [--json]
```

Opciones:

| Opción | Descripción |
| --- | --- |
| `--list` | Informa los comandos detectados sin ejecutarlos (modo por defecto) |
| `--run` | Ejecuta cada comando detectado cuyo programa está disponible en `PATH` |
| `--json` | Imprime un objeto JSON |
| `-h`, `--help` | Imprime la ayuda del comando |

`--list` y `--run` se procesan en orden de argumentos, por lo que gana el
último. Argumentos desconocidos salen con `2`. La raíz del proyecto es el
directorio de trabajo del `LayerRequest`; los comandos se ejecutan desde ese
directorio.

## Matriz de detección

| Marcador de proyecto | Comandos detectados |
| --- | --- |
| `Cargo.toml` | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| `package.json` con `scripts` | `lint`, `typecheck`, `test`, `build` que existan en `scripts`, ejecutados como `<gestor> run <script>` |
| `pyproject.toml` con `[tool.ruff]` | `ruff check .` |
| `pyproject.toml` con `[tool.pytest]` | `pytest` |
| `Makefile` con target `check:` | `make check` |
| `go.mod` | `gofmt -l .`, `go vet ./...`, `go test ./...` |
| `Justfile`, `justfile` o `.justfile` que define `check` | `just check` |
| `Taskfile.yml`/`.yaml` o `taskfile.yml`/`.yaml` que define `check` | `task check` |
| `build.gradle` o `build.gradle.kts` | `gradle check` |
| `pom.xml` | `mvn test` |
| `CMakeLists.txt` con `build/CMakeCache.txt` | `cmake --build build` |

En proyectos Node el gestor se elige por lockfiles en este orden:
`pnpm-lock.yaml` → `pnpm`; `yarn.lock` → `yarn`; `bun.lockb` o `bun.lock` →
`bun`; si no `npm`. Solo se consideran comandos detectados; no se instala nada.

## Comportamiento y salida

Si no se detectan comandos, la salida de texto es
`no known formatter, linter or test command detected` y la salida JSON es
`{ "commands": [] }`; el código de salida es `0`.

Para cada comando detectado el informe incluye:

- `label`, `program`, `args` y `available` (si el programa existe en `PATH`);
- con `--run` y un programa disponible, la entrada también incluye `ran: true`,
  `success: true|false` y, cuando no está vacío, `stderr` (la salida capturada
  se acota a 96 KiB).

El estado por comando en el informe de texto es `available` o `missing` en modo
solo informe, y `ok`, `failed` o `missing` con `--run`. Los comandos fallidos
imprimen su `stderr` después de la línea de estado.

Salida JSON:

```json
{
  "commands": [
    {
      "label": "cargo test",
      "program": "cargo",
      "args": ["test"],
      "available": true,
      "ran": true,
      "success": false,
      "stderr": "test result: FAILED"
    }
  ]
}
```

El código de salida es `0` al informar o cuando todos los comandos ejecutados
tienen éxito; `2` cuando se da `--run` y algún comando falla.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [check en inglés](../../en/features/check.md)
