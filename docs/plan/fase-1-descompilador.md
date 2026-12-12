# Fase 1: Descompilador v44–49 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `cr-cli decompile <modelo.mdl> -o <dir>` genera QC, SMD, VTA y VRD para MDL 44–49.

**Architecture:** `cr-mdl` produce un `cr_domain::Model`; `cr-export` lo serializa; `cr-app` orquesta a través de puertos. El contrato (T01–T02) permite construir lectura y escritura en paralelo.

**Tech Stack:** `binrw` 0.15, `glam` 0.34, `thiserror` 2, `clap` 4.6, `insta`, `proptest`, `assert_cmd`.

**Spec:** `docs/requisitos.md` (F-01, F-02, F-05–F-07, F-19). Legacy: `Crowbar/Core/GameModel/SourceModel49/`, `CompiledFiles/`.

## Global Constraints

Las de [README](README.md#restricciones-globales). Además: números en SMD/VTA/QC con punto decimal y, en SMD, 6 decimales (`{:.6}`); enteros little-endian.

## Review Focus

- MDL truncado o con conteos enormes (`boneCount = i32::MAX`): error `Corrupt`, sin reservar memoria ni panic (T03).
- Nombres de material o modelo con `..` o ruta absoluta escribiendo fuera de `-o`: rechazados por `RelPath` (T02, T15).
- `.vvd`/`.vtx` de otro modelo (checksum distinto): `ChecksumMismatch`, no salida corrupta (T06).
- Archivo en mayúsculas en Linux (`MODEL.VVD`): se encuentra igual (T15).
- Nombres con bytes no UTF-8: se leen con sustitución y no abortan (T03).

---

## Estructura de archivos

```text
crates/cr-domain/src/   lib.rs ids.rs path.rs model.rs mesh.rs animation.rs physics.rs
crates/cr-app/src/      lib.rs ports.rs registry.rs progress.rs decompile.rs
crates/cr-mdl/src/      lib.rs common/{reader,header}.rs v44_49/{mod,bones,mesh,vvd,vtx,anim,flex,phy,rules}.rs
crates/cr-export/src/   lib.rs smd/{mod,reference,physics,animation}.rs vta.rs qc/{mod,model,sequence,physics}.rs vrd.rs
crates/cr-platform/src/ lib.rs folder.rs
apps/cr-cli/src/        main.rs decompile.rs versions.rs console.rs
crates/cr-mdl/tests/support/mod.rs   # constructor de MDL/VVD/VTX sintéticos
```

## Contrato

### P1-T01: Modelo de dominio

**Files:** Create: `crates/cr-domain/src/{ids,path,model,mesh,animation,physics}.rs` · Test: `crates/cr-domain/tests/path.rs`

**Interfaces — Produces** (todos `Debug, Clone`; los contenedores también `Default`):

```rust
pub struct MdlVersion(pub u32);  pub struct Checksum(pub i32);  pub struct BoneIndex(pub usize);

pub struct Model {
    pub name: String, pub version: MdlVersion, pub checksum: Checksum,
    pub bones: Vec<Bone>, pub materials: Vec<String>, pub material_dirs: Vec<String>,
    pub skin_families: Vec<Vec<usize>>, pub body_parts: Vec<BodyPart>,
    pub animations: Vec<Animation>, pub sequences: Vec<Sequence>,
    pub attachments: Vec<Attachment>, pub hitbox_sets: Vec<HitboxSet>,
    pub bone_controllers: Vec<BoneController>, pub ik_chains: Vec<IkChain>,
    pub flexes: Vec<Flex>, pub eyeballs: Vec<Eyeball>, pub collision: Option<Collision>,
    pub static_prop: bool,
}
pub struct Bone { pub name: String, pub parent: Option<BoneIndex>, pub position: Vec3,
    pub rotation: Vec3 /* euler XYZ, rad */, pub surface_prop: String,
    pub procedural: Option<ProceduralRule> }
pub enum ProceduralRule {
    AxisInterp { control: BoneIndex, axis: u8, positions: [Vec3; 6], rotations: [Vec3; 6] },
    QuatInterp { control: BoneIndex, triggers: Vec<QuatTrigger> },
    Jiggle(JiggleParams),
}
pub struct QuatTrigger { pub tolerance: f32, pub trigger: Vec3, pub position: Vec3, pub rotation: Vec3 }
pub struct JiggleParams { pub flags: u32, pub length: f32, pub tip_mass: f32, pub values: Vec<(&'static str, f32)> }

pub struct BodyPart { pub name: String, pub models: Vec<BodyModel> }
pub struct BodyModel { pub name: String, pub lods: Vec<Lod> }
pub struct Lod { pub switch_point: f32, pub meshes: Vec<Mesh> }
pub struct Mesh { pub material: usize, pub vertices: Vec<Vertex>, pub triangles: Vec<[u32; 3]> }
pub struct Vertex { pub position: Vec3, pub normal: Vec3, pub uv: Vec2, pub weights: Vec<Weight> }
pub struct Weight { pub bone: BoneIndex, pub value: f32 }

pub struct Animation { pub name: String, pub fps: f32, pub looping: bool, pub frames: Vec<Vec<BonePose>> }
pub struct BonePose { pub position: Vec3, pub rotation: Vec3 }
pub struct Sequence { pub name: String, pub activity: String, pub animations: Vec<usize>, pub events: Vec<Event> }
pub struct Event { pub cycle: f32, pub id: i32, pub options: String }
pub struct Attachment { pub name: String, pub bone: BoneIndex, pub position: Vec3, pub rotation: Vec3 }
pub struct HitboxSet { pub name: String, pub boxes: Vec<Hitbox> }
pub struct Hitbox { pub bone: BoneIndex, pub group: i32, pub min: Vec3, pub max: Vec3 }
pub struct BoneController { pub bone: BoneIndex, pub motion: u32, pub start: f32, pub end: f32, pub input: i32 }
pub struct IkChain { pub name: String, pub links: Vec<BoneIndex>, pub knee_direction: Vec3 }
pub struct Flex { pub name: String, pub body_part: usize, pub vertices: Vec<FlexVertex> }
pub struct FlexVertex { pub index: u32, pub position_delta: Vec3, pub normal_delta: Vec3 }
pub struct Eyeball { pub name: String, pub bone: BoneIndex, pub origin: Vec3, pub radius: f32, pub material: usize }
pub struct Collision { pub solids: Vec<Solid>, pub text: String }
pub struct Solid { pub bone: Option<BoneIndex>, pub mass: f32, pub hulls: Vec<Vec<[Vec3; 3]>> }

pub struct RelPath(/* separador '/' */);
pub enum PathError { Empty, Absolute(String), Traversal(String) }
impl RelPath {
    pub fn new(raw: &str) -> Result<Self, PathError>;
    pub fn as_str(&self) -> &str;
    pub fn with_extension(&self, ext: &str) -> Self;
    pub fn file_stem(&self) -> &str;
}
```

- [ ] Test

```rust
#[test]
fn normalizes_separators_and_rejects_escapes() {
    assert_eq!(RelPath::new("models\\props/crate.mdl").unwrap().as_str(), "models/props/crate.mdl");
    assert!(matches!(RelPath::new(""), Err(PathError::Empty)));
    assert!(matches!(RelPath::new("../x"), Err(PathError::Traversal(_))));
    assert!(matches!(RelPath::new("a/../../x"), Err(PathError::Traversal(_))));
    assert!(matches!(RelPath::new("/etc/x"), Err(PathError::Absolute(_))));
    assert!(matches!(RelPath::new("C:\\x"), Err(PathError::Absolute(_))));
}
```

- [ ] Run: `cargo test -p cr-domain` → FAIL
- [ ] Implementar los tipos y `RelPath`
- [ ] Run → PASS
- [ ] Commit: `feat(domain): add model types and safe relative paths (F-02)`

### P1-T02: Puertos, registro y caso de uso

**Files:** Create: `crates/cr-app/src/{ports,registry,progress,decompile}.rs` · Test: `crates/cr-app/tests/decompile.rs`

**Interfaces — Consumes:** P1-T01. **Produces:**

```rust
pub enum Companion { Mdl, Vvd, Vtx, Phy, Ani }
pub struct ModelFiles { pub mdl: Vec<u8>, pub vvd: Option<Vec<u8>>, pub vtx: Option<Vec<u8>>,
                        pub phy: Option<Vec<u8>>, pub ani: Option<Vec<u8>> }
pub enum DecodeError { NotMdl, Unsupported(MdlVersion), Missing(Companion),
    Corrupt { file: Companion, offset: u64, reason: &'static str }, ChecksumMismatch(Companion) }
pub enum Warning { PhyChecksumMismatch, MissingPhy, Unsupported(&'static str) }
pub struct Decoded { pub model: Model, pub warnings: Vec<Warning> }
pub trait ModelDecoder: Send + Sync {
    fn versions(&self) -> &[MdlVersion];
    fn decode(&self, files: &ModelFiles) -> Result<Decoded, DecodeError>;
    fn supports(&self, version: MdlVersion) -> bool { self.versions().contains(&version) }
}
pub fn peek_version(mdl: &[u8]) -> Result<MdlVersion, DecodeError>; // magic "IDST" + i32
impl DecoderRegistry {
    pub fn new(decoders: Vec<Box<dyn ModelDecoder>>) -> Self;
    pub fn find(&self, version: MdlVersion) -> Option<&dyn ModelDecoder>;
    pub fn versions(&self) -> Vec<MdlVersion>; // ordenadas, sin repetir
}

pub struct ExportOptions { pub qc: bool, pub reference_meshes: bool, pub lod_meshes: bool,
    pub physics: bool, pub animations: bool, pub vertex_animations: bool,
    pub procedural_bones: bool } // Default: todo true
pub struct ExportedFile { pub path: RelPath, pub contents: Vec<u8> }
pub enum ExportError { Inconsistent(&'static str), Path(PathError) }
pub trait ModelExporter: Send + Sync {
    fn export(&self, model: &Model, options: &ExportOptions) -> Result<Vec<ExportedFile>, ExportError>;
}

pub struct StoreError { pub path: String, pub message: String }
pub trait ModelSource {
    fn read(&self, path: &RelPath) -> Result<Option<Vec<u8>>, StoreError>;
    fn list_models(&self, recursive: bool) -> Result<Vec<RelPath>, StoreError>; // ordenada
}
pub trait FileStore { fn write(&self, path: &RelPath, contents: &[u8]) -> Result<(), StoreError>; }

pub enum ProgressEvent { Started(RelPath), Warning(Warning), Finished(RelPath),
                         Failed(RelPath, String), Line(String) }
pub trait ProgressSink: Send + Sync { fn report(&self, event: ProgressEvent); }
pub struct CancelToken; // Default; cancel(); is_cancelled() -> bool

pub fn load_model_files(source: &dyn ModelSource, mdl: &RelPath) -> Result<ModelFiles, DecompileError>;
pub enum DecompileError { Store(StoreError), Decode(DecodeError), Export(ExportError), NotFound(RelPath) }
pub struct DecompileReport { pub written: Vec<RelPath>, pub warnings: Vec<Warning> }
pub struct DecompileModel<'a> { pub registry: &'a DecoderRegistry, pub exporter: &'a dyn ModelExporter }
impl DecompileModel<'_> {
    pub fn execute(&self, source: &dyn ModelSource, mdl: &RelPath, output: &dyn FileStore,
                   options: &ExportOptions) -> Result<DecompileReport, DecompileError>;
}
```

`load_model_files` busca `vvd`, `phy`, `ani` y, para VTX, en orden `dx11.vtx`, `dx90.vtx`, `dx80.vtx`, `sw.vtx`, `vtx`.

- [ ] Tests con dobles en memoria: `loads_vtx_by_priority` (con `.dx80.vtx` y `.dx90.vtx` presentes elige `dx90`); `unknown_version_is_unsupported` (MDL `IDST` + 99 → `Unsupported(MdlVersion(99))` y 0 archivos escritos); `writes_every_exported_file`
- [ ] Run: `cargo test -p cr-app` → FAIL
- [ ] Implementar
- [ ] Run → PASS
- [ ] Commit: `feat(app): add decompile use case and ports (F-02)`

## Carril A: lectura (`cr-mdl`)

Todas las tareas amplían `V44To49Decoder: ModelDecoder` (versiones 44–49) y `tests/support/mod.rs`, que expone `ModelBuilder::new(version).bone(name, parent).material(name).quad().build() -> ModelFiles` (un bodypart, un modelo, una malla de 4 vértices y 2 triángulos).

### P1-T03: Lector acotado y cabecera

**Files:** `crates/cr-mdl/src/common/{reader,header}.rs`, `tests/{header.rs,support/mod.rs}`

**Interfaces — Produces:** `Cursor<'a>::new(data, Companion)`, `at(offset) -> Result<Self>`, `i32()`, `u16()`, `u8()`, `f32()`, `vec3()`, `fixed_str(len)`, `c_str()`, `count(value, item_size) -> Result<usize>` (falla si `value * item_size` excede el resto). `Header::read(&[u8]) -> Result<Header, DecodeError>`.

Cabecera: `IDST`(0), version(4), checksum(8), name[64] en 12, length en 76, vectores eye/illum/hull/view (80–151), flags(152). Pares count/offset: bones 156, controllers 164, hitboxsets 172, anims 180, sequences 188, textures 204, texture dirs 212, skinref/families/offset 220–228, bodyparts 232, attachments 240, flexdesc 260, flexcontrollers 268, flexrules 276, ikchains 284, mouths 292, poseparams 300, surfaceprop 308, keyvalues 312.

- [ ] Tests: `reads_name_version_checksum`; `reads_static_prop_flag`; `huge_bone_count_is_corrupt` (`boneCount = i32::MAX` → `Corrupt { file: Companion::Mdl, .. }`); `negative_offset_is_corrupt`; `non_utf8_name_is_replaced`; `proptest`: `Header::read` nunca hace panic con bytes arbitrarios
- [ ] Run: `cargo test -p cr-mdl --test header` → FAIL
- [ ] Implementar · Run → PASS
- [ ] Commit: `feat(mdl): parse v44-49 header with bounds checks (F-01)`

### P1-T04: Huesos, materiales, attachments, hitboxes

**Files:** `v44_49/bones.rs`, `tests/bones.rs`

Hueso = 216 bytes: name(0, relativo al hueso), parent(4), controllers[6] en 8, pos(32), quat(44), rot(60), pose_to_bone(96), flags(160), proc_type(164), proc_index(168), surfaceprop(176). Textura = 64 bytes (name relativo a la textura); directorios = array de `i32` absolutos.

- [ ] Tests: `parent_minus_one_is_none`; `reads_bone_names_and_pose`; `parent_out_of_range_is_corrupt`; `reads_skin_families`; `reads_attachment_and_hitbox_set`
- [ ] Run → FAIL · Implementar (portar `ReadBones`, `ReadTextures`, `ReadSkinFamilies`, `ReadAttachments`, `ReadHitboxSets`, `ReadBoneControllers`) · Run → PASS
- [ ] Commit: `feat(mdl): read bones, materials, attachments and hitboxes (F-05, F-06)`

### P1-T05: Geometría VVD

**Files:** `v44_49/vvd.rs`, `tests/vvd.rs`

**Interfaces — Produces:** `fn read_vertices(vvd: &[u8], checksum: Checksum) -> Result<Vec<Vertex>, DecodeError>` (LOD 0).

Cabecera 64 bytes: `IDSV`, version, checksum, lodCount, lodVertexCount[8], fixupCount, fixupOffset, vertexOffset, tangentOffset. Vértice 48 bytes: weights[3]`f32`, bones[3]`u8`, numBones`u8`, pos, normal, uv. Fixup 12 bytes: lod, sourceVertex, count. Con fixups, LOD 0 = concatenación en orden de los rangos con `lod >= 0`.

- [ ] Tests: `reads_weights_and_uv`; `applies_fixups_in_table_order` (fixups `[(1,2,2),(0,0,2)]` → índices `2,3,0,1`); `fixup_out_of_range_is_corrupt`; `checksum_mismatch`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(mdl): read vvd vertices and fixups (F-05)`

### P1-T06: Bodyparts, mallas, VTX y LODs

**Files:** `v44_49/{mesh,vtx}.rs`, `tests/mesh.rs`

**Interfaces — Consumes:** T03, T05. **Produces:** `Model::body_parts` completo.

MDL: bodypart 16 bytes; model 148; mesh 116. Índice VVD = `model.vertex_index / 48 + mesh.vertex_offset + orig_mesh_vert_id`. VTX: cabecera 36 bytes (version 7, checksum en 16); bodypart 8, model 8, lod 12, mesh 9, stripgroup 25, vértice 9, strip 27. Algunos juegos usan stripgroup de 33 y strip de 35 bytes: si los offsets leídos no son coherentes, releer con esos tamaños (portar la heurística `theStripGroupAndStripUseExtraFields` de `SourceVtxFile07.vb`). Triángulos en orden `i, i+2, i+1`.

- [ ] Tests: `quad_yields_two_triangles_with_winding` (índices `0,1,2` → `[0,2,1]`); `lod_has_switch_point_and_fewer_triangles`; `detects_extended_strip_groups`; `missing_vtx` → `Missing(Companion::Vtx)`; `checksum_mismatch`; `vertex_index_out_of_range_is_corrupt`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(mdl): assemble meshes and lods from vtx (F-05)`

### P1-T07: Animaciones y secuencias

**Files:** `v44_49/anim.rs`, `tests/anim.rs`

**Interfaces — Produces:** `Model::animations`, `Model::sequences`, poses ya descomprimidas.

Portar `ReadLocalAnimationDescs`, `ReadAnimationSections`, `ReadAnimationMdlBlocks` (datos en `.ani`), `ReadMdlAnimValues`, `ReadSequenceDescs`, `ReadEvents`. Rotaciones `Quaternion48`, `Quaternion64` y Euler comprimido; posiciones `Vector48` y RLE por valor. El legacy corrigió NaN con `STUDIO_FRAME_CONST_POS2` (commit `6ff6f95`): cubrirlo.

- [ ] Tests: `decodes_quaternion48_identity`; `rle_repeats_last_value`; `const_pos2_frame_has_no_nan`; `reads_sections_across_ani_blocks`; `missing_ani_when_blocks_present` → `Missing(Companion::Ani)`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(mdl): decompress animations and sequences (F-05)`

### P1-T08: Flexes, ojos, IK, reglas procedurales y colisión

**Files:** `v44_49/{flex,rules,phy}.rs`, `tests/{flex,rules,phy}.rs`

Portar `ReadFlexDescs/Controllers/Rules`, `ReadVertAnims`, `ReadEyeballs`, `ReadIkChains`, `ReadAxisInterpBone`, `ReadQuatInterpBone`, `ReadJiggleBone` y `CompiledFiles/PhyFile/`. Un `.phy` con checksum distinto produce `Warning::PhyChecksumMismatch`, no error. La regla `aimat` se reporta como `Warning::Unsupported("aimat")` si el legacy tampoco la escribe; si la escribe, añadir su variante en un PR de contrato.

- [ ] Tests: `reads_flex_deltas`; `reads_eyeball`; `reads_ik_chain_links`; `reads_jiggle_axis_quat_rules`; `reads_one_convex_hull`; `phy_checksum_mismatch_warns`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(mdl): read flexes, eyes, ik, procedural bones and collision (F-05, F-07)`

## Carril B: escritura (`cr-export`)

Consume solo `cr-domain`; los tests construyen `Model` a mano. `CrowbarExporter: ModelExporter` compone un escritor por formato. Antes de cada tarea, leer la función equivalente del legacy y copiar orden y formato.

### P1-T09: SMD de referencia y LOD

**Files:** `smd/{mod,reference}.rs`, `tests/smd_reference.rs`

Formato: `version 1`; `nodes` con líneas `  {i} "{name}" {parent|-1}`; `skeleton` / `  time 0` / `    {i} px py pz rx ry rz`; `triangles`: línea de material y 3 líneas `  {bone} px py pz nx ny nz u {1-v} {n} {bone weight}…`. Con `Model::static_prop` (bandera de cabecera que lee T03), posición y normal se escriben como `(y, -x, z)`.

- [ ] Test `writes_single_triangle` (snapshot `insta`) y `static_prop_rotates_axes` (posición `(1,2,3)` → `2.000000 -1.000000 3.000000`)
- [ ] Run: `cargo test -p cr-export` → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write reference and lod smd (F-05)`

### P1-T10: SMD de colisión y de animación

**Files:** `smd/{physics,animation}.rs`, `tests/smd_{physics,animation}.rs`

Portar `WriteTrianglesSectionForPhysics` (material `  phy`, transformación `TransformPhyVertex`) y la sección `skeleton` con un `time N` por fotograma.

- [ ] Tests: `physics_triangle_uses_phy_material`; `animation_writes_every_frame` (3 fotogramas → `time 0`, `time 1`, `time 2`)
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write physics and animation smd (F-05)`

### P1-T11: VTA y VRD

**Files:** `vta.rs`, `vrd.rs`, `tests/{vta,vrd}.rs`

Portar `SourceVtaFile49.vb` y `SourceVrdFile49.vb`. Nombres: `{modelo}_{bodypart+1:02}.vta`, `{modelo}.vrd`.

- [ ] Tests: snapshot de un flex con 1 vértice; snapshot de un hueso axisinterp y uno quatinterp; sin reglas no se genera `.vrd`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write vta and vrd (F-06, F-07)`

### P1-T12: QC — modelo y geometría

**Files:** `qc/{mod,model}.rs`, `tests/qc_model.rs`

Orden de `SourceQcFile49.vb`: `$modelname`, `$staticprop`, `$body`/`$model`/`$bodygroup` (con `eyeball`, `mouth`, `flex`), `$lod`, `$surfaceprop`, `$contents`, `$eyeposition`, `$illumposition`, `$cdmaterials`, `$texturegroup`, `$attachment`, `$hboxset`/`$hbox`, `$controller`, `$proceduralbones`, `$jigglebone`.

- [ ] Tests: snapshot con cada comando; `proceduralbones_only_when_vrd_exists`; `bone_controller_command` (F-07, escrito como `$controller`); `material_name_with_dotdot_never_leaves_output`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write qc model commands (F-05, F-06, F-07)`

### P1-T13: QC — secuencias e IK

**Files:** `qc/sequence.rs`, `tests/qc_sequence.rs`

`$ikchain`, `$ikautoplaylock`, `$weightlist`, `$animation`, `$sequence` (activity, fps, loop, events), `$includemodel`.

- [ ] Tests: snapshot de una secuencia con evento y cadena IK; dos secuencias con el mismo nombre no sobrescriben SMD (sufijo numérico)
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write qc sequences and ik (F-05)`

### P1-T14: QC — colisión

**Files:** `qc/physics.rs`, `tests/qc_physics.rs`

`$collisionmodel` para un sólido, `$collisionjoints` para varios; `$mass` y el texto de restricciones.

- [ ] Tests: `single_solid_uses_collisionmodel`; `several_solids_use_collisionjoints`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(export): write qc collision commands (F-05)`

## Carril C e integración

### P1-T15: Archivos en disco

**Files:** `crates/cr-platform/src/folder.rs`, `tests/folder.rs`

**Interfaces — Produces:** `FolderSource::new(root)` (`ModelSource`), `FolderStore::new(root)` (`FileStore`).

- [ ] Tests: `finds_companion_ignoring_case` (`MODEL.VVD` al pedir `model.vvd`); `list_models_recursive_is_sorted`; `write_creates_parent_directories`; `symlink_outside_root_is_rejected_on_write` (solo Unix)
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(platform): add folder source and store (F-02)`

### P1-T16: CLI

**Files:** `apps/cr-cli/src/{main,decompile,versions,console}.rs`, `tests/cli.rs`

`cr-cli versions` imprime una versión por línea desde el registro. `cr-cli decompile <mdl> -o <dir>` con `--no-qc --no-lods --no-physics --no-animations --no-vta --no-vrd`. Salida: 0 éxito, 1 error de descompilación, 2 uso incorrecto.

- [ ] Tests `assert_cmd`: `versions_lists_44_to_49`; `decompiles_synthetic_model` (crea `.qc` y `.smd`); `unsupported_version_exits_1_and_names_it`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(cli): add decompile and versions commands (F-01, F-19)`

### P1-T17: Paridad con el legacy (puerta H-01)

**Files:** `apps/cr-cli/tests/parity.rs`, `tests/fixtures/README.md`, `docs/migracion.md`

El test recorre `CR_CORPUS_DIR/<caso>/{input,expected}`, normaliza finales de línea y comentarios `//`, y compara números con tolerancia `1e-4`. Sin la variable, se omite con un mensaje.

- [ ] Escribir el comparador y su test `numbers_within_tolerance_match`
- [ ] Run: `CR_CORPUS_DIR=... cargo test -p cr-cli --test parity` → PASS, o registrar cada diferencia intencionada en `docs/migracion.md`
- [ ] Commit: `test: add legacy parity harness (F-02)`
