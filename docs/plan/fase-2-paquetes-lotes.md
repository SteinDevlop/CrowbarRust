# Fase 2: Paquetes y lotes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** desempaquetar VPK y GMA, y descompilar carpetas o modelos dentro de un paquete.

**Architecture:** `cr-package` implementa `PackageReader`; `PackageSource` lo adapta a `ModelSource`, así `DecompileModel` no cambia.

**Tech Stack:** `binrw`, `crc32fast`, `rayon`, `proptest`.

**Spec:** `docs/requisitos.md` (F-03, F-04, F-12). Legacy: `Crowbar/Core/GamePackage/`, `Unpacker/`.

## Global Constraints

Las de [README](README.md#restricciones-globales).

## Review Focus

- Entrada con `../` o ruta absoluta dentro del paquete: se rechaza y se reporta, el resto se extrae (T04).
- Se abre `pak01_000.vpk` en lugar de `pak01_dir.vpk`: error que indica usar el `_dir` (T02).
- Falta un volumen numerado: fallan solo sus entradas (T02, T04).
- Tamaño de entrada mayor que el archivo: `Corrupt`, sin reservar esa memoria (T02, T03).
- Un modelo corrupto en un lote: se registra y el lote continúa (T04).

---

### P2-T01: Contrato de paquetes

**Files:** `crates/cr-package/{Cargo.toml,src/lib.rs}`, `crates/cr-app/src/package.rs`, `tests/package_contract.rs`

**Interfaces — Produces** (en `cr-app`):

```rust
pub struct PackageEntry { pub path: RelPath, pub size: u64, pub crc32: u32 }
pub enum PackageError { UnknownFormat, Corrupt { offset: u64, reason: &'static str },
    NotFound(String), UnsafePath(PathError), Io(std::io::Error) }
pub trait PackageReader: Send + Sync {
    fn entries(&self) -> Result<Vec<PackageEntry>, PackageError>;
    fn read(&self, path: &RelPath) -> Result<Vec<u8>, PackageError>;
}
pub struct PackageSource<'a> { pub package: &'a dyn PackageReader } // impl ModelSource
```

y `cr_package::open(path: &Path) -> Result<Box<dyn PackageReader>, PackageError>` (elige por magic). Suite `assert_reader_contract(reader, expected: &[(&str, &[u8])])`.

- [ ] Tests con un lector en memoria: `package_source_finds_companions_ignoring_case`; `lists_only_mdl_sorted`; la suite de contrato
- [ ] Run: `cargo test -p cr-app` → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(app): add package port and source (F-04)`

### P2-T02: Lector VPK

**Files:** `crates/cr-package/src/vpk.rs`, `tests/vpk.rs`

Magic `0x55AA1234`; v1 cabecera 12 bytes, v2 28 bytes. Árbol: extensión → carpeta → nombre, cadenas `\0`, cada nivel termina en cadena vacía; `" "` = vacío. Entrada: crc`u32`, preload`u16`, archiveIndex`u16`, offset`u32`, length`u32`, `0xFFFF`, preload. `archiveIndex 0x7FFF` = datos tras el árbol; si no, `<base>_NNN.vpk`. Titanfall (`196610`) y VtMB devuelven `UnknownFormat` (Q-05).

- [ ] Tests con archivos construidos en el test: `reads_v1_and_v2`; `joins_preload_and_body`; `reads_split_archive`; `missing_volume_fails_only_its_entries`; `opening_numbered_volume_suggests_dir`; `oversized_length_is_corrupt`; `proptest` sin panic; contrato
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(package): read vpk (F-12)`

### P2-T03: Lector GMA

**Files:** `crates/cr-package/src/gma.rs`, `tests/gma.rs`

`GMAD`, version`u8`, steamid`u64`, timestamp`u64`, si version > 1 lista de cadenas hasta una vacía, name, description, author, addonVersion`i32`; entradas: número`u32` (0 termina), ruta, size`i64`, crc`u32`; datos concatenados en orden. El legacy lee una sola cadena de contenido requerido: documentar la diferencia.

- [ ] Tests: `reads_entries_and_offsets`; `negative_size_is_corrupt`; `crc_mismatch_is_reported`; `proptest` sin panic; contrato
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(package): read gma (F-12)`

### P2-T04: Desempaquetar y descompilar por lotes

**Files:** `crates/cr-app/src/{unpack,batch}.rs`, `tests/{unpack,batch}.rs`

**Interfaces — Consumes:** P1-T02, P2-T01. **Produces:**

```rust
pub struct UnpackReport { pub written: usize, pub failed: Vec<(RelPath, String)> }
pub struct BatchReport { pub succeeded: Vec<RelPath>, pub failed: Vec<(RelPath, String)>,
    pub skipped: Vec<RelPath>, pub cancelled: bool }
pub struct SkipFlag; // Default; request(); take() -> bool (lee y limpia)
UnpackPackage::execute(&self, package: &dyn PackageReader, filter: Option<&str>, output: &dyn FileStore,
    progress: &dyn ProgressSink, cancel: &CancelToken) -> Result<UnpackReport, PackageError>
DecompileBatch { pub single: DecompileModel<'a> }
    ::execute(&self, source, recursive: bool, output, options, progress, cancel, skip: &SkipFlag)
    -> Result<BatchReport, DecompileError>
```

La salida de un lote conserva la ruta relativa del modelo. Para omitir el modelo actual, el lote envuelve `FileStore` y rechaza las escrituras tras `skip.request()`; el modelo se anota en `skipped`.

- [ ] Tests: `batch_continues_after_corrupt_model` (3 modelos, el 2.º corrupto → 2 éxitos, 1 fallo); `cancel_stops_before_next`; `skip_marks_current_and_continues`; `same_name_in_two_folders_does_not_collide`; `unpack_reports_unsafe_entry_and_continues`
- [ ] Run → FAIL · Implementar (`rayon`; orden del informe estable) · Run → PASS
- [ ] Commit: `feat(app): add unpack and batch decompile (F-03, F-12)`

### P2-T05: Comandos CLI

**Files:** `apps/cr-cli/src/{unpack,list,decompile}.rs`, `tests/cli_packages.rs`

`cr-cli list <paquete>`, `cr-cli unpack <paquete> -o <dir> [--filter <glob>]`, `cr-cli decompile <carpeta> [-r]`, `cr-cli decompile <paquete> [--model <ruta>]`.

- [ ] Tests: `decompiles_model_inside_vpk`; `decompiles_folder_recursively`; `partial_failure_exits_1_and_lists_failures`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(cli): add package and batch commands (F-03, F-04, F-12)`
