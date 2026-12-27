# Publicación de dev

La capa `dev` es una capa nativa distribuida desde
`github.com/xfetch-layers/dev`. Las instalaciones desde catálogo prefieren los
artefactos precompilados publicados en `xfetch-artifacts.json` y recurren a la
compilación desde fuente cuando no hay artefacto disponible o se usa
`--source`.

## Fuentes de versión

La versión debe coincidir en:

- `Cargo.toml` (`package.version`)
- `xfetch-layer.json` (`version`)
- `index.json` (`catalog_version` y `entries[0].version`)
- `CHANGELOG.md` (la sección del release)

La versión de catálogo se genera desde el manifiesto con
`scripts/generate_catalog.py`. La línea actual es **0.1.0**.

## Checklist de release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Actualiza `CHANGELOG.md` con la fecha y los cambios.
3. Regenera el catálogo:

   ```bash
   python3 scripts/generate_catalog.py
   ```

4. Ejecuta las comprobaciones locales completas:

   ```bash
   bash scripts/ci.sh
   ```

5. Verifica el preflight de versiones y manifiestos:

   ```bash
   xfetch dev release check
   xfetch dev release semver
   ```

6. Commitea los cambios de versión, changelog e índice.
7. Subí o mergeá el commit de release a `main`. El workflow
   `Native artifacts` compila la capa para todos los targets soportados,
   publica los binarios crudos como assets del GitHub Release `vX.Y.Z` y
   commitea las URLs y los SHA-256 resultantes en `xfetch-artifacts.json` en
   `main`. Los assets publicados son inmutables; subí la versión para publicar
   binarios nuevos.
8. Verifica las comprobaciones Git del release en la capa `git`:

   ```bash
   xfetch git release 0.1.0
   ```

9. Confirma que la ruta `dev` en `xfetch-layers/catalog` apunta a este
   repositorio y que su URL `index` está actualizada.

## Reglas de versionado

- Usa versiones semánticas: `major.minor.patch` con sufijos opcionales de
  pre-release/build.
- Una feature o comando nuevo sube la minor; los arreglos suben la patch.
- Mantén `sdk_version` (`0.3.3`) y `min_xfetch_version` (`1.0.5`) correctos en
  el manifiesto y en la entrada de catálogo.
- No crees una entrada de catálogo por feature. Publica la misma capa `dev` con
  una versión nueva.

## Notas de distribución

- La capa se instala nativa y corre sin sandbox; los usuarios la instalan desde
  el catálogo con `xfetch layer install dev`.
- La instalación desde catálogo descarga el binario precompilado para el
  target del host desde el GitHub Release referenciado por
  `xfetch-artifacts.json`. Usá `xfetch layer install dev --source` (o
  `xfetch layer update dev --source`) para compilar desde el contenido
  commiteado del repositorio. Los cambios locales del árbol de trabajo solo se
  usan con `xfetch layer install .`.
- `xfetch-artifacts.json` es el sidecar que consume el core
  (`schema_version` 1, `kind: "layer"`, una URL y SHA-256 por target). Lo
  actualiza la automatización en `main`; no lo edites a mano salvo para
  reparar una release.
- CI valida el crate, el índice del catálogo y el sidecar de artefactos. Solo
  en pushes y merges a `main`, el workflow `Native artifacts` compila y publica
  los binarios precompilados, actualiza el sidecar y verifica cada asset
  publicado. No publica el catálogo.
- `xfetch dev release check` verifica los archivos de versión y `CHANGELOG.md`;
  los desajustes de versión y manifiestos ausentes hacen fallar el check. La
  limpieza del worktree y los tags de release los comprueba la capa `git` con
  `xfetch git release <version>`.

## El crate `reviewers`

Los validadores de formatos de documento y helpers puros de texto (enlaces,
imports, semver, higiene de archivos, claves dotenv y otros) viven en el crate
externo `reviewers`, publicado de forma independiente en
[rscluster/reviewers](https://github.com/rscluster/reviewers) y en crates.io.
Su versión es independiente de la versión de la capa. Producción y las
releases usan `reviewers = "0.1.3"` desde crates.io; el desarrollo local puede
parchearlo temporalmente a un checkout del workspace cuya ruta depende del
layout. Actualizá la dependencia cuando haga falta una versión más nueva del
crate.

El escaneo de árboles de directorios, las visitas en streaming, los modelos de
árbol y el renderizado de texto base viven en la librería hermana `dirrs`; la
capa posee el parseo CLI y el renderizado de texto, JSON y JSONL, y `reviewers`
sigue siendo una librería pura en memoria sin acceso al sistema de archivos.
`dirrs` está publicada de forma independiente en
[rscluster/dirrs](https://github.com/rscluster/dirrs) y en crates.io. Producción
y las releases usan `dirrs = "0.1.1"` desde crates.io; el desarrollo local puede
parchearlo temporalmente a un checkout del workspace. Actualizá su versión
cuando se publique una release nueva.

## Documentos relacionados

- [Desarrollo](04-desarrollo.md)
- [Pruebas](05-pruebas.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- [Estructura de la capa](estructura.md)
