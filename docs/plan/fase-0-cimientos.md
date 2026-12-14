# Fase 0: Cimientos Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** workspace compilable con las reglas de arquitectura verificadas automáticamente en Linux y Windows.

**Architecture:** workspace de Cargo según `docs/repositorio.md`; las reglas R-01 y R-02 se comprueban con un test sobre `cargo metadata`.

**Tech Stack:** Rust estable, Cargo, GitHub Actions, `cargo-deny`, `serde_json`.

**Spec:** `docs/requisitos.md` (NF-01–04), `docs/arquitectura.md`.

## Global Constraints

Las de [README](README.md#restricciones-globales).

## Review Focus

- Un adaptador añade otro adaptador como `dev-dependency`: permitido solo en `apps/`; el test también mira `dev-dependencies` (P0-T03).
- El CI pasa en Linux y falla en Windows por finales de línea: fijar `eol=lf` en fixtures (P0-T02).
- Una dependencia con licencia no permisiva entra de forma transitiva: `cargo deny` en CI (P0-T02).

---

### P0-T01: Workspace y crates vacíos

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `.gitignore`, `.gitattributes`
- Create: `crates/{cr-domain,cr-app,cr-mdl,cr-export,cr-platform}/{Cargo.toml,src/lib.rs}`
- Create: `apps/cr-cli/{Cargo.toml,src/main.rs}`

Los demás crates se crean en la fase que los usa (YAGNI).

**Interfaces:**
- Produces: `[workspace.dependencies]`, `[workspace.lints]`; miembros `crates/*`, `apps/*`.

- [ ] Crear `Cargo.toml` con `resolver = "3"`, `[workspace.package] edition = "2024"`, `rust-version = "1.85"`, `license = "CC-BY-SA-3.0"`, y `[workspace.lints.rust] unsafe_code = "forbid"`; cada crate declara `lints.workspace = true`
- [ ] `rust-toolchain.toml`: `channel = "stable"`, `components = ["rustfmt", "clippy"]`
- [ ] `.gitignore`: `/target`; `.gitattributes`: `tests/fixtures/** -text`, `*.rs text eol=lf`
- [ ] Run: `cargo build --workspace` → compila sin avisos
- [ ] Commit: `build: create cargo workspace (NF-02)`

### P0-T02: Integración continua y licencias

**Files:**
- Create: `.github/workflows/ci.yml`, `deny.toml`

**Interfaces:**
- Consumes: workspace de P0-T01.
- Produces: comprobación obligatoria `ci` en cada PR.

- [ ] `ci.yml`: matriz `ubuntu-latest`, `windows-latest`; pasos `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; job aparte `cargo deny check`
- [ ] `deny.toml`: `allow = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "Zlib", "Unicode-3.0"]`; crates propios como privados
- [ ] Run: `cargo deny check` → `advisories ok, bans ok, licenses ok, sources ok`
- [ ] Run: abrir PR → jobs en verde en ambos SO
- [ ] Commit: `ci: check formatting, lints, tests and licenses on linux and windows (NF-04)`

### P0-T03: Test de dependencias entre capas

**Files:**
- Create: `apps/cr-cli/tests/architecture.rs`
- Modify: `apps/cr-cli/Cargo.toml` (dev-dependency `serde_json`)

**Interfaces:**
- Produces: `fn violations(edges: &[(String, String)]) -> Vec<(String, String)>` y la lista `ADAPTERS`.

- [ ] Escribir el test

```rust
#[test]
fn layer_rules_reject_forbidden_edges() {
    let edge = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(violations(&[edge("cr-domain", "cr-app")]).len(), 1);
    assert_eq!(violations(&[edge("cr-app", "cr-mdl")]).len(), 1);
    assert_eq!(violations(&[edge("cr-mdl", "cr-export")]).len(), 1);
    assert!(violations(&[edge("cr-mdl", "cr-app"), edge("cr-cli", "cr-mdl")]).is_empty());
}

#[test]
fn workspace_respects_layer_rules() {
    assert_eq!(violations(&workspace_edges()), Vec::<(String, String)>::new());
}
```

- [ ] Run: `cargo test -p cr-cli --test architecture` → FAIL (`violations` no existe)
- [ ] Implementar `violations` con la tabla de `docs/arquitectura.md` (`cr-steam-ipc` permitido solo para `cr-workshop` y `cr-steam-helper`) y `workspace_edges()` con `cargo metadata --format-version 1 --no-deps` (incluye `dev-dependencies`)
- [ ] Run → PASS
- [ ] Commit: `test: enforce layer dependency rules (NF-01)`

### P0-T04: Cierre

**Files:**
- Modify: `AGENTS.md` (sección Estado), `README.md`

- [ ] Actualizar el estado: el workspace existe; comandos de verificación activos
- [ ] Run: los cuatro comandos de `AGENTS.md` → todo verde
- [ ] Commit: `docs: mark phase 0 complete`
