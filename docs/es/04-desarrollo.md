# Desarrollo de dev

Esta página cubre el flujo de desarrollo diario de la capa `dev`. La
arquitectura y el layout de módulos están documentados en
[Estructura de la capa](estructura.md); esta página se centra en compilar,
probar y extender la capa.

## Requisitos

- Rust 1.97.0 o superior (`rust-version = "1.97.0"`).
- xfetch 1.0.5 o superior para instalar y ejecutar la capa.
- `git`, `cargo`, `rustfmt` y `clippy`.
- Python 3 para `scripts/generate_catalog.py`.

## Compilar e instalar localmente

```bash
cargo build --release
xfetch layer install .
xfetch dev summary
```

`xfetch layer install .` compila el árbol de trabajo e instala el binario
nativo. Una instalación por nombre desde el catálogo solo ve el contenido
commiteado del repositorio.

Producción y las releases resuelven todas las dependencias desde crates.io:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
reviewers = "0.1.3"
dirrs = "0.1.2"
```

Durante el desarrollo multi-repo, un `.cargo/config.toml` ignorado por git puede
apuntar temporalmente Cargo a checkouts locales del workspace. Las rutas de
abajo son solo ejemplos y dependen del layout de tu workspace:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../ruta/a/xfetch-cli/api/crates/layer-api" }
reviewers = { path = "../ruta/a/reviewers" }
dirrs = { path = "../ruta/a/dirrs" }
```

No commitees overrides ni parches de rutas locales: producción, CI y las
releases del catálogo deben usar las versiones de crates.io de arriba. Usá los
overrides locales solo mientras probás cambios sin publicar, y quitalos antes
de commitear o pushear.

## Añadir una feature

1. Crea `src/features/<nombre>/mod.rs` con la implementación de `Feature` y un
   `static FEATURE`. Si la feature tiene subcomandos, da a cada subcomando su
   propia carpeta (`<subcomando>/mod.rs`).
2. Añade `<nombre>` a `declare_features!` en `src/features/mod.rs`.
3. Mantén cada comando en su propia carpeta con el nombre del comando, con un
   `help.rs` y, cuando tiene tests, un `tests.rs` hermano dentro. Los helpers de
   grupo quedan al lado de las carpetas de comandos (`files.rs`, `paths.rs`);
   los helpers de toda la feature viven en la raíz de la feature (`walk.rs`,
   `format.rs`, etc.). El parseo compartido de flags viene de
   `util::parse_json_args` y `util::is_help` (`src/features/util/args.rs`).
4. Añade documentación de la feature en ambos idiomas en
   `docs/en/features/<nombre>.md` y `docs/es/features/<nombre>.md`, cubriendo
   la morfología completa de cada subcomando, opciones, salidas y contratos
   JSON. No pongas archivos Markdown bajo `src/features/`.
5. Enlaza la feature desde `README.md`, `docs/README.md`,
   `02-uso.md`/`02-usage.md` y `03-contratos-de-features.md`/
   `03-feature-contracts.md`.
6. Añade tests en un `tests.rs` hermano declarado con `#[cfg(test)] mod tests;`
   y ejecuta `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni
`src/features/registry.rs` para una feature de comando normal.

## Añadir un comando a una feature existente

- Registra el comando en el dispatch/help del `mod.rs` de la feature.
- Implementa el comando en su propia carpeta con el nombre del comando
  (`<comando>/mod.rs`), con módulos de apoyo dentro cuando haga falta.
- Mantén el comportamiento de `--help` y `--json` coherente con el resto de la
  feature.
- Extiende `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`
  con la morfología completa del comando, además de `02-uso.md`/`02-usage.md` y
  `03-contratos-de-features.md`/`03-feature-contracts.md`.
- Añade tests unitarios para la nueva salida y los caminos de error.

## Convenciones de dependencias y módulos

- Un crate de capa instalable con módulos feature-first bajo `src/features/`.
  Los validadores de formatos de documento y la clasificación de líneas vienen
  del crate externo `reviewers`.
- `main.rs`, `layer.rs`, `feature.rs` y `registry.rs` se mantienen finos.
- Los módulos de feature son dueños de su parsing, salida y tests.
- No viven archivos Markdown bajo `src/`: la documentación de features vive en
  `docs/en/features/` y `docs/es/features/`.
- Un subcomando = una carpeta con su nombre; los helpers de grupo quedan al lado
  de las carpetas de comandos y los de toda la feature en la raíz de la feature.
- Mantené los archivos fuente en 100 líneas o menos, incluidos los tests;
  dividí los más grandes por responsabilidad en una carpeta o módulos de apoyo
  enfocados (ver [Arquitectura](structure/01-architecture.md)).
- Los helpers compartidos solo van a `src/features/util/` cuando más de una
  feature los necesita; se dividen por responsabilidad (`fs`, `semver`,
  `process`, ...).
- La capa permanece offline y de solo lectura salvo que un comando indique lo
  contrario.

## Validación local

```bash
bash scripts/ci.sh
```

Ver [Pruebas](05-pruebas.md) para los comandos individuales y
[Publicación](06-publicacion.md) para la checklist de release.
