# Pruebas de dev

La capa `dev` se valida localmente y en CI sobre Linux. Los tests están junto a
los módulos de feature bajo `#[cfg(test)]`, además de los tests de integración
de la capa en el repositorio.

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

- Tests unitarios junto a cada módulo de feature para detección, parsing, salida
  y caminos de error.
- Salida JSON/texto de los comandos que soportan ambas.
- Validadores de formato de `review` para JSON, JSONC, TOML y Markdown.
- Parsing de versiones y comprobaciones de consistencia de `release`.
- Detección y reporte de ejecución de comandos de `check`.
- Paridad de generación del catálogo (`index.json` coincide con
  `xfetch-layer.json`) y sintaxis JSON.
- Integración del protocolo de capa mediante el comportamiento compartido
  `Feature`/`LayerResponse`; la capa no tiene un crate `tests/` separado.

## CI

`.github/workflows/ci.yml` corre en Ubuntu con un checkout hermano de
`xfetch-cli/api` en `dev`, parchea `xfetch-layer-api` a ese checkout, instala
Rust stable con `rustfmt` y `clippy`, y ejecuta `scripts/ci.sh`.

El repositorio genera `index.json` desde `xfetch-layer.json`; el check de CI
falla si el índice commiteado está desactualizado.

## Añadir tests

- Pon los tests unitarios en el módulo que ejercitan con `#[cfg(test)] mod
  tests`.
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
