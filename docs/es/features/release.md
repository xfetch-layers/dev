# feature release

[English](../../en/features/release.md)

Preflight de release y comprobaciones de consistencia de versiones semánticas.
Solo lectura y offline; nunca commitea, etiqueta, publica ni edita archivos. Las
comprobaciones Git del release (worktree limpio y tag de release) viven en la
capa `git`: `xfetch git release <version>`.

## Morfología de comandos

```text
xfetch dev release [check] [--json]
xfetch dev release check [--json]
xfetch dev release semver [version] [--json]
xfetch dev release notes [version] [--path <archivo>] [--json]
```

`xfetch dev release` sin subcomando es el comando `check` por defecto. Si el
primer argumento empieza con `-`, se reenvía a `check`, por lo que
`xfetch dev release --json` funciona.

Formas de ayuda:

- `xfetch dev release --help` (o `-h`, `help`) muestra la ayuda de la feature.
- `xfetch dev release check --help`, `xfetch dev release semver --help` y
  `xfetch dev release notes --help` muestran la ayuda del comando.

Todos los comandos aceptan `-h`/`--help` y `--json`. Argumentos o subcomandos
desconocidos salen con `2`. Las rutas relativas usan el directorio de trabajo
del `LayerRequest`.

## `release` / `release check`

```text
xfetch dev release [check] [--json]
```

Verifica que coincidan todas las fuentes de versión del release:

| Fuente | Campo |
| --- | --- |
| `Cargo.toml` | `package.version` |
| `xfetch-layer.json` | `version` |
| `index.json` | `entries[0].version` |
| `CHANGELOG.md` | contiene la versión del manifiesto, o la de Cargo si falta el manifiesto |

El informe tiene estas comprobaciones, cada una con estado `ok` o `warn`:

| Comprobación | OK cuando |
| --- | --- |
| `cargo version` | Existe la versión en `Cargo.toml` |
| `layer manifest` | Existe la versión en `xfetch-layer.json` |
| `index version` | Existe la versión de la entrada en `index.json` |
| `version consistency` | Todas las versiones presentes son iguales |
| `semver` | Toda versión presente es SemVer 2.0.0 válida |
| `changelog` | `CHANGELOG.md` menciona la versión |

`valid` es true solo cuando las versiones de Cargo, manifiesto e índice existen,
son válidas y son consistentes. Una entrada de changelog ausente es una advertencia, no un
fallo. Un manifiesto ausente o una versión desalineada hace fallar la
comprobación (salida `2`). Las comprobaciones de limpieza del worktree y del tag
de release las provee la capa `git`: `xfetch git release <version>`.

Salida de texto:

```text
release: 0.1.0
valid: yes

[ok] cargo version        0.1.0
[ok] layer manifest       0.1.0
[ok] index version        0.1.0
[ok] version consistency  all versions match
[ok] semver               all versions are valid semver
[ok] changelog            mentions 0.1.0
```

Salida JSON:

```json
{
  "version": "0.1.0",
  "valid": true,
  "checks": [
    { "check": "cargo version", "status": "ok", "detail": "0.1.0" },
    { "check": "version consistency", "status": "ok", "detail": "all versions match" }
  ]
}
```

`version` es la versión del manifiesto o, si falta, la de Cargo (`null` si no
existe ninguna). El código de salida es `0` cuando es válido y `2` en caso
contrario.

## `release semver`

```text
xfetch dev release semver [version] [--json]
```

Sin argumento valida todas las versiones encontradas en `Cargo.toml`,
`xfetch-layer.json` e `index.json` (las fuentes ausentes se omiten). Con un
argumento valida solo ese valor con fuente `argument`.

Las versiones aceptadas siguen la comprobación semver de la capa: una `v`
inicial opcional, núcleo numérico `major.minor.patch`, un `-prerelease`
opcional cuyas partes separadas por puntos son ASCII alfanuméricas o `-` no
vacías, y metadata `+build` opcional (se ignora al validar). Formas inválidas
como `1.2` o `main` se rechazan.

Salida de texto:

```text
[ok] 0.1.0 Cargo.toml
[ok] 0.1.0 xfetch-layer.json
[ok] 0.1.0 index.json
```

Salida JSON:

```json
{
  "valid": true,
  "invalid": 0,
  "versions": [
    { "source": "Cargo.toml", "version": "0.1.0", "valid": true },
    { "source": "xfetch-layer.json", "version": "0.1.0", "valid": true },
    { "source": "index.json", "version": "0.1.0", "valid": true }
  ]
}
```

Con un argumento explícito, `source` es `"argument"`. El código de salida es
`0` cuando `invalid` es cero y `2` en caso contrario.

## `release notes`

```text
xfetch dev release notes [version] [--path <archivo>] [--json]
```

Extrae el cuerpo Markdown del encabezado de una versión del changelog usando
`reviewers::changelog::notes`. Sin versión usa la del proyecto desde
`xfetch-layer.json` o `Cargo.toml`; `--path` usa `CHANGELOG.md` en la raíz del
proyecto por defecto. La coincidencia de versión ignora una `v` inicial y no
distingue mayúsculas; los encabezados dentro de bloques de código cercados se
ignoran.

La salida de texto es el cuerpo de la sección (o `no notes for <version>` si
está vacía). El JSON devuelve `path`, `version`, `found` y `notes`. Una sección
ausente sale con `2`.

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de features](../03-contratos-de-features.md)
- [Guía de publicación](../06-publicacion.md)
- [Estructura de la capa](../estructura.md)
- [release en inglés](../../en/features/release.md)
