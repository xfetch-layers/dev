# Capa y release

[Índice de estructura](../estructura.md) · [English version](../../en/structure/03-layer-and-release.md)

## Manifiesto de la capa

`xfetch-layer.json` en la raíz del repositorio:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.1.0",
  "description": "Developer workflow toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

El directorio, el nombre del manifiesto, el nombre de instalación y el binario
usan `dev`:

```text
xfetch-layer-dev
```

## Entrada de catálogo

`index.json` contiene exactamente una entrada:

```json
{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.1.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "dev",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` es `.` porque la raíz del repositorio es el source de la capa.

Generación:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Actualiza `CHANGELOG.md`.
3. Regenera `index.json`.
4. Ejecuta `bash scripts/ci.sh`.
5. Etiqueta y publica desde el repositorio de categoría.
6. Verifica la limpieza Git y el tag de release con `xfetch git release <version>`.
7. Asegura que la ruta `dev` de `xfetch-layers/catalog` apunta a este repo.

## La dependencia `reviewers`

Los validadores de formatos de documento y helpers puros de texto (enlaces,
imports, semver, higiene de archivos, claves dotenv y otros) viven en el crate
externo [`reviewers`](https://github.com/rscluster/reviewers), publicado en
crates.io con su propio versionado y ciclo de release. Producción y las
releases usan `reviewers = "0.1.3"` desde crates.io; el desarrollo local
multi-repo puede parchearlo temporalmente a un checkout del workspace, con una
ruta que depende del layout del workspace. La capa no vende ni publica el
crate.

El escaneo, las visitas en streaming y el renderizado base de árboles de
directorios viven en el crate hermano
[`dirrs`](https://github.com/rscluster/dirrs), publicado en crates.io con su
propio ciclo de release. Producción y las releases usan `dirrs = "0.1.1"` desde
crates.io; el desarrollo local puede parchearlo temporalmente a un checkout
del workspace. La capa posee el parseo CLI y el renderizado de texto, JSON y
JSONL, y tampoco vende ni publica `dirrs`. `reviewers` sigue siendo una librería
pura en memoria sin acceso al sistema de archivos.
