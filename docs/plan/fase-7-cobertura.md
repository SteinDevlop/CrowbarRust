# Fase 7: Cobertura Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** resto de versiones MDL, salida DMX y conversión de imágenes.

**Architecture:** cada familia es un `ModelDecoder` nuevo registrado en `apps/`; DMX es un `ModelExporter` más. Los casos de uso no cambian (P-O).

**Tech Stack:** `binrw`, `image`.

**Spec:** `docs/requisitos.md` (F-01, F-20, F-22); tabla de versiones en `docs/migracion.md`.

## Global Constraints

Las de [README](README.md#restricciones-globales). Una versión solo aparece en `cr-cli versions` cuando su paridad (H-01) está verificada.

## Review Focus

- Una familia sin terminar se anuncia como soportada: el registro solo incluye las verificadas (cada tarea).
- Modelos GoldSrc repartidos en `…T.mdl` y `…01.mdl`: se cargan o se dice cuál falta (P7-T01).
- Una versión sin decodificador (38, 57, 04, 14): `Unsupported` con su número (P7-T01).
- DMX con nombres que contienen comillas: escapados (P7-T10).
- Conversión que sobrescribe el original: siempre escribe un archivo nuevo (P7-T11).

---

## Plantilla de tarea de familia (P7-T01 a P7-T09)

Cada fila es una tarea independiente y aplica estos pasos:

**Files:** `crates/cr-mdl/src/<módulo>/`, `crates/cr-mdl/tests/<módulo>.rs`, registro en `apps/`.
**Interfaces:** un `ModelDecoder` propio; los campos nuevos del dominio van en un PR de contrato previo.

- [ ] Leer las clases legacy y listar en el PR cada estructura con tamaño y offsets
- [ ] Ampliar el constructor sintético y escribir tests de cabecera, huesos, malla y animación, más `proptest` sin panic
- [ ] Tests de registro: `unverified_family_is_not_listed`; `versions_38_57_4_14_are_unsupported_with_number`; en P7-T01, `missing_texture_mdl_is_named`
- [ ] Run: `cargo test -p cr-mdl --test <módulo>` → FAIL · Implementar · Run → PASS
- [ ] Paridad con `CR_CORPUS_DIR` (H-01); si el legacy estaba incompleto, documentar qué no se soporta
- [ ] Commit: `feat(mdl): decode <familia> (F-01)`

| Tarea | Módulo | Versiones | Legacy | Estado en legacy | Nota |
|---|---|---|---|---|---|
| P7-T01 | `v10` | 10 | `SourceModel10` | completo | Incluye `LoadPlan` de archivos `T` y de secuencia: PR de contrato: `ModelFiles.extra: Vec<(String, Vec<u8>)>` |
| P7-T02 | `v06` | 6 | `SourceModel06` | completo | |
| P7-T03 | `v44_49` | 54–56, 58, 59 | `SourceModel49` | completo | Vértice VVD con 16 bytes extra en 54–59 |
| P7-T04 | `v2531` | 2531 | `SourceModel2531` | completo | |
| P7-T05 | `v37` | 37 | `SourceModel37` | incompleto | |
| P7-T06 | `v35_36` | 35, 36 | `SourceModel36` | incompleto | |
| P7-T07 | `v32`, `v27_31` | 27–32 | `SourceModel32`, `31` | incompleto | Sin paridad posible donde el legacy no escribe |
| P7-T08 | `v52` | 52 | `SourceModel52` | pendiente | |
| P7-T09 | `v53` | 53 | `SourceModel53` | pendiente | |

«Completo» significa que el código no lleva marca de pendiente; no se ha ejecutado.

### P7-T10: Salida DMX

**Files:** `crates/cr-export/src/dmx/{mod,keyvalues2,mesh,animation}.rs`, `apps/cr-cli/src/decompile.rs`, `tests/dmx.rs`

**Interfaces — Produces:** `DmxExporter: ModelExporter`; `decompile --format smd|dmx`. Codificación `keyvalues2`, formato `model`; el QC referencia `.dmx`. Primer paso: fijar la versión de formato que acepta el `studiomdl` objetivo y registrarla en `docs/decisiones.md`.

- [ ] Tests: snapshot de malla y de animación; `escapes_quotes`; `element_ids_are_deterministic`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Manual (H-02): `studiomdl` compila la salida
- [ ] Commit: `feat(export): write dmx (F-20)`

### P7-T11: Conversor de imágenes (bloqueada por Q-03)

**Files:** `crates/cr-app/src/image.rs`, `crates/cr-texture/src/convert.rs`, `tests/convert.rs`

No empezar sin la respuesta a Q-03: fija formatos, dimensiones y tamaño máximo.

**Interfaces — Produces:** `ImageCriteria { max_bytes: u64, max_width: u32, max_height: u32, formats: Vec<ImageKind> }`, `ImageKind`, `trait ImageConverter { fn convert(&self, input: &[u8], criteria: &ImageCriteria) -> Result<Option<Vec<u8>>, TextureError>; }` (`None` = ya cumple).

- [ ] Actualizar este plan con los valores de Q-03
- [ ] Tests: `compliant_image_is_untouched`; `oversized_image_is_resized_keeping_aspect`; `result_respects_max_bytes`; `corrupt_input_is_error`; `never_overwrites_input`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(texture): convert non compliant images (F-22)`
