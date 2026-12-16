# Capa y release

[Índice de estructura](../estructura.md) · [English version](../../en/structure/03-layer-and-release.md)

## Manifiesto de la capa

`xfetch-layer.json` en la raíz del repositorio:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.2.0",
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
  "catalog_version": "0.2.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.2.0",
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

## Publicar el crate `reviewers`

`libs/reviewers` es independiente del release de la capa. Es puro `std`, sin
dependencias externas, de IO ni por path, así que puede mudarse a su propio
repositorio y publicarse. La capa declara `reviewers = "0.1.0"` como si ya
estuviera publicado y usa un `[patch.crates-io]` temporal en el `Cargo.toml` de
la raíz mientras exista la copia del workspace:

1. Copiá `libs/reviewers` al repositorio nuevo (mantené `Cargo.toml`,
   `README.md` y `src/`).
2. Definí los campos finales `repository` y `homepage` en su `Cargo.toml`.
3. Corré `cargo test` y `cargo package` dentro del crate.
4. Publicá con `cargo publish`.
5. En este repositorio, quitá `libs/reviewers` de `[workspace].members`, borrá
   la carpeta y quitá la entrada temporal `[patch.crates-io]`. La dependencia
   ya es `reviewers = "0.1.0"`, así que no hace falta editarla.

Mientras tanto la capa usa `reviewers = "0.1.0"` más el patch local
`reviewers = { path = "libs/reviewers" }` bajo `[patch.crates-io]`.
