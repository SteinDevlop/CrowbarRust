# Fase 4: Empaquetado y revisión Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** empaquetar VPK y GMA, revisar modelos, mostrar el orden de búsqueda, decodificar VTF e inspeccionar MDL.

**Architecture:** nuevos puertos `PackageWriter`, `GameFiles`, `TextureDecoder`; la revisión y el inspector son casos de uso sin interfaz.

**Tech Stack:** `crc32fast`, `texpresso`, `image`, `serde_json`.

**Spec:** `docs/requisitos.md` (F-11, F-15–F-18). Legacy: `Packer/`, `GameSetup/GameInfoTxtFile.vb`.

## Global Constraints

Las de [README](README.md#restricciones-globales).

## Review Focus

- Carpeta vacía o salida dentro de la carpeta de entrada: error antes de escribir (T02).
- Empaquetado interrumpido: no queda un archivo de destino a medias (T02).
- `gameinfo.txt` con `|all_source_engine_paths|`, `|gameinfo_path|` y comodines `custom/*` (T04).
- VTF con dimensiones enormes o datos truncados: error, sin panic (T03).
- Material `patch` que incluye otro, con ciclo: se corta y se reporta (T05).

---

### P4-T01: Contrato

**Files:** `crates/cr-app/src/{package,game_files,texture,check}.rs`

**Interfaces — Produces:**

```rust
pub trait PackageWriter {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn Write) -> Result<(), PackageError>;
}
pub struct FileLocation { pub search_path: PathBuf, pub in_package: Option<PathBuf>, pub priority: usize }
pub trait GameFiles: Send + Sync {
    fn find_all(&self, path: &RelPath) -> Result<Vec<FileLocation>, StoreError>;
    fn read(&self, location: &FileLocation, path: &RelPath) -> Result<Vec<u8>, StoreError>;
}
pub struct RgbaImage { pub width: u32, pub height: u32, pub pixels: Vec<u8> }
pub enum TextureError { NotVtf, Unsupported(u32), Truncated }
pub trait TextureDecoder: Send + Sync { fn decode(&self, bytes: &[u8]) -> Result<RgbaImage, TextureError>; }
pub enum Finding { ChecksumMismatch(Companion), MissingCompanion(Companion),
    MissingMaterial(String), MissingTexture { material: String, texture: String } }
pub trait FolderFiles { fn files(&self) -> Result<Vec<(RelPath, Vec<u8>)>, StoreError>; }
pub trait AtomicOutput {
    fn write_with(&self, path: &Path,
        write: &mut dyn FnMut(&mut dyn Write) -> Result<(), PackageError>) -> Result<(), PackageError>;
}
pub trait PackageOpener {
    fn open(&self, path: &Path) -> Result<Box<dyn PackageReader>, PackageError>;
}
```

- [ ] Añadir los tipos · Run: `cargo test --workspace` → PASS · Commit: `feat(app): add writer, game files and texture ports (F-11)`

### P4-T02: Escritores VPK y GMA

**Files:** `crates/cr-package/src/{vpk_write,gma_write}.rs`, `crates/cr-app/src/pack.rs`, `crates/cr-platform/src/atomic.rs`, `tests/roundtrip.rs`

**Interfaces — Produces:** `VpkWriter { split_size: Option<u64> }`, `GmaWriter { title, description, author }` (ambos `PackageWriter`). `PackFolder { writer, output: &dyn AtomicOutput }::execute(input: &dyn FolderFiles, dest: &Path) -> Result<(), PackageError>`; `AtomicOutput` escribe a un temporal y renombra. El VPK dividido usa `VpkWriter::pack_split(&self, files, dir_path: &Path) -> Result<(), PackageError>`. `cr-platform` implementa `FolderFiles` y `AtomicOutput`.

- [ ] Tests: `proptest` empaquetar→leer devuelve lo mismo (VPK y GMA); `gma_has_trailing_crc`; `rejects_empty_input`; `rejects_output_inside_input`; `failed_pack_leaves_no_file`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Manual (H-02): el juego carga un VPK y un GMA generados
- [ ] Commit: `feat(package): write vpk and gma (F-11)`

### P4-T03: Texturas VTF y materiales VMT

**Files:** `crates/cr-texture/{Cargo.toml,src/{lib,vtf,vmt}.rs}`, `tests/`

`VtfDecoder` 7.0–7.5: RGBA8888, BGRA8888, BGR888, RGB888, DXT1, DXT3, DXT5; mip mayor, primer fotograma. `vmt::textures(&str)` devuelve `$basetexture`, `$bumpmap` e `include` (parser KeyValues propio y mínimo, por R-02).

- [ ] Tests con VTF 4×4 construidos: uno por formato; `truncated_is_error`; `oversized_dimensions_are_error`; `reads_basetexture_and_include`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(texture): decode vtf and read vmt (F-17)`

### P4-T04: Rutas de búsqueda

**Files:** `crates/cr-game/src/search.rs`, `tests/search.rs`

**Interfaces — Produces:** `SearchPaths::from_gameinfo(game_dir, packages: &dyn PackageOpener) -> Result<Self, KvError>` implementa `GameFiles`; recibe el puerto `PackageOpener` (P4-T01) en lugar de depender de `cr-package`, por R-02.

- [ ] Tests: `returns_every_copy_in_priority_order` (la misma ruta en carpeta y VPK → 2 resultados, `priority` 0 y 1); `expands_tokens_and_wildcards`; `lookup_ignores_case`; `missing_search_path_is_skipped`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(game): resolve gameinfo search paths (F-16)`

### P4-T05: Revisión e inspector

**Files:** `crates/cr-app/src/{check,inspect}.rs`, `tests/`

**Interfaces — Produces:** `CheckModel::execute(source, mdl, game: &dyn GameFiles) -> Result<Vec<Finding>, DecompileError>`; `InspectModel::execute(source, mdl) -> Result<ModelSummary, DecompileError>` con `ModelSummary { name, version, checksum, bones, materials, body_parts, sequences, triangles_per_lod }` (`serde::Serialize`).

Comparar checksums antes de decodificar, para informar todos los desajustes a la vez.

- [ ] Tests: `reports_all_checksum_mismatches`; `missing_material_searches_every_material_dir`; `missing_texture_names_its_material`; `include_cycle_terminates`; `summary_counts_triangles`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(app): add model check and inspector (F-15, F-18)`

### P4-T06: Comandos CLI

**Files:** `apps/cr-cli/src/{pack,check,inspect,find,texture}.rs`, `tests/`

`pack <carpeta> --format vpk|gma -o <archivo>`, `check <mdl> --game <n>` (salida 1 si hay hallazgos), `inspect <mdl> [--json]`, `find <ruta> --game <n>`, `texture <vtf> -o <png>`.

- [ ] Tests `assert_cmd`, uno por comando, sobre fixtures sintéticos
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(cli): add pack, check, inspect, find and texture (F-11, F-15, F-16, F-18)`
