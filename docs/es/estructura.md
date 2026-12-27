# Estructura

> X: **Monolito modular feature-first: un crate de capa instalable con features como slices verticales que poseen comandos, parseo, IO y tests, usando el crate externo `reviewers` para validadores de documentos puros; fachadas de módulo, dispatch explícito de comandos, un núcleo de protocolo delgado y la documentación de cada feature separada del código en `docs/<lang>/features/`.**

## Dónde vive cada cosa

Cuatro territorios de primer nivel separan código, documentación, automatización
y metadatos de la capa. Las flechas explican qué pertenece a cada nivel y qué
puede vivir dentro.

```text
dev/                                  -> raíz del repositorio: una capa instalable
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md
│                                     -> crate, manifiesto de capa, entrada de catálogo, entrada e historial
├── src/                              -> SOLO CÓDIGO: aquí no viven archivos Markdown
│   ├── main.rs                       -> punto de entrada del binario; llama a features::run()
│   └── features/                     -> una carpeta por feature (slice vertical)
│       ├── mod.rs, feature.rs, layer.rs, registry.rs -> núcleo de protocolo y registro, delgado
│       ├── help.rs                   -> --help gradual de nivel superior
│       ├── util/                     -> helpers compartidos por concern (args, fs, process, semver, toolchain)
│       └── <feature>/                -> mod.rs (impl de Feature + dispatch) + help.rs (+ tests.rs si hay tests)
│           └── <subcomando>/         -> mod.rs + help.rs (+ tests.rs si hay tests) + archivos de apoyo (detect, render, validate, options)
│           ├── <grupo>/              -> fachada de grupo opcional + helpers + carpetas de subcomandos
│           └── <helper>.rs           -> helpers de toda la feature (walk, format, versions)
├── docs/                             -> SOLO DOCUMENTACIÓN: espeja idiomas
│   ├── README.md                     -> índice de documentación
│   ├── en/                           -> guías 01–07, structure.md mapa/índice, features/<feature>.md, structure/*.md
│   └── es/                           -> guías 01–07, estructura.md mapa/índice, features/<feature>.md, structure/*.md
├── scripts/                          -> generate_catalog.py y ci.sh
└── .github/workflows/ci.yml          -> integración continua
```

### Reglas de lugar y subdivisión

- **Los dominios no se mezclan.** El código vive en `src/`, la documentación en
  `docs/`, la automatización en `scripts/` y `.github/`, los metadatos en la
  raíz. Ningún `.md` pertenece a `src/`.
- **Los validadores y helpers puros viven en un crate externo.** `reviewers`
  usa solo `std`, sin IO ni dependencias externas, y no depende de la capa
  (validadores de formato, higiene de archivos, claves dotenv y otros helpers
  puros), y no tiene acceso al sistema de archivos. El escaneo, las visitas en
  streaming y el renderizado base de árboles de directorios viven en el crate
  externo `dirrs`; la capa posee el parseo CLI y el renderizado de texto, JSON y
  JSONL. Producción y las releases usan las versiones de crates.io
  `reviewers = "0.1.3"` y `dirrs = "0.1.2"`; el desarrollo local puede apuntar
  temporalmente a checkouts del workspace cuyas rutas dependen del layout.
  Ambos crates viven en sus propios repositorios y se publican de forma
  independiente.
- **Una feature = una carpeta de código + un archivo de documentación por
  idioma.** `<feature>` vive en `src/features/<feature>/` y se documenta en
  `docs/en/features/<feature>.md` y `docs/es/features/<feature>.md`. `mod.rs` es
  su fachada; cada subcomando tiene carpeta con `mod.rs` y módulos de apoyo
  cortos; los helpers de la feature quedan en su raíz; los compartidos por varias
  features viven en `util/`. Los tests van junto a su módulo.
- **La documentación espeja por idioma y audiencia.** `docs/en/` y `docs/es/`
  contienen guías generales, `structure.md`/`estructura.md` como mapa esencial e
  índice, `features/` con un archivo de morfología completa por feature y
  `structure/` con los capítulos detallados enlazados abajo. `docs/README.md`
  indexa ambos idiomas.
- **Núcleo delgado, crecimiento explícito.** `main.rs`, `layer.rs`,
  `registry.rs` y `feature.rs` quedan finos. Añadir una feature suma un slice,
  dos archivos de documentación, enlaces y tests; añadir un subcomando suma una
  carpeta y su sección en ambos archivos de la feature.

## Resumen del resto

Esta página es el mapa esencial; el material restante está dividido en docs
enfocados:

- **Modelo y arquitectura:** una capa instalable con features como módulos de un
  crate, usando el crate externo `reviewers` para formatos de documento;
  monolito modular layer-first/feature-first con fachadas, divisiones
  recursivas por responsabilidad, objetivo de 100 líneas por archivo y
  collect → model → render. El estado de Git vive en la capa `git` separada.
- **Código y empaquetado:** árbol completo del repositorio, ejemplos de división
  por feature, recorrido de `review`, manifiesto de capa, entrada de catálogo y
  checklist de release.
- **Desarrollo y alcance:** añadir features/comandos, contratos, validación,
  instalación local, modelo de dependencia `xfetch-layer-api`, utilidades
  candidatas y el límite con la capa `security`.

## Índice de detalle de estructura

- [01 Arquitectura](structure/01-architecture.md) — constitución, modelo de estructura objetivo, flujo de capa y convenciones.
- [02 Layout del código](structure/02-code-layout.md) — árbol completo, núcleo, ejemplos de división y `review`.
- [03 Capa y release](structure/03-layer-and-release.md) — manifiesto, entrada de catálogo y checklist de release.
- [04 Desarrollo](structure/04-development.md) — añadir features, contratos, validación, instalación y dependencias.
- [05 Candidatas y límites](structure/05-candidates-and-boundaries.md) — utilidades candidatas y límite con `security`.
