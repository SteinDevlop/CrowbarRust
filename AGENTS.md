# AGENTS.md — CrowbarRust

Punto de entrada para agentes de código. Léelo completo y abre solo el documento que tu tarea necesite.

## Estado

| Qué | Estado |
|---|---|
| Código Rust | **Workspace creado.** `crates/` y `apps/` con crates vacíos; CI y cargo-deny configurados. |
| Código fuente a portar | `ProyectosBase_Legacy/` (Crowbar, VB.NET, .NET Framework 4, WinForms). **Solo lectura.** |
| Requisitos | `docs/directives.md` (fuente de verdad; no editar sin petición del usuario). |

## Orden de autoridad

Si dos fuentes se contradicen, gana la primera y se reporta la contradicción:

1. `docs/directives.md`
2. `docs/decisiones.md`
3. El resto de `docs/`
4. El comportamiento del código legacy

## Qué leer según la tarea

| Tarea | Documento |
|---|---|
| Entender qué hay que construir | `docs/requisitos.md` |
| Elegir y ejecutar una tarea | `docs/plan/README.md` |
| Diseñar o revisar un tipo, trait o módulo | `docs/principios.md` |
| Saber en qué crate va algo | `docs/repositorio.md` |
| Entender dependencias y flujo de datos | `docs/arquitectura.md` |
| Escribir código, tests, commits | `docs/convenciones.md` |
| Añadir una dependencia | `docs/tecnologias.md` |
| Portar código del legacy | `docs/migracion.md` |
| Cambiar una decisión de diseño | `docs/decisiones.md` |

## Reglas que no se rompen

- **R-01** `cr-domain` no hace I/O ni depende de otro crate del workspace.
- **R-02** Un adaptador no depende de otro adaptador; se comunican por los puertos de `cr-app`.
- **R-03** Solo `apps/` construye implementaciones concretas y las inyecta.
- **R-04** Ningún `unwrap`, `expect` o `panic!` al procesar datos externos (archivos, red, procesos).
- **R-05** `unsafe` prohibido salvo en crates listados en `docs/convenciones.md`.
- **R-06** No modificar `ProyectosBase_Legacy/`.
- **R-07** No subir assets de juegos ni binarios de terceros (modelos de Valve, `studiomdl`, DLL).
- **R-08** Sin Docker, sin base de datos, sin runtime pesado.
- **R-09** El autorigger se documenta y se muestra como no disponible; no se implementa (`docs/requisitos.md`).

## Verificación antes de terminar

Aplica cuando exista el workspace de Cargo:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

Si cambiaste comportamiento, estructura o una decisión, actualiza el documento correspondiente en el mismo commit.
