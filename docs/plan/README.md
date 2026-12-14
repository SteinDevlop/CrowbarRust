# Plan de trabajo agéntico

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement these plans task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Esas dos skills no están en el repositorio: `npx skills add https://github.com/obra/superpowers --skill subagent-driven-development` (o `executing-plans`).

**Goal:** construir CrowbarRust completo (F-01 a F-22) en 8 fases, cada una con software utilizable.

**Spec:** `docs/directives.md`, desglosada en `docs/requisitos.md`. Diseño: `docs/arquitectura.md`.

## Fases

| Fase | Plan | Entrega verificable | Requisitos | Depende de |
|---|---|---|---|---|
| 0 | [Cimientos](fase-0-cimientos.md) | CI verde en Linux y Windows | NF-01–04 | — |
| 1 | [Descompilador](fase-1-descompilador.md) | `cr-cli decompile modelo.mdl -o salida` (v44–49) | F-01, 02, 05–07, 19 | 0 |
| 2 | [Paquetes y lotes](fase-2-paquetes-lotes.md) | Desempaquetar; descompilar carpetas y desde VPK/GMA | F-03, 04, 12 | 1 |
| 3 | [Herramientas externas](fase-3-herramientas.md) | Compilar y abrir visor, nativo y con Proton | F-08–10 | 1 |
| 4 | [Empaquetar y revisar](fase-4-empaquetado-revision.md) | Empaquetar, revisar, inspeccionar | F-11, 15–18 | 2, 3 |
| 5 | [Interfaz gráfica](fase-5-gui.md) | `cr-gui` con modo oscuro | F-17, 18, 21 | 4 |
| 6 | [Workshop](fase-6-workshop.md) | Descargar y publicar | F-13, 14 | 2, 3 (GUI: 5) |
| 7 | [Cobertura](fase-7-cobertura.md) | Resto de versiones MDL, DMX, imágenes | F-20, 22 | 1 (imágenes: 4) |

Las fases 2 y 3 pueden ir en paralelo. En la 7, cada familia MDL es independiente y puede empezar al cerrar la 1.

## Particionado

Cada fase tiene una **tarea de contrato** (tipos y traits) que se integra primero. Después, los **carriles** trabajan en paralelo porque no comparten archivos.

| Fase | Contrato | Carriles en paralelo | Integración |
|---|---|---|---|
| 0 | P0-T01 | P0-T02 · P0-T03 | P0-T04 |
| 1 | P1-T01, P1-T02 | **A** lectura (`cr-mdl`): T03–T08 · **B** escritura (`cr-export`): T09–T14 · **C** plataforma: T15 | T16, T17 |
| 2 | P2-T01 | **A** VPK: T02 · **B** GMA: T03 · **C** lotes: T04 | T05 |
| 3 | P3-T01 | **A** runners: T02, T03 · **B** juegos: T04 · **C** casos de uso: T05 | T06 |
| 4 | P4-T01 | **A** escritores: T02 · **B** texturas: T03 · **C** rutas: T04 | T05, T06 |
| 5 | P5-T01 | **A**: T02 · **B**: T03 · **C**: T04 | T05 |
| 6 | P6-T01, P6-T02 | **A** descarga: T03 · **B** publicación: T04 | T05 |
| 7 | — | una tarea por familia o función | — |

## Protocolo para agentes

1. **Tomar** una tarea cuyas dependencias estén integradas. Marcar su primera casilla en el mismo PR.
2. **Leer** `AGENTS.md`, `docs/principios.md`, la cabecera del plan de la fase y la tarea.
3. **Rama** `feat/P<fase>-T<nn>-<slug>`. Solo tocar los archivos listados; si hace falta otro, decirlo en el PR.
4. **TDD:** test que falla, implementación, test que pasa, commit.
5. **Contratos:** cambiar una firma de la sección *Interfaces* exige un PR propio que actualice el plan y avise a los carriles que la consumen.
6. **Revisión:** un agente sin el contexto del implementador comprueba requisito, checklist SOLID, R-01–R-09 y los casos de *Review Focus*.
7. **Cerrar:** CI verde en ambos SO y casillas marcadas.

`Cargo.toml` raíz y los registros en `apps/` son los puntos de conflicto: cambios mínimos y rebase antes de integrar.

## Puertas humanas

Un agente no puede resolverlas; al llegar a una, deja preparado lo demás y lo reporta.

| ID | Qué se necesita | Bloquea |
|---|---|---|
| H-01 | Corpus de paridad: modelos propios compilados con `studiomdl` y la salida de Crowbar legacy sobre ellos (requiere Windows y Source SDK) | Cierre de fase 1 y de cada familia en fase 7 |
| H-02 | Máquina con un juego Source y sus herramientas, en Windows y en Linux con Proton | Cierre de fases 3 y 4 |
| H-03 | Cuenta de Steam e ítem de prueba | Cierre de fase 6 |
| H-04 | Responder Q-01 a Q-06 (`docs/decisiones.md`) | Q-01: primera publicación. Q-02: P5-T04. Q-03: P7-T11. Q-05: paquetes de Titanfall. Q-06: P6-T04 |

Sin H-01, los tests usan archivos sintéticos: demuestran que el código hace lo especificado, **no** que coincide con modelos reales.

## Restricciones globales

- Rust estable, edición 2024; Linux y Windows.
- Sin Docker, sin base de datos, sin webview, sin `tokio`.
- `unsafe_code = "forbid"`; sin `unwrap`/`expect`/`panic!` sobre datos externos.
- Licencia del proyecto: CC BY-SA 3.0, con atribución a ZeqMacaw.
- Dependencias: solo licencias permisivas, declaradas en `[workspace.dependencies]`.

## Autorigger (A-01)

No tiene fase de implementación. Su única tarea es la sección «no disponible» de la GUI (P5-T04).
