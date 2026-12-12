# Fase 5: Interfaz gráfica Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `cr-gui` cubre las funciones de las fases 1–4 con modo oscuro.

**Architecture:** cada pantalla es un *view-model* sin `egui` (testeable) más una función de dibujo. Los casos de uso corren en un hilo y envían eventos por canal.

**Tech Stack:** `eframe`/`egui` 0.38, `rfd` 0.18.

**Spec:** `docs/requisitos.md` (F-17, F-18, F-21, A-01). Legacy: `Crowbar/Widgets/Main Tabs/`.

## Global Constraints

Las de [README](README.md#restricciones-globales). Textos en `apps/cr-gui/src/strings.rs`.

## Review Focus

- Trabajo largo: la ventana responde y se puede cancelar (T01).
- Un hilo de trabajo termina con error inesperado: la GUI lo muestra y no queda «en curso» (T01).
- Miles de líneas de log: se muestran con virtualización y tope de 10 000 (T01).
- Rutas arrastradas con caracteres no ASCII (T02).
- Archivo de configuración de otra versión o corrupto: arranca con valores por defecto sin sobrescribirlo (T03).

---

### P5-T01: Armazón y trabajos en segundo plano

**Files:** `apps/cr-gui/{Cargo.toml,src/{main,app,job,strings}.rs}`, `tests/job.rs`

**Interfaces — Produces:** `Job::spawn(f: impl FnOnce(&dyn ProgressSink, &CancelToken) -> Result<(), String> + Send + 'static) -> Job`; `Job::poll(&mut self) -> &JobState`; `JobState { Running, Done, Failed(String), Cancelled }`; `trait Screen { fn title(&self) -> &'static str; fn show(&mut self, ui: &mut egui::Ui, ctx: &mut AppContext); }`.

- [ ] Tests: `job_reports_events_in_order`; `panicking_job_becomes_failed`; `cancel_reaches_job`; `log_is_capped`
- [ ] Run: `cargo test -p cr-gui` → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(gui): add shell and background jobs (NF-02)`

### P5-T02: Pantallas Descompilar, Desempaquetar y Empaquetar

**Files:** `apps/cr-gui/src/screens/{decompile,unpack,pack}.rs`, `tests/screens_files.rs`

- [ ] Tests de view-model: `run_disabled_until_input_and_output`; `dropped_folder_switches_to_batch`; `skip_current_keeps_batch_running`; `dropped_non_ascii_path_is_preserved`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(gui): add decompile, unpack and pack screens (F-02, F-11, F-12)`

### P5-T03: Juegos, Compilar, Ver y tema

**Files:** `apps/cr-gui/src/screens/{games,compile,view,options}.rs`, `src/theme.rs`, `tests/screens_tools.rs`

Usa `ThemeChoice` y `SettingsStore` de P3-T01.

- [ ] Tests: `theme_roundtrips_in_settings`; `invalid_settings_keep_file_untouched`; `compile_requires_game`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(gui): add tool screens and dark mode (F-08, F-09, F-21)`

### P5-T04: Inspector, revisión, VTF y autorigger

**Files:** `apps/cr-gui/src/screens/{inspect,check,texture,autorig}.rs`, `tests/screens_inspect.rs`

La pantalla del autorigger muestra las tres categorías y el texto «No disponible»; sin botones activos ni lógica (R-09, Q-02).

- [ ] Tests: `inspector_formats_summary`; `texture_screen_keeps_aspect_ratio`; `autorig_screen_exposes_no_actions`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(gui): add inspector, check, texture and autorig placeholder (F-17, F-18)`

### P5-T05: Verificación visual

- [ ] Recorrer cada pantalla en tema claro y oscuro, en Linux y Windows; adjuntar capturas al PR
- [ ] Comprobar navegación con teclado y anotar carencias de accesibilidad en `docs/decisiones.md` (D-02)
- [ ] Commit: `docs: record gui verification`
