#![allow(dead_code)]

//! cr-gui::app_state — estado compartido que conecta todas las capas.
//!
//! Orquesta cr-app (casos de uso), cr-tools (runners), cr-game (detección),
//! cr-package (escritores), cr-mdl (inspector) y cr-platform (archivos).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use cr_app::package::PackageOpener;
use cr_app::ports::{
    CancelToken as AppCancelToken, ModelSource, ProgressEvent, ProgressSink, RelPath, StoreError,
};
use cr_app::tools::{GameSetup, Settings, SettingsStore, ThemeChoice, ToolCommand, ToolRunner};
use cr_app::unpack::SkipFlag;

use cr_platform::atomic::DiskAtomicOutput;
use cr_platform::folder::DiskFolder;

use cr_game::setup::detect as detect_games;

use cr_package::gma::GmaWriter;
use cr_package::opener::{GmaOpener, VpkOpener};
use cr_package::vpk::VpkWriter;

use cr_mdl::checksums::MdlChecksums;
use cr_mdl::inspect::InspectMdl;
use cr_mdl::materials::MdlMaterials;

use cr_texture::vmt::StandardVmt;

use std::thread;

/// Trabajo en segundo plano con nombre y estado.
pub struct Job {
    state: Arc<Mutex<JobState>>,
    cancelled: Arc<AtomicBool>,
    events: Arc<Mutex<Vec<ProgressEvent>>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Job {
    pub fn spawn<F>(f: F) -> Self
    where
        F: FnOnce(&dyn ProgressSink, &CancelToken) -> Result<(), String> + Send + 'static,
    {
        let state: Arc<Mutex<JobState>> = Arc::new(Mutex::new(JobState::Running));
        let cancelled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let events: Arc<Mutex<Vec<ProgressEvent>>> = Arc::new(Mutex::new(Vec::new()));

        let state_clone = state.clone();
        let cancelled_clone = cancelled.clone();
        let events_clone = events.clone();

        let handle = thread::spawn(move || {
            let sink = ProgressSinkAdapter {
                events: events_clone,
            };
            let cancel = CancelToken::new(cancelled_clone);

            let result = f(&sink, &cancel);

            let final_state = match result {
                Ok(()) => JobState::Done,
                Err(msg) => {
                    if cancel.is_cancelled() {
                        JobState::Cancelled
                    } else {
                        JobState::Failed(msg)
                    }
                }
            };

            *state_clone.lock().expect("job state mutex poisoned") = final_state;
        });

        Self {
            state,
            cancelled,
            events,
            handle: Some(handle),
        }
    }

    pub fn poll(&mut self) -> JobState {
        self.state.lock().expect("job state mutex poisoned").clone()
    }

    pub fn events(&self) -> Vec<ProgressEvent> {
        self.events.lock().expect("events mutex poisoned").clone()
    }

    pub fn state(&self) -> JobState {
        self.state.lock().expect("job state mutex poisoned").clone()
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.state(),
            JobState::Done | JobState::Failed(_) | JobState::Cancelled
        )
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

/// `ProgressSink` que escribe en el buffer de eventos de un Job.
struct ProgressSinkAdapter {
    events: Arc<Mutex<Vec<ProgressEvent>>>,
}

impl ProgressSink for ProgressSinkAdapter {
    fn report(&self, event: ProgressEvent) {
        self.events
            .lock()
            .expect("events mutex poisoned")
            .push(event);
    }
}

/// Token de cancelación para jobs.
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    fn new(cancelled: Arc<AtomicBool>) -> Self {
        Self { cancelled }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Estado compartido de la aplicación.
///
/// Todas las pantallas leen/escriben aquí. Los trabajos de fondo se ejecutan
/// mediante `Job` y reportan progreso al log panel.
pub struct AppState {
    /// Temas disponibles.
    pub theme: ThemeChoice,
    /// Almacén de configuración persistente.
    pub settings_store: Box<dyn SettingsStore>,
    /// Juegos detectados.
    pub games: Vec<GameSetup>,
    /// Juego actualmente seleccionado.
    pub selected_game: Option<usize>,
    /// Trabajos en segundo plano.
    pub jobs: Vec<GuiJob>,
    /// Mensajes del log.
    pub log: Vec<String>,
    /// Carpeta de trabajo actual para operaciones de archivos.
    pub current_folder: Option<PathBuf>,
}

impl AppState {
    pub fn new(store: Box<dyn SettingsStore>) -> Self {
        let mut state = Self {
            theme: ThemeChoice::System,
            settings_store: store,
            games: Vec::new(),
            selected_game: None,
            jobs: Vec::new(),
            log: Vec::new(),
            current_folder: None,
        };
        state.load_settings();
        state
    }

    /// Carga configuración persistente.
    pub fn load_settings(&mut self) {
        match self.settings_store.load() {
            Ok(settings) => {
                self.theme = settings.theme;
                self.games = settings.games;
            }
            Err(e) => self.log(format!("No se pudo cargar configuración: {e:?}")),
        }
    }

    /// Guarda configuración persistente.
    pub fn save_settings(&mut self) {
        let settings = Settings {
            games: self.games.clone(),
            theme: self.theme,
        };
        if let Err(e) = self.settings_store.save(&settings) {
            self.log(format!("No se pudo guardar configuración: {e:?}"));
        }
    }

    /// Detecta juegos instalados en una biblioteca de Steam.
    pub fn detect_games(&mut self, library: &Path) {
        self.log(format!("Escaneando biblioteca: {}", library.display()));
        match detect_games(library) {
            Ok(games) => {
                self.games = games;
                self.selected_game = if self.games.is_empty() { None } else { Some(0) };
                self.log(format!("Se detectaron {} juego(s)", self.games.len()));
            }
            Err(e) => self.log(format!("Error detectando juegos: {e:?}")),
        }
    }

    /// Selecciona un juego por índice.
    pub fn select_game(&mut self, index: usize) {
        if index < self.games.len() {
            self.selected_game = Some(index);
        }
    }

    /// Devuelve el juego seleccionado, si lo hay.
    pub fn selected_game(&self) -> Option<&GameSetup> {
        self.selected_game.and_then(|i| self.games.get(i))
    }

    /// Agrega un mensaje al log.
    pub fn log(&mut self, msg: impl ToString) {
        self.log.push(msg.to_string());
        if self.log.len() > 10000 {
            self.log.drain(0..self.log.len() - 10000);
        }
    }

    /// Ejecuta un trabajo en segundo plano.
    pub fn spawn_job<F>(&mut self, name: &str, f: F)
    where
        F: FnOnce(&dyn ProgressSink, &CancelToken) -> Result<(), String> + Send + 'static,
    {
        let job = GuiJob::spawn(name.to_string(), f);
        self.jobs.push(job);
    }

    /// Limpia trabajos terminados y drena sus eventos al log.
    pub fn reap_jobs(&mut self) {
        let mut new_jobs = Vec::new();
        for job in std::mem::take(&mut self.jobs) {
            if job.is_terminal() {
                for event in job.events() {
                    match event {
                        ProgressEvent::Started(p) => self.log(format!("Iniciado: {}", p.as_str())),
                        ProgressEvent::Line(line) => self.log(line),
                        ProgressEvent::Finished(p) => {
                            self.log(format!("Finalizado: {}", p.as_str()))
                        }
                        ProgressEvent::Failed(p, msg) => {
                            self.log(format!("Error en {}: {msg}", p.as_str()))
                        }
                        ProgressEvent::Warning(w) => self.log(format!("Advertencia: {w:?}")),
                    }
                }
            } else {
                new_jobs.push(job);
            }
        }
        self.jobs = new_jobs;
    }

    /// Devuelve los mensajes del log para mostrar.
    pub fn log_messages(&self) -> Vec<String> {
        self.log.clone()
    }
}

/// Trabajo en segundo plano con nombre y estado.
pub struct GuiJob {
    name: String,
    inner: Job,
}

impl GuiJob {
    pub fn spawn<F>(name: String, f: F) -> Self
    where
        F: FnOnce(&dyn ProgressSink, &CancelToken) -> Result<(), String> + Send + 'static,
    {
        let state = Job::spawn(f);
        Self { name, inner: state }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state(&self) -> JobState {
        self.inner.state()
    }

    pub fn events(&self) -> Vec<ProgressEvent> {
        self.inner.events()
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.state(),
            JobState::Done | JobState::Failed(_) | JobState::Cancelled
        )
    }

    pub fn cancel(&self) {
        self.inner.cancel();
    }
}

/// Estado de un trabajo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobState {
    Running,
    Done,
    Failed(String),
    Cancelled,
}

/// Almacén de configuración persistente basado en TOML en disco.
#[derive(Debug, Clone, Default)]
pub struct TomlSettingsStore {
    path: PathBuf,
}

impl TomlSettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl SettingsStore for TomlSettingsStore {
    fn load(&self) -> Result<Settings, StoreError> {
        match std::fs::read_to_string(&self.path) {
            Ok(content) => toml::from_str(&content).map_err(|e| StoreError {
                path: self.path.to_string_lossy().to_string(),
                message: e.to_string(),
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings {
                games: Vec::new(),
                theme: ThemeChoice::System,
            }),
            Err(e) => Err(StoreError {
                path: self.path.to_string_lossy().to_string(),
                message: e.to_string(),
            }),
        }
    }

    fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        let content = toml::to_string(settings).map_err(|e| StoreError {
            path: self.path.to_string_lossy().to_string(),
            message: e.to_string(),
        })?;
        std::fs::write(&self.path, content).map_err(|e| StoreError {
            path: self.path.to_string_lossy().to_string(),
            message: e.to_string(),
        })
    }
}

/// Puerto `FileStore` que escribe en una carpeta de disco.
pub struct DiskFileStore {
    base_dir: PathBuf,
}

impl DiskFileStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }
}

impl cr_app::ports::FileStore for DiskFileStore {
    fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError> {
        let full = self.base_dir.join(path.as_str());
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StoreError {
                path: path.as_str().to_string(),
                message: e.to_string(),
            })?;
        }
        std::fs::write(&full, contents).map_err(|e| StoreError {
            path: path.as_str().to_string(),
            message: e.to_string(),
        })
    }
}

/// Puerto `ModelSource` que lee de una carpeta de disco.
pub struct DiskModelSource {
    base_dir: PathBuf,
}

impl DiskModelSource {
    pub fn new(base_dir: PathBuf) -> Self {
        Self { base_dir }
    }
}

impl cr_app::ports::ModelSource for DiskModelSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError> {
        let full = self.base_dir.join(path.as_str());
        match std::fs::read(&full) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(StoreError {
                path: path.as_str().to_string(),
                message: e.to_string(),
            }),
        }
    }

    fn list_models(&self, recursive: bool) -> Result<Vec<RelPath>, StoreError> {
        if !self.base_dir.exists() {
            return Ok(Vec::new());
        }
        let mut models = Vec::new();
        list_models_recursive(&self.base_dir, &self.base_dir, recursive, &mut models)?;
        Ok(models)
    }
}

fn list_models_recursive(
    base_dir: &Path,
    current_dir: &Path,
    recursive: bool,
    out: &mut Vec<RelPath>,
) -> Result<(), StoreError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(current_dir)
        .map_err(|e| StoreError {
            path: current_dir.to_string_lossy().to_string(),
            message: e.to_string(),
        })?
        .map(|e| {
            e.map(|e| e.path()).map_err(|e| StoreError {
                path: current_dir.to_string_lossy().to_string(),
                message: e.to_string(),
            })
        })
        .collect::<Result<_, _>>()?;
    entries.sort();

    for path in entries {
        if path.is_dir() {
            if recursive {
                list_models_recursive(base_dir, &path, recursive, out)?;
            }
        } else if path.is_file()
            && let Some(ext) = path.extension()
            && ext == "mdl"
        {
            let rel = path.strip_prefix(base_dir).map_err(|e| StoreError {
                path: path.to_string_lossy().to_string(),
                message: e.to_string(),
            })?;
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if let Ok(rp) = RelPath::new(&rel_str) {
                out.push(rp);
            }
        }
    }
    Ok(())
}

/// Runner de herramientas nativas para la GUI.
pub struct GuiToolRunner;

impl ToolRunner for GuiToolRunner {
    fn run(
        &self,
        command: &ToolCommand,
        progress: &dyn ProgressSink,
        cancel: &SkipFlag,
    ) -> Result<(), cr_app::tools::ToolError> {
        cr_tools::NativeRunner.run(command, progress, cancel)
    }
}

/// Caso de uso: compilar un modelo con studiomdl (sin estado mutable).
pub fn compile_model_impl(
    game: &GameSetup,
    qc_path: &str,
    sink: &dyn ProgressSink,
) -> Result<(), String> {
    let cancel = SkipFlag::default();
    let runner = GuiToolRunner;
    let command = ToolCommand {
        program: game.studiomdl.clone(),
        args: vec![std::ffi::OsString::from(qc_path)],
        working_dir: Some(game.game_dir.clone()),
        env: Vec::new(),
    };
    runner
        .run(&command, sink, &cancel)
        .map_err(|e| format!("{e:?}"))
}

/// Caso de uso: descompilar modelo (implementación básica).
pub fn decompile_model_impl(
    input: &str,
    _output: &str,
    _recursive: bool,
    sink: &dyn ProgressSink,
) -> Result<(), String> {
    use cr_app::ports::RelPath;
    use cr_app::registry::DecoderRegistry;

    let input_path = std::path::Path::new(input);
    let mdl_name = input_path
        .file_name()
        .ok_or("Ruta inválida")?
        .to_string_lossy()
        .to_string();

    let source = crate::app_state::DiskModelSource::new(
        input_path
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf(),
    );

    let mdl_bytes = source
        .read(&RelPath::new(&mdl_name).map_err(|e| format!("{e:?}"))?)
        .map_err(|e| format!("{e:?}"))?
        .ok_or("MDL no encontrado")?;

    if mdl_bytes.len() < 8 || &mdl_bytes[0..4] != b"IDST" {
        return Err("No es un MDL válido".to_string());
    }
    let version = u32::from_le_bytes([mdl_bytes[4], mdl_bytes[5], mdl_bytes[6], mdl_bytes[7]]);

    sink.report(cr_app::ports::ProgressEvent::Line(format!(
        "MDL: {mdl_name} (v{version})"
    )));

    let registry = DecoderRegistry::new(vec![]);
    let _decoder = registry
        .find(cr_app::ports::MdlVersion(version))
        .ok_or_else(|| format!("Decoder para MDL v{version} no implementado aún."))?;

    sink.report(cr_app::ports::ProgressEvent::Finished(
        RelPath::new(&mdl_name).map_err(|e| format!("{e:?}"))?,
    ));
    Ok(())
}

/// Caso de uso: ver un modelo en el visor del juego (sin estado mutable).
///
/// Replica el comportamiento "View as replacement" de Crowbar legacy:
/// 1. Copia el modelo a `<game_dir>/crowbar/models/`.
/// 2. Modifica `<game_dir>/gameinfo.txt` para agregar la carpeta temporal
///    como ruta de búsqueda adicional (como hace el legacy con
///    GameInfoTxtFile.WriteNewGamePath).
/// 3. Cambia el working directory a `<game_dir>/crowbar/models/`.
/// 4. Lanza HLMV con `-olddialogs -game "<game_dir>" <modelo_relativo>`.
/// 5. Reverte el gameinfo.txt al terminar.
pub fn view_model_impl(
    game: &GameSetup,
    model_path: &str,
    sink: &dyn ProgressSink,
) -> Result<(), String> {
    let viewer = game.model_viewer.as_ref().ok_or_else(|| {
        let msg = "No hay visor configurado para este juego";
        sink.report(ProgressEvent::Failed(
            RelPath::new(model_path).unwrap_or_else(|_| RelPath::new("").unwrap()),
            msg.to_string(),
        ));
        msg.to_string()
    })?;
    let cancel = SkipFlag::default();
    let runner = GuiToolRunner;

    // Verificar que el modelo existe antes de lanzar el visor.
    let model_path_buf = std::path::PathBuf::from(model_path);
    if !model_path_buf.is_file() {
        let msg = format!("Modelo no encontrado: {model_path}");
        sink.report(ProgressEvent::Failed(
            RelPath::new(model_path).unwrap_or_else(|_| RelPath::new("").unwrap()),
            msg.clone(),
        ));
        return Err(msg);
    }

    // --- "View as replacement" como el legacy de Crowbar ---
    // Copiamos el modelo y sus archivos hermanos a una carpeta temporal
    // dentro del juego para que HLMV pueda encontrarlos en contexto.
    let temp_game_dir = game.game_dir.join("crowbar");
    let temp_models_dir = temp_game_dir.join("models");

    let model_file_name = model_path_buf
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let temp_model_path = temp_models_dir.join(&model_file_name);

    // Crear directorios y copiar el modelo.
    if let Err(e) = std::fs::create_dir_all(&temp_models_dir) {
        let msg = format!("No se pudo crear carpeta temporal: {e}");
        sink.report(ProgressEvent::Failed(
            RelPath::new(model_path).unwrap_or_else(|_| RelPath::new("").unwrap()),
            msg.clone(),
        ));
        return Err(msg);
    }

    // Copiar archivos hermanos del modelo (.phy, .vtx, .vvd, .ani, etc.),
    // igual que hace el legacy de Crowbar en CreateReplacementModelFiles.
    let model_stem = model_path_buf
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let model_parent = model_path_buf
        .parent()
        .unwrap_or(std::path::Path::new("."));

    let mut copied_files: Vec<std::path::PathBuf> = Vec::new();

    // Extensiones conocidas de acompañamiento de un MDL en Source.
    let sibling_extensions = [
        "phy", "vtx", "vvd", "ani", "dx80.vtx", "dx90.vtx", "dx11.vtx",
        "sw.vtx", "vtx",
    ];
    for ext in &sibling_extensions {
        let sibling_path = model_parent.join(format!("{model_stem}.{ext}"));
        if sibling_path.is_file() {
            let dest = temp_models_dir.join(sibling_path.file_name().unwrap());
            if let Err(e) = std::fs::copy(&sibling_path, &dest) {
                sink.report(ProgressEvent::Line(format!(
                    "Advertencia: no se pudo copiar {ext}: {e}"
                )));
            } else {
                copied_files.push(dest);
            }
        }
    }

    if let Err(e) = std::fs::copy(&model_path_buf, &temp_model_path) {
        let msg = format!("No se pudo copiar el modelo al entorno temporal: {e}");
        sink.report(ProgressEvent::Failed(
            RelPath::new(model_path).unwrap_or_else(|_| RelPath::new("").unwrap()),
            msg.clone(),
        ));
        return Err(msg);
    }

    // Modificar gameinfo.txt para agregar la carpeta temporal como ruta de
    // búsqueda, exactamente como hace el legacy de Crowbar con
    // GameInfoTxtFile.WriteNewGamePath.
    let gameinfo_path = game.game_dir.join("gameinfo.txt");
    sink.report(ProgressEvent::Line(format!(
        "View as replacement: iniciando para {}",
        model_file_name
    )));
    let gameinfo_backup =
        match modify_gameinfo_for_replacement(&gameinfo_path, "crowbar") {
            Ok(b) => b,
            Err(e) => {
                sink.report(ProgressEvent::Failed(
                    RelPath::new(model_path)
                        .unwrap_or_else(|_| RelPath::new("").unwrap()),
                    format!("Error modificando gameinfo.txt: {e}"),
                ));
                return Err(e);
            }
        };

    // Lanzar HLMV apuntando al juego original. El modelo se pasa como ruta
    // relativa desde la carpeta models/ (working_dir), igual que el legacy.
    let game_dir_str = game.game_dir.to_string_lossy().to_string();
    let model_relative_str = model_file_name;

    sink.report(ProgressEvent::Line(format!(
        "Lanzando HLMV: {} -olddialogs -game \"{}\" {}",
        viewer.display(),
        game_dir_str,
        model_relative_str
    )));

    let args: Vec<OsString> = vec![
        OsString::from("-olddialogs"),
        OsString::from("-game"),
        OsString::from(game_dir_str),
        OsString::from(model_relative_str),
    ];

    let command = ToolCommand {
        program: viewer.clone(),
        args,
        working_dir: Some(temp_models_dir.clone()),
        env: Vec::new(),
    };
    let result = runner.run(&command, sink, &cancel);

    // Revertir el gameinfo.txt al terminar, como hace el legacy con
    // RevertGameInfoFile.
    if let Err(e) = std::fs::copy(&gameinfo_backup, &gameinfo_path) {
        sink.report(ProgressEvent::Line(format!(
            "No se pudo revertir gameinfo.txt: {e}"
        )));
    }
    let _ = std::fs::remove_file(&gameinfo_backup);

    // Eliminar archivos temporales de reemplazo (DeleteReplacementModelFiles).
    for f in &copied_files {
        let _ = std::fs::remove_file(f);
    }
    let _ = std::fs::remove_file(&temp_model_path);
    let _ = std::fs::remove_dir(&temp_models_dir);
    let _ = std::fs::remove_dir(&temp_game_dir);

    result.map_err(|e| {
        let msg = match e {
            cr_app::tools::ToolError::Failed(code) => {
                format!("HLMV cerró con código de salida {code}")
            }
            cr_app::tools::ToolError::Reported(msg) => format!("HLMV reportó: {msg}"),
            other => format!("{other:?}"),
        };
        if let Ok(rp) = RelPath::new(model_path) {
            sink.report(ProgressEvent::Failed(rp, msg.clone()));
        }
        msg
    })
}

/// Modifica `gameinfo.txt` para agregar una ruta de búsqueda en el bloque
/// `SearchPaths`, exactamente como hace el legacy de Crowbar con
/// `GameInfoTxtFile.WriteNewGamePath`.
///
/// Inserta al principio del bloque SearchPaths (justo después de la llave
/// de apertura del bloque), usando tabs de indentación. Es idempotente:
/// si ya existe una entrada `"Game" "<search_path>"` no duplica.
///
/// Hace un backup del archivo original y retorna su ruta para poder revertir
/// después.
fn modify_gameinfo_for_replacement(
    gameinfo_path: &std::path::Path,
    search_path: &str,
) -> Result<std::path::PathBuf, String> {
    // Hacer backup del gameinfo.txt original.
    let backup_path = gameinfo_path.with_extension("txt.crowbar-gui-backup");
    if let Err(e) = std::fs::copy(gameinfo_path, &backup_path) {
        return Err(format!("No se pudo hacer backup de gameinfo.txt: {e}"));
    }

    let content = std::fs::read_to_string(gameinfo_path)
        .map_err(|e| format!("No se pudo leer gameinfo.txt: {e}"))?;

    // Verificar si ya existe la entrada (idempotente).
    let search_line = format!("\"Game\" \"{search_path}\"");
    if content.lines().any(|l| l.trim() == search_line) {
        return Ok(backup_path);
    }

    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

    // Estrategia 1: Buscar bloque "SearchPaths" y insertar al principio
    // (justo después de la llave de apertura del bloque).
    let mut in_search_paths = false;
    let mut search_paths_brace_depth = 0i32;
    let mut search_paths_open_brace_line = None;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if !in_search_paths {
            if trimmed.contains("\"SearchPaths\"") {
                in_search_paths = true;
                search_paths_brace_depth = 0;
            }
            continue;
        }

        for ch in trimmed.chars() {
            match ch {
                '{' => {
                    search_paths_brace_depth += 1;
                    if search_paths_brace_depth == 1 {
                        search_paths_open_brace_line = Some(i);
                    }
                }
                '}' => {
                    search_paths_brace_depth -= 1;
                    if search_paths_brace_depth == 0 {
                        // Insertar justo después de la llave de apertura del
                        // bloque SearchPaths.
                        if let Some(open_line) = search_paths_open_brace_line {
                            let indent = "\t\t\t";
                            let new_line =
                                format!(r#"{indent}"Game" "{search_path}""#);
                            lines.insert(open_line + 1, new_line);
                            let new_content = lines.join("\n");
                            std::fs::write(gameinfo_path, &new_content)
                                .map_err(|e| {
                                    format!(
                                        "No se pudo escribir gameinfo.txt: {e}"
                                    )
                                })?;
                            return Ok(backup_path);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Estrategia 2: No se encontró SearchPaths. Buscar "FileSystem" y agregar
    // un bloque SearchPaths dentro de él.
    let mut in_filesystem = false;
    let mut filesystem_brace_depth = 0i32;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if !in_filesystem {
            if trimmed.contains("\"FileSystem\"") {
                in_filesystem = true;
                filesystem_brace_depth = 0;
            }
            continue;
        }

        for ch in trimmed.chars() {
            match ch {
                '{' => {
                    filesystem_brace_depth += 1;
                }
                '}' => {
                    filesystem_brace_depth -= 1;
                    if filesystem_brace_depth == 0 {
                        // Insertar antes del cierre de FileSystem.
                        let indent = "\t\t";
                        let new_lines = vec![
                            format!(r#"{indent}"SearchPaths""#),
                            format!(r#"{indent}{{""#),
                            format!(r#"{indent}\t"Game" "{search_path}""#),
                            format!(r#"{indent}}}"#),
                        ];
                        for (offset, nl) in new_lines.into_iter().enumerate()
                        {
                            lines.insert(i + offset, nl);
                        }
                        let new_content = lines.join("\n");
                        std::fs::write(gameinfo_path, &new_content)
                            .map_err(|e| {
                                format!(
                                    "No se pudo escribir gameinfo.txt: {e}"
                                )
                            })?;
                        return Ok(backup_path);
                    }
                }
                _ => {}
            }
        }
    }

    // Estrategia 3: No se encontró ni SearchPaths ni FileSystem. Agregar al
    // final del archivo.
    let new_lines: Vec<String> = vec![
        "".to_string(),
        "\"FileSystem\"".to_string(),
        "{".to_string(),
        "    \"SearchPaths\"".to_string(),
        "    {".to_string(),
        format!(r#"        "Game" "{search_path}""#),
        "    }".to_string(),
        "}".to_string(),
    ];
    for nl in new_lines {
        lines.push(nl);
    }
    let new_content = lines.join("\n");
    std::fs::write(gameinfo_path, &new_content)
        .map_err(|e| format!("No se pudo escribir gameinfo.txt: {e}"))?;
    Ok(backup_path)
}

/// Caso de uso: desempaquetar un paquete (sin estado mutable).
pub fn unpack_package_impl(
    package_path: &Path,
    output_dir: &Path,
    filter: Option<&str>,
    sink: &dyn ProgressSink,
) -> Result<usize, String> {
    use cr_app::ports::RelPath;
    let package = VpkOpener
        .open(package_path)
        .or_else(|_vpk_err| GmaOpener.open(package_path))
        .map_err(|e| {
            let msg = format!("{e:?}");
            if let Ok(rp) = RelPath::new(package_path.to_string_lossy().as_ref()) {
                sink.report(ProgressEvent::Failed(rp, msg.clone()));
            }
            msg
        })?;
    let store = DiskFileStore::new(output_dir.to_path_buf());
    let cancel = AppCancelToken::shared(Arc::new(AtomicBool::new(false)));
    let use_case = cr_app::unpack::UnpackPackage::new();
    let report = use_case
        .execute(&*package, filter, &store, sink, &cancel)
        .map_err(|e| format!("{e:?}"))?;
    Ok(report.written)
}

/// Caso de uso: empaquetar una carpena (sin estado mutable).
pub fn pack_folder_impl(
    input_folder: &Path,
    output_file: &Path,
    format: &str,
    _sink: &dyn ProgressSink,
) -> Result<(), String> {
    let source = DiskFolder::new(input_folder);
    let sink_output = DiskAtomicOutput;

    match format {
        "vpk" => {
            let pack = cr_app::pack::PackFolder {
                writer: &VpkWriter::default(),
                output: &sink_output,
            };
            pack.execute(&source, output_file)
                .map_err(|e| format!("{e:?}"))?;
        }
        "gma" => {
            let writer = GmaWriter {
                title: input_folder
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "crowbarrust".to_string()),
                description: String::new(),
                author: String::new(),
            };
            let pack = cr_app::pack::PackFolder {
                writer: &writer,
                output: &sink_output,
            };
            pack.execute(&source, output_file)
                .map_err(|e| format!("{e:?}"))?;
        }
        other => return Err(format!("Formato no soportado: {other}")),
    }
    Ok(())
}

/// Caso de uso: inspeccionar un MDL (sin estado mutable).
pub fn inspect_model_impl(
    model_path: &Path,
    _sink: &dyn ProgressSink,
) -> Result<cr_app::inspect::ModelSummary, String> {
    let source = DiskModelSource::new(model_path.parent().unwrap_or(Path::new(".")).to_path_buf());
    let name = model_path
        .file_name()
        .ok_or("Ruta de modelo inválida")?
        .to_string_lossy()
        .to_string();
    let rel = RelPath::new(&name).map_err(|e| format!("{e:?}"))?;
    let inspector = InspectMdl;
    let use_case = cr_app::inspect::InspectModel {
        inspector: &inspector,
    };
    let summary = use_case
        .execute(&source, &rel)
        .map_err(|e| format!("{e:?}"))?;
    Ok(summary)
}

/// Caso de uso: revisar materiales de un MDL (sin estado mutable).
pub fn check_model_impl(
    game_dir: &Path,
    model_path: &Path,
    _sink: &dyn ProgressSink,
) -> Result<Vec<cr_app::check::Finding>, String> {
    let source = DiskModelSource::new(game_dir.to_path_buf());
    let name = model_path
        .file_name()
        .ok_or("Ruta de modelo inválida")?
        .to_string_lossy()
        .to_string();
    let rel = RelPath::new(&name).map_err(|e| format!("{e:?}"))?;
    let materials = MdlMaterials;
    let checksums = MdlChecksums;
    let game_files = cr_game::game_files::FolderGameFiles::new(game_dir.to_path_buf());
    let vmt_parser = StandardVmt;
    let use_case = cr_app::check::CheckModel {
        checksums: &checksums,
        materials: Some(&materials),
        vmt: Some(&vmt_parser),
        game: Some(&game_files),
    };
    let findings = use_case
        .execute(&source, &rel)
        .map_err(|e| format!("{e:?}"))?;
    Ok(findings)
}
