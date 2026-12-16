# Estructura

> X: **Monolito modular feature-first: un crate de capa instalable con features como slices verticales que poseen comandos, parseo, IO y tests, más un crate hermano `libs/reviewers` para validadores de documentos puros y publicables; fachadas de módulo, dispatch explícito de comandos, un núcleo de protocolo delgado y la documentación de cada feature separada del código en `docs/<lang>/features/`.**

## Dónde vive cada cosa

Cuatro territorios de primer nivel separan código, documentación, automatización
y metadatos de la capa. Las flechas explican qué pertenece a cada nivel y qué
puede vivir dentro.

```text
dev/                                  -> raíz del workspace: una capa instalable + libs reutilizables
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md
│                                     -> crate, manifiesto de capa, entrada de catálogo, entrada e historial
├── src/                              -> SOLO CÓDIGO: aquí no viven archivos Markdown
│   ├── main.rs                       -> punto de entrada del binario; llama a features::run()
│   └── features/                     -> una carpeta por feature (slice vertical)
│       ├── mod.rs, feature.rs, layer.rs, registry.rs -> núcleo de protocolo y registro, delgado
│       ├── util/                     -> helpers compartidos por concern (fs, process, semver, toolchain)
│       └── <feature>/                -> fachada mod.rs + impl de Feature + dispatch/ayuda
│           ├── <subcomando>/         -> mod.rs + archivos de apoyo (args, detect, render, validate, options)
│           ├── <grupo>/              -> fachada de grupo opcional + helpers + carpetas de subcomandos
│           └── <helper>.rs           -> helpers de toda la feature (walk, format, versions)
├── libs/                             -> crates reutilizables publicados aparte
│   └── reviewers/                    -> validadores de formato + helpers Markdown puros
│       ├── Cargo.toml, README.md
│       └── src/lib.rs, src/formats/{mod.rs,json5,yaml,xml,ini,...}
├── docs/                             -> SOLO DOCUMENTACIÓN: espeja idiomas
│   ├── README.md                     -> índice de documentación
│   ├── en/                           -> guías 01–07, structure.md mapa/índice, features/<feature>.md, structure/*.md
│   └── es/                           -> guías 01–07, estructura.md mapa/índice, features/<feature>.md, structure/*.md
├── scripts/                          -> generate_catalog.py y ci.sh
└── .github/workflows/ci.yml          -> integración continua
```

### Reglas de lugar y subdivisión

- **Los dominios no se mezclan.** El código vive en `src/` y `libs/`, la
  documentación en `docs/`, la automatización en `scripts/` y `.github/`, los
  metadatos en la raíz. Ningún `.md` pertenece a `src/`.
- **Los crates reutilizables quedan puros.** `libs/reviewers` usa solo `std`,
  sin IO ni dependencias externas, y no depende de la capa. La capa declara
  `reviewers = "0.1.0"` como si estuviera publicado y usa un patch local
  temporal `[patch.crates-io]`, para poder moverlo a su propio repositorio y
  publicarlo en crates.io sin tocar el código de las features.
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
  crate; monolito modular feature-first con fachadas, dispatch de comandos y
  collect → model → render. El estado de Git vive en la capa `git` separada.
- **Código y empaquetado:** árbol completo del repositorio, ejemplos de división
  por feature, recorrido de `review`, manifiesto de capa, entrada de catálogo y
  checklist de release.
- **Desarrollo y alcance:** añadir features/comandos, contratos, validación,
  instalación local, modelo de dependencia `xfetch-layer-api`, utilidades
  candidatas y el límite con la capa `security`.

## Índice de detalle de estructura

- [01 Arquitectura](structure/01-architecture.md) — modelo, por qué existe, patrón de diseño y convenciones.
- [02 Layout del código](structure/02-code-layout.md) — árbol completo, núcleo, ejemplos de división y `review`.
- [03 Capa y release](structure/03-layer-and-release.md) — manifiesto, entrada de catálogo y checklist de release.
- [04 Desarrollo](structure/04-development.md) — añadir features, contratos, validación, instalación y dependencias.
- [05 Candidatas y límites](structure/05-candidates-and-boundaries.md) — utilidades candidatas y límite con `security`.
