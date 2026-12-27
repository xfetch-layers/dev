# Desarrollo

[Índice de estructura](../estructura.md) · [English version](../../en/structure/04-development.md)

## Antes de empezar

Leé [01 Arquitectura](01-architecture.md) y seguí su
[Modelo de estructura objetivo](01-architecture.md#modelo-de-estructura-objetivo).
Antes de editar, decidí la feature dueña y la responsabilidad exacta del cambio:

- Mantené cada archivo `.rs` en 100 líneas o menos (`wc -l`, incluidos los
  tests). Si un archivo supera las 100 líneas o mezcla flujos, reemplazalo por
  una carpeta con el mismo nombre (`foo.rs` -> `foo/mod.rs` más archivos hijos
  enfocados) y repetí recursivamente si un hijo vuelve a crecer. No crees
  carpetas vacías especulativas ni archivos `utils` atrapatodo.
- Mantené `mod.rs` como fachada: solo declaraciones de submódulos y
  reexportaciones acotadas; la lógica de negocio vive en módulos hijos con
  nombre.
- Visibilidad privada por defecto. Usá `pub(super)` para helpers del
  padre/hermanos y `pub(crate)` solo para seams internos curados compartidos
  entre módulos/features. No importes submódulos privados de otra feature.
- Delegá la lógica pura reutilizable de texto a `reviewers`, el escaneo/
  renderizado base de árboles a `dirrs` y el protocolo de capa a
  `xfetch-layer-api`; no agregues I/O de filesystem a `reviewers` ni dupliques
  validadores puros en features.
- Mantené separadas recolección, modelo y renderizado. Los límites y topes de
  recorrido son flags explícitos opt-in; no agregues topes de conteo ocultos.
- Poné los tests junto al módulo modificado (`tests.rs` o `tests/`) y mantené
  los tests de protocolo de capa/ayuda bajo `src/features/layer/tests/`.

## Añadir una feature

1. Crear `src/features/<name>/mod.rs` con su implementación de `Feature` y su
   `static FEATURE` más un `help.rs` de feature y, cuando tiene tests, un
   `tests.rs` hermano. Si la feature tiene subcomandos, crear una carpeta por
   subcomando con su nombre (`<subcomando>/mod.rs`) con su propio `help.rs` y
   `tests.rs` opcional.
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

- aceptar `-h`/`--help` en feature y comando con ayuda gradual (lista de
  features → comandos de la feature → opciones del comando) renderizada desde
  el `help.rs` de cada nivel;
- soportar `--json` cuando produce datos estructurados;
- imprimir texto legible por defecto;
- usar stdout para el resultado y stderr para diagnóstico;
- devolver exit code distinto de cero para entrada inválida cuando sea un
  validador;
- acotar lecturas de ficheros y salida de subprocesos;
- no acceder a la red salvo que sea necesario;
- no imprimir secretos (incluidos valores de archivos `.env`).

## Validación

```bash
bash scripts/ci.sh
```

Ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Instalación local

```bash
cargo build
xfetch layer install .
xfetch dev summary
```

La ruta directa usa el working tree. Un install por nombre desde catálogo usa
`XFETCH_LAYER_REPO` y solo ve contenido commiteado.

## Modelo de dependencias

`Cargo.toml` declara la versión publicada:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

Producción y las releases resuelven todas las dependencias desde crates.io:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
reviewers = "0.1.3"
dirrs = "0.1.2"
```

Durante el desarrollo local multi-repo, un `.cargo/config.toml` ignorado por
git puede apuntar temporalmente Cargo a checkouts locales del workspace. Las
rutas de abajo son ejemplos y dependen del layout de tu workspace:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../ruta/a/xfetch-cli/api/crates/layer-api" }
reviewers = { path = "../ruta/a/reviewers" }
dirrs = { path = "../ruta/a/dirrs" }
```

Mantené ese archivo solo en local e ignorado por git; no commitees overrides de
rutas locales. Producción, CI y las releases del catálogo deben usar las
versiones de crates.io de arriba.

Los validadores de formatos de documento vienen del crate externo `reviewers`,
declarado como `reviewers = "0.1.3"` desde crates.io para producción; el
desarrollo local puede parchearlo temporalmente a un checkout del workspace. El
crate tiene su propio repositorio y ciclo de release. Actualizá la versión de
la dependencia cuando haga falta una versión más nueva.
