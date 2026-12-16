# Solución de problemas de dev

## `unknown command or layer 'dev'`

Instala la capa y confirma que está en el path de capas:

```bash
xfetch layer install dev
xfetch layer list
```

Si estás probando un checkout local, instálalo directamente:

```bash
xfetch layer install .
```

## La capa se instala pero los comandos no aparecen en `xfetch --help`

Las capas tienen su propia ayuda y no se inyectan en la ayuda del core, las
completions ni el man page. Usa:

```bash
xfetch dev --help
xfetch dev project --help
xfetch layer list
```

## Un flag global no lo aplica la capa

Los flags globales van antes del nombre de la capa. Todo lo que va después de
`dev` se pasa a la capa:

```bash
# Correcto: salida JSON global
xfetch --json dev summary

# Esto es un flag de feature, no global
xfetch dev summary --json
```

## Se analiza el proyecto equivocado

Los comandos resuelven el proyecto desde el directorio de trabajo del
`LayerRequest` (el directorio donde se invocó `xfetch`). Ejecuta xfetch desde la
raíz del proyecto o usa el contexto de comando/config que apunte al proyecto
correcto.

## Un comando sale con código 2

El código `2` significa entrada inválida o fallo de validación. Lee stderr y el
informe JSON:

```bash
xfetch dev review doc README.md --json
```

Causas comunes: un `--format` no soportado, una ruta requerida ausente, un
`--limit` inválido, un archivo de schema ausente, un changelog mal formado o un
comando de `check --run` que falla.

## `review shell` falla

El intérprete elegido con `--shell` debe existir en `PATH`. Instala `bash`, `sh`
o `zsh`, o elige otro shell:

```bash
xfetch dev review shell script.sh --shell sh
```

El comando solo ejecuta `<shell> -n`; no ejecuta el script.

## `review doc` rechaza un Markdown válido

La comprobación Markdown es un chequeo de salud estructural (encabezado de
nivel 1 obligatorio, bloques fence, código inline, marcadores de énfasis, front
matter, espaciado de encabezados ATX, caracteres de control), no un linter
CommonMark completo. Corrige el problema indicado o valida con el linter normal
de tu proyecto.

## `check --run` reporta fallos

`check --run` sale con `2` cuando falla cualquier comando detectado. El informe
incluye el comando y su stderr. Ejecuta manualmente el comando fallido (por
ejemplo `cargo clippy` o `pnpm test`) y corrígelo. Usa
`xfetch dev check --list` para inspeccionar la detección sin ejecutar.

## `tools` dice que falta una herramienta

La capa solo lee las herramientas de `PATH`; nunca las instala. Instala la
herramienta o corrige `PATH`, y vuelve a ejecutar:

```bash
xfetch dev tools versions
xfetch dev tools toolchain --json
```

## `release check` reporta advertencias

Una entrada de changelog ausente es una advertencia, no un fallo. Los desajustes
de versión o manifiestos ausentes sí son fallos. La limpieza del worktree y el
tag de release pertenecen a la capa `git`; ejecuta `xfetch git release <version>`
después de commitear y etiquetar.

## Una instalación desde catálogo usa código antiguo

Una instalación desde catálogo compila el contenido commiteado del repositorio.
Commitea y sube el cambio, o prueba el árbol de trabajo con:

```bash
xfetch layer install .
```

`XFETCH_LAYER_REPO` y `XFETCH_LAYER_INDEX` pueden apuntar a un fork o a un
catálogo local para pruebas.

## Problemas de Windows y rutas

Usa el mismo estilo de ruta que el shell del host y entrecomilla rutas con
espacios. La capa devuelve rutas nativas y no las reescribe. Para `review
shell`, debe haber un shell Unix disponible en `PATH`.

## Logs y diagnóstico

Ejecuta con diagnóstico del core antes del nombre de la capa:

```bash
xfetch --log-level debug dev project doctor
xfetch --verbose dev check --list
```

Captura stderr por separado al reportar un bug. No incluyas secretos ni datos
privados del proyecto en los issues.

## Documentos relacionados

- [Uso](02-uso.md)
- [Contratos de features](03-contratos-de-features.md)
- [Pruebas](05-pruebas.md)
- [Publicación](06-publicacion.md)
