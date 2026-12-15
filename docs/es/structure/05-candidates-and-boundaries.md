# Candidatas y límites

[Índice de estructura](../estructura.md) · [English version](../../en/structure/05-candidates-and-boundaries.md)

## Utilidades de desarrollo candidatas

Adiciones read-only y offline que encajan en la capa `dev` y **no** se solapan
con la capa `security`. Mantienen el contrato de feature (`--help`, `--json`
cuando hay datos estructurados, IO acotada, sin red, sin secretos) y salen con
código `2` ante errores de validación.

| Candidata | Comando | Por qué encaja |
| --- | --- | --- |
| Diff de claves de entorno | `xfetch dev project env` | Compara claves entre `.env`, `.env.example` y `.env.sample`; reporta faltantes/sobrantes, nunca valores. |
| Inventario de tareas | `xfetch dev project tasks` | Lista scripts de `package.json`, targets de Makefile, tareas de justfile/Taskfile y alias de Cargo. |
| Higiene de archivos | `xfetch dev review file-hygiene` | Whitespace al final, CRLF, falta de newline final, BOM y líneas largas. |
| Marcadores de merge | `xfetch dev review conflicts` | Detecta marcadores `<<<<<<<` / `>>>>>>>` que quedaron en archivos versionados. |
| Doctor de herramientas | `xfetch dev tools doctor` | Compara pins de toolchain y requisitos de CI contra las herramientas instaladas. |
| Notas de release | `xfetch dev release notes` | Borrador de notas desde commits convencionales desde el último tag. |
| Puertos expuestos | `xfetch dev project ports` | Lee `EXPOSE` y entradas `ports` de Compose en archivos de contenedor. |
| Explicar CI | `xfetch dev ci explain` | Resume jobs, matriz y triggers de workflows desde archivos locales. |

## Límite con la capa `security`

La capa `security` es dueña de la colección de inventario, la firma/verificación
con OpenSSH, la comparación de reportes y la metadata de archivos (permisos,
owner, mode, inode, tamaños, timestamps). El hashing, la generación de
manifiestos, el escaneo de secretos y el manejo de claves SSH también pertenecen
allí. `dev` puede apuntar a archivos pero no debe leer secretos, hashear ni
firmar artefactos, ni reportar metadata de seguridad, por eso esas candidatas
quedan deliberadamente fuera de esta lista.
