# Pruebas de dev

La capa `dev` se valida localmente y en CI sobre Linux. Cuando un módulo tiene tests unitarios,
viven junto a él en un archivo `tests.rs` hermano declarado con
`#[cfg(test)] mod tests;`.

## Comprobaciones locales

Ejecuta el CI local completo:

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
cargo audit   # cuando cargo-audit está instalado
```

Comandos individuales:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --nocapture
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Qué se cubre

El crate contiene actualmente 98 tests unitarios en sus módulos `tests.rs`
hermanos, con suites grandes como `tree/tests/`, `review/doc/tests/` y
`review/lines/tests/` divididas por responsabilidad en directorios `tests/`.

- Jerarquía gradual de `--help`, precedencia, alias y contratos del texto de
  ayuda en la capa, cada feature y cada subcomando.
- Validación JSON/Markdown de `review doc`, recolección en directorios,
  inferencia de formato con `--all` y contexto de línea/diagnósticos de
  `--line`; `review links --all` y el informe combinado `review all`.
- Helpers de proyecto para formatos, frameworks (catálogo, manifiestos,
  matchers y escaneo), lenguajes, scripts, descubrimiento de workspaces
  multi-ecosistema, parseo de puertos Compose y chequeos de salud/higiene
  seleccionados, incluido el cableado del comando `.editorconfig`; el chequeo de
  versión en changelog de release usa el modelo parseado de changelog.
- Orquestación de comandos de `review`: validación de documentos, extracción
  de enlaces y chequeo de anclas entre archivos, chequeos de higiene de
  archivos, comandos de changelog y schema, recorrido de directorios, `--all`,
  diagnósticos de `--line`, comprobaciones de extracción/resolución de
  `review imports`, renderizado de TOC y agregación por directorio, summary y
  métrica de `review lines`. Los chequeos puros de formato,
  enlaces, encabezados, imports, instancias JSON Schema, changelog, higiene de
  archivos y claves dotenv viven y se prueban en el crate `reviewers`;
  `project env` cubre el diff de claves sin exponer valores.
- Los tests del comando `tree` cubren renderizado Unicode/ASCII, filtros de
  ocultos y solo directorios, límites, tamaños, metadatos/estadísticas, enlaces
  simbólicos, errores de argumentos, streaming de `--all` con iconos y detección
  de lenguaje, motivos `truncated_by` en JSON, filtros de extensión/nombre/
  tamaño, orden, límites de profundidad/archivos, etiquetas de raíz y formatos
  de tamaño, detalles en línea y metadatos JSON de `--details`, streaming de
  `--jsonl`, `--jsonl` con `--size`, el conflicto `--json`/`--jsonl`, y reporte
  de ciclos con `--follow-symlinks`; el escaneo y el renderizado de texto se
  prueban en el crate `dirrs`.
- Manejo de argumentos de `release semver` y parsing compartido de semver.
- Paridad de generación del catálogo (`index.json` coincide con
  `xfetch-layer.json`) y sintaxis JSON.
- La capa no tiene un crate de tests separado; los tests unitarios viven en
  archivos `tests.rs` hermanos declarados con `#[cfg(test)] mod tests;`, con
  suites grandes divididas en directorios `tests/` hermanos.

## CI

`.github/workflows/ci.yml` corre en Ubuntu, instala Rust stable con `rustfmt` y
`clippy`, y ejecuta `scripts/ci.sh` usando las dependencias publicadas en
crates.io (`xfetch-layer-api`, `reviewers`, `dirrs`) sin parches locales. Los
tests corren en pull requests hacia `dev` o `main` y en pushes a `main`; solo
los pushes a `main` ejecutan además `cargo build --release` para verificar el
binario de release. Cuando el job de main pasa, un job de release crea y sube
el tag `vX.Y.Z` y un GitHub Release si esa versión todavía no está taggeada; los
pushes repetidos con la misma versión omiten ambos.

`.github/workflows/security.yml` corre en pull requests hacia `dev` o `main` y
pushes a `main`, y ejecuta `cargo audit` contra la base de avisos de RustSec.

El repositorio genera `index.json` desde `xfetch-layer.json`; el check de CI
falla si el índice commiteado está desactualizado.

## Añadir tests

- Pon los tests unitarios en un archivo `tests.rs` hermano declarado desde el
  módulo con `#[cfg(test)] mod tests;`.
- Cubre tanto el éxito como los errores de validación; los fallos de validación
  deben comprobar el código de salida `2`.
- Para salida de texto, comprueba fragmentos estables en lugar de layouts
  completos frágiles.
- Para salida JSON, parsea el objeto y comprueba claves/valores.
- Añade un fixture solo cuando sea pequeño y propiedad del test.

## Solución de problemas al probar

- Fallos de `review shell` suelen indicar que el intérprete elegido no está
  instalado; instala `bash`, `sh` o `zsh`.
- Fallos del check de catálogo significan que `index.json` está obsoleto; ejecuta
  `python3 scripts/generate_catalog.py`.
- Los warnings de Clippy se tratan como errores; corrígelos antes de commitear.
