# Desarrollo

[Índice de estructura](../estructura.md) · [English version](../../en/structure/04-development.md)

## Añadir una feature

1. Crear `src/features/<name>/mod.rs` con su implementación de `Feature` y su
   `static FEATURE`. Si la feature tiene subcomandos, crear una carpeta por
   subcomando con su nombre (`<subcomando>/mod.rs`).
2. Añadir `<name>` a `declare_features!` en `src/features/mod.rs`.
3. Añadir su referencia de feature en `docs/en/features/<name>.md` y
   `docs/es/features/<name>.md` con la morfología completa de comandos, y
   enlazarla desde `README.md`, `docs/README.md` y las guías de estructura.
4. Añadir tests.
5. Ejecutar `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni
`src/features/registry.rs` para una feature de comando normal. No añadas una
entrada de catálogo nueva ni separes la feature a otro repositorio salvo que
deje de ser una feature de desarrollo.

## Contrato de features

Cada feature debería:

- aceptar `--help`;
- soportar `--json` cuando produce datos estructurados;
- imprimir texto legible por defecto;
- usar stdout para el resultado y stderr para diagnóstico;
- devolver exit code distinto de cero para entrada inválida cuando sea un
  validador;
- acotar lecturas de ficheros y salida de subprocesos;
- no acceder a la red salvo que sea necesario;
- no leer secretos.

## Validación

```bash
bash scripts/ci.sh
```

Ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Instalación local

```bash
cargo build
xfetch layer install .
xfetch git --short
```

La ruta directa usa el working tree. Un install por nombre desde catálogo usa
`XFETCH_LAYER_REPO` y solo ve contenido commiteado.

## Modelo de dependencias

`Cargo.toml` declara la versión publicada:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

El desarrollo local usa un `.cargo/config.toml` ignorado por git:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

La CI genera el mismo patch desde un clon hermano de la API. Cuando
`xfetch-layer-api` 0.3.3 se publique, el patch ya no será necesario.

El workspace tiene un segundo miembro, `libs/reviewers`, un crate puro de
`std` sin dependencias externas ni de IO. La capa lo declara como si ya estuviera
publicado y un patch temporal en la raíz resuelve la copia local del workspace:

```toml
[workspace]
members = [".", "libs/reviewers"]

[dependencies]
reviewers = "0.1.0"

[patch.crates-io]
reviewers = { path = "libs/reviewers" }
```

Como la dependencia ya usa solo la versión, publicar en crates.io solo requiere
quitar la entrada `[patch.crates-io]` y el miembro del workspace cuando el crate
se mude a su propio repositorio.
