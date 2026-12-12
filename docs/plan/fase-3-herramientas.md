# Fase 3: Herramientas externas Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** compilar QC con `studiomdl` y abrir HLMV, Hammer o el juego, en Windows y en Linux con Proton.

**Architecture:** los casos de uso construyen un `ToolCommand`; `ToolRunner` (nativo o Proton) lo ejecuta. `cr-game` descubre instalaciones.

**Tech Stack:** `std::process`, `serde`, `toml`.

**Spec:** `docs/requisitos.md` (F-08–F-10). Legacy: `Compiler/`, `Viewer/`, `MappingTool/`, `GameSetup/`.

## Global Constraints

Las de [README](README.md#restricciones-globales). Los procesos se lanzan con lista de argumentos, nunca mediante shell.

## Review Focus

- Rutas con espacios, comillas o `&` (p. ej. `Steam Library/Garry's Mod`): llegan como un solo argumento (T02, T05).
- `studiomdl` sale con código 0 pero imprime `ERROR:`: se informa como fallo (T05).
- Proton o prefijo ausente: mensaje que dice qué falta y dónde configurarlo (T03).
- Cancelar mata también los procesos hijos (T02).
- Varias bibliotecas de Steam en discos distintos, alguna desmontada: se ignora la ausente (T04).

---

### P3-T01: Contrato de herramientas

**Files:** `crates/cr-app/src/tools.rs`

**Interfaces — Produces:**

```rust
pub enum Engine { GoldSource, Source }
pub struct GameSetup { pub name: String, pub engine: Engine, pub game_dir: PathBuf,
    pub studiomdl: PathBuf, pub model_viewer: Option<PathBuf>, pub mapping_tool: Option<PathBuf>,
    pub executable: Option<PathBuf>, pub app_id: Option<u32> }
pub struct ToolCommand { pub program: PathBuf, pub args: Vec<OsString>,
    pub working_dir: Option<PathBuf>, pub env: Vec<(OsString, OsString)> }
pub enum ToolError { NotFound(PathBuf), Failed(i32), Reported(String /* línea ERROR: */),
    Cancelled, Io(std::io::Error) }
pub trait ToolRunner: Send + Sync {
    fn run(&self, command: &ToolCommand, progress: &dyn ProgressSink, cancel: &CancelToken)
        -> Result<(), ToolError>;
}
pub struct Settings { pub games: Vec<GameSetup>, pub theme: ThemeChoice }
pub enum ThemeChoice { System, Light, Dark }
pub trait SettingsStore {
    fn load(&self) -> Result<Settings, StoreError>; // archivo ausente = valores por defecto
    fn save(&self, settings: &Settings) -> Result<(), StoreError>;
}
```

`Engine`, `GameSetup`, `Settings` y `ThemeChoice` derivan `serde`.

- [ ] Añadir los tipos · Run: `cargo test --workspace` → PASS · Commit: `feat(app): add tool runner port (F-08)`

### P3-T02: Runner nativo

**Files:** `crates/cr-tools/{Cargo.toml,src/{lib,native,job}.rs}`, `tests/native.rs`

`NativeRunner`: emite cada línea de stdout/stderr como `ProgressEvent::Line`; bytes no UTF-8 se sustituyen. Matar el árbol: grupo de procesos en Unix; en Windows, `taskkill /T /F` (evita `unsafe`).

- [ ] Tests (el propio binario de test actúa como proceso hijo): `args_with_spaces_and_quotes_arrive_intact`; `nonzero_exit_is_failed`; `missing_program_is_not_found`; `cancel_kills_children`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(tools): run external tools natively (F-08)`

### P3-T03: Runner Proton

**Files:** `crates/cr-tools/src/proton.rs`, `tests/proton.rs`

**Interfaces — Produces:** `ProtonRunner { proton: PathBuf, compat_data: PathBuf, steam_root: PathBuf, inner: NativeRunner }`, `fn to_wine_path(&Path) -> OsString`.

Comando: `<proton> run <programa> <args>` con `STEAM_COMPAT_DATA_PATH` y `STEAM_COMPAT_CLIENT_INSTALL_PATH`. Los argumentos que son rutas absolutas existentes pasan a `Z:\…`.

- [ ] Tests con un script falso como `proton`: `wraps_command_and_sets_env`; `maps_unix_paths_to_z_drive`; `leaves_flags_untouched`; `missing_proton_is_not_found`
- [ ] Run → FAIL · Implementar (`#[cfg(unix)]`) · Run → PASS
- [ ] Commit: `feat(tools): run tools through proton (F-10)`

### P3-T04: Juegos instalados

**Files:** `crates/cr-game/{Cargo.toml,src/{lib,keyvalues,steam,setup}.rs}`, `tests/`

**Interfaces — Produces:** `keyvalues::parse(&str) -> Result<Node, KvError>` (conserva claves repetidas y orden); `steam::libraries(steam_root) -> Vec<PathBuf>` desde `steamapps/libraryfolders.vdf`; `setup::detect(library) -> Vec<GameSetup>`.

- [ ] Tests: `parses_nested_blocks_comments_and_quotes`; `unterminated_block_is_error`; `reads_multiple_libraries_skipping_missing`; `detects_game_with_bin_studiomdl`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(game): discover steam libraries and games (F-09)`

### P3-T05: Compilar y abrir

**Files:** `crates/cr-app/src/{compile,launch}.rs`, `tests/`

**Interfaces — Produces:** `compile_command(setup: &GameSetup, qc: &Path, extra: &[String]) -> ToolCommand`, `CompileModel::execute(...)`, `viewer_command(setup, mdl)`, `mapping_tool_command(setup)`, `game_command(setup, extra)`; los tres últimos devuelven `Result<ToolCommand, ToolError>`.

`studiomdl`: `-game <game_dir>` (solo `Source`), opciones, `<qc>`. HLMV en `Source` (juego con `gameinfo.txt`): `-olddialogs -game <dir> <mdl>`; para GoldSource, replicar la otra rama de `Viewer.vb`.

- [ ] Tests: `source_compile_adds_game_flag`; `goldsource_compile_omits_it`; `error_line_marks_failure_despite_exit_zero`; `missing_viewer_is_not_found`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(app): compile and launch use cases (F-08, F-09)`

### P3-T06: CLI, configuración y validación (puerta H-02)

**Files:** `crates/cr-platform/src/settings.rs`, `apps/cr-cli/src/{games,compile,open}.rs`, `tests/`

`settings.toml` en `%APPDATA%\CrowbarRust` o `$XDG_CONFIG_HOME/crowbarrust`. Comandos: `games detect|list`, `compile <qc> --game <nombre>`, `open viewer|hammer|game`.

- [ ] Tests: `settings_roundtrip`; `corrupt_settings_reports_path_and_keeps_file`; `compile_with_fake_studiomdl`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Manual (H-02): descompilar → compilar → abrir en HLMV, en Windows y en Proton; anotar el resultado en el PR
- [ ] Commit: `feat(cli): add game setup, compile and open commands (F-08, F-09, F-10)`
