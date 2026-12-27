# Candidatas y límites

[Índice de estructura](../estructura.md) · [English version](../../en/structure/05-candidates-and-boundaries.md)

## Utilidades de desarrollo candidatas

Adiciones read-only y offline que encajan en la capa `dev` y **no** se solapan
con la capa `security`. Mantienen el contrato de feature (`--help`, `--json`
cuando hay datos estructurados, límites de IO documentados, sin red, sin exponer
secretos) y salen con código `2` ante errores de validación.

| Candidata | Comando | Por qué encaja |
| --- | --- | --- |
| Inventario de tareas | `xfetch dev project tasks` | Lista scripts de `package.json`, targets de Makefile, tareas de justfile/Taskfile y alias de Cargo. |
| Doctor de herramientas | `xfetch dev tools doctor` | Compara pins de toolchain y requisitos de CI contra las herramientas instaladas. |
| Explicar CI | `xfetch dev ci explain` | Resume jobs, matriz y triggers de workflows desde archivos locales. |

## Límite con la capa `git`

La inspección del estado de Git y los chequeos específicos de Git (incluidos
los marcadores de conflicto de merge) pertenecen a la capa `git` separada; ni
la librería ni `dev` los realizan.

## Límite con la capa `security`

La capa `security` es dueña de la colección de inventario, la firma/verificación
con OpenSSH, la comparación de reportes y la metadata de archivos (permisos,
owner, mode, inode, tamaños, timestamps). El hashing, la generación de
manifiestos, el escaneo de secretos y el manejo de claves SSH también pertenecen
allí. `dev` puede apuntar a archivos pero no debe exponer secretos, hashear ni
firmar artefactos, ni reportar metadata de seguridad, por eso esas candidatas
quedan deliberadamente fuera de esta lista.

## Excepciones estructurales y deuda conocida

- Ningún archivo fuente Rust supera actualmente el objetivo de 100 líneas; no
  hay excepciones de tamaño registradas en
  [01 Arquitectura](01-architecture.md).
- Esta capa no tiene carpeta `platform/`: el comportamiento específico de OS
  pertenece a `dirrs`, `reviewers`, `xfetch-layer-api` o helpers mínimos
  `#[cfg]` en el borde de `util/`.
- Las guardas de I/O acotada restantes (límites de lectura por archivo, salida
  capturada de subprocesos, saltos de binarios/UTF-8) están documentadas en los
  contratos de features y no reintroducen topes de conteo por defecto. Cualquier
  excepción futura a la regla de 100 líneas debe registrarse en
  `01-architecture.md` y seguirse aquí.
