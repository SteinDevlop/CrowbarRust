# Convenciones

## Idioma

- Documentación: español.
- Identificadores, comentarios de código, commits y mensajes de log: inglés.
- Textos de interfaz: centralizados, para poder traducirlos.

## Código

- `rustfmt` por defecto; `clippy` sin avisos.
- Nombres estándar de Rust: `snake_case`, `PascalCase`, `SCREAMING_SNAKE_CASE`.
- Sin prefijos heredados del VB (`Source…`, `the…`): `theMdlFileData` → `mdl_data`.
- Newtypes para valores con significado (`MdlVersion`, `Checksum`, `BoneIndex`).
- Rutas del sistema con `std::path`; rutas internas de paquetes como tipo propio con separador `/`.
- Las rutas de modelos y materiales se comparan sin distinguir mayúsculas, también en Linux.
- `///` en toda API pública, con `# Errors` cuando devuelva `Result`.

## Errores

| Capa | Regla |
|---|---|
| `crates/` | `enum` propio con `thiserror`; incluye archivo y offset al parsear |
| `apps/` | `anyhow` para añadir contexto y presentar |

Cumple R-04: sin `unwrap`/`expect`/`panic!` sobre datos externos. En tests sí se permiten.

## Datos no confiables

Los modelos y paquetes descargados pueden ser maliciosos.

- Validar offsets y conteos antes de reservar memoria o saltar.
- Aritmética comprobada (`checked_add`, `checked_mul`).
- Al desempaquetar, rechazar rutas absolutas o con `..`.
- Lanzar procesos con argumentos separados, nunca construyendo una línea de shell.

## `unsafe`

`unsafe_code = "forbid"` en el workspace. Excepciones admitidas solo si aparece FFI propio (p. ej. LZHAM, Q-05): en un crate dedicado, con comentario `// SAFETY:` y registro en esta sección. Hoy no hay ninguno.

## Logs

`tracing`, con campos estructurados (`path`, `version`). Las bibliotecas no usan `println!`.

## Tests

| Tipo | Qué cubre | Herramienta |
|---|---|---|
| Unitario | Parsers y conversiones | `cargo test` |
| Contrato | Todas las implementaciones de un puerto | función genérica compartida |
| Paridad | Salida frente a Crowbar legacy | `insta` |
| Propiedades | Parsers ante bytes arbitrarios; empaquetar→desempaquetar | `proptest` |
| CLI | Comandos de punta a punta | `assert_cmd` |

Los fixtures deben ser propios (R-07). Para pruebas con modelos reales del usuario, leer la ruta de `CR_CORPUS_DIR` y omitir el test si no está definida.

Todo bug corregido lleva un test que falla sin la corrección.

## Git

- Ramas: `feat/…`, `fix/…`, `docs/…`, `refactor/…`.
- [Conventional Commits](https://www.conventionalcommits.org/) con el requisito: `feat(mdl): decode v49 bones (F-02)`.
- Un commit, un cambio coherente. No se sube directamente a la rama principal.

## Definición de terminado

1. Pasan los comandos de verificación de `AGENTS.md`.
2. Funciona en Linux y Windows.
3. Cumple el checklist de `principios.md`.
4. La documentación afectada está actualizada.
