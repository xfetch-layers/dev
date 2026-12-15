# feature summary

[English](../../en/features/summary.md)

Resumen en una sola llamada del proyecto actual y de herramientas clave
instaladas.

## Morfología de comandos

```text
xfetch dev summary [--json]
```

Opciones:

| Opción | Descripción |
| --- | --- |
| `--json` | Imprime un objeto JSON con `project` y `tools` |
| `-h`, `--help` | Imprime la ayuda del comando |

Argumentos desconocidos salen con `2`. La raíz del proyecto es el directorio de
trabajo del `LayerRequest`.

## Comportamiento

- Reutiliza la misma detección de proyecto de solo lectura que
  `project` / `project detect`: nombre del proyecto, raíz canónica, marcadores,
  lenguajes y gestores de paquetes.
- Informa versiones de `rustc`, `cargo`, `node`, `python3`, `go` y `docker` con
  el mismo colector usado por `tools versions`.
- Las herramientas ausentes se muestran como `not found` en texto y `null` en
  JSON.
- No incluye el estado de Git; usa la capa `git` separada (`xfetch git ...`).
- Solo lectura y offline; no escribe archivos ni instala herramientas.

Salida de texto:

```text
project: my-app
root: /path/to/my-app
languages: Rust
managers: cargo
markers: .git, Cargo.toml

tools:
  rustc: rustc 1.97.0 (...)
  cargo: cargo 1.97.0
  node: not found
  python3: Python 3.14.0
  go: go version go1.26.0 linux/amd64
  docker: Docker version 28.0.0, build abcdef
```

Salida JSON:

```json
{
  "project": {
    "project": "my-app",
    "root": "/path/to/my-app",
    "languages": ["Rust"],
    "managers": ["cargo"],
    "markers": [".git", "Cargo.toml"]
  },
  "tools": {
    "rustc": "rustc 1.97.0 (...)",
    "cargo": "cargo 1.97.0",
    "node": null,
    "python3": "Python 3.14.0",
    "go": "go version go1.26.0 linux/amd64",
    "docker": "Docker version 28.0.0, build abcdef"
  }
}
```

El código de salida es `0` salvo argumentos de uso inválidos.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Estructura de la capa](../estructura.md)
- [summary en inglés](../../en/features/summary.md)
