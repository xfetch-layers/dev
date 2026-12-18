# Visión general de la capa dev

`xfetch-layers/dev` es una capa nativa instalable de xfetch que empaqueta un
toolkit de flujo de trabajo para desarrollo. Se instala una vez y expone varias
features bajo el comando `dev`:

```bash
xfetch layer install dev
xfetch dev summary
xfetch dev project doctor
xfetch dev review doc README.md
xfetch dev review imports src
xfetch dev tree src
xfetch dev release check
```

## Features

| Feature | Comando | Propósito |
| --- | --- | --- |
| `project` | `xfetch dev project` | Detección de proyecto, health checks, higiene y datos del ecosistema |
| `tools` | `xfetch dev tools` | Herramientas instaladas, entorno y pins de toolchain |
| `review` | `xfetch dev review` | Validar documentos, enlaces, higiene, imports, scripts shell, changelogs y schemas JSON |
| `release` | `xfetch dev release` | Preflight de release y consistencia de versiones |
| `summary` | `xfetch dev summary` | Resumen de proyecto y herramientas en una sola llamada |
| `check` | `xfetch dev check` | Detectar y opcionalmente ejecutar formatters, linters y tests |
| `tree` | `xfetch dev tree` | Mostrar un árbol de directorios con conectores Unicode o ASCII |

Las features son módulos dentro del mismo crate de capa. No son capas
independientes y no tienen entradas de catálogo propias; actualizar una publica
la misma capa `dev` con una versión nueva.

## Requisitos

- xfetch 1.0.5 o superior.
- Un binario nativo `xfetch-layer-dev` instalado en
  `~/.config/xfetch/layers/` (o descubierto mediante `XFETCH_LAYER_DEV_DIR` o
  `PATH`).
- Solo herramientas locales de desarrollo. La capa es de solo lectura y offline;
  no instala herramientas, no modifica el proyecto y no imprime secretos.

## Inicio rápido

```bash
# Instalar desde el catálogo enrutado
xfetch layer install dev

# Inspeccionar el proyecto actual
xfetch dev project
xfetch dev project doctor
xfetch dev review lines
xfetch dev tree src

# Revisión y comprobaciones de release
xfetch dev review doc README.md --format md
xfetch dev release check

# Ejecutar formatters, linters y tests detectados
xfetch dev check --run
```

Cada feature tiene su propia ayuda:

```bash
xfetch dev --help
xfetch dev project --help
xfetch dev review doc --help
```

## Alcance y límites

- `dev` analiza el proyecto actual y las herramientas locales. No inspecciona el
  estado de Git; eso corresponde a la capa separada `git` (`xfetch git ...`).
- No recoge inventarios de seguridad, firma informes, calcula hashes ni expone
  secretos; eso corresponde a la capa `security`.
- Todos los comandos son de solo lectura y offline salvo que un comando indique
  lo contrario. La salida va a stdout y los diagnósticos a stderr.
- Cuando se habilita en la configuración `layers` de xfetch, el hook
  `post_render` agrega el resumen de `review lines` (`code: N` y
  `comments: N`) a cada fetch.
- Los comandos que validan entrada devuelven código de salida `2` cuando la
  entrada es inválida.

## Mapa de documentación

- [Uso](02-uso.md)
- [Contratos de features](03-contratos-de-features.md)
- [Desarrollo](04-desarrollo.md)
- [Pruebas](05-pruebas.md)
- [Publicación](06-publicacion.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- [Estructura de la capa](estructura.md)
- Referencias de features: [project](features/project.md),
  [tools](features/tools.md), [review](features/review.md),
  [release](features/release.md), [summary](features/summary.md),
  [check](features/check.md), [tree](features/tree.md)
