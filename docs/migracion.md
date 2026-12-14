# Migración desde el legacy

Se reescribe el comportamiento, no se traduce línea a línea.

## Mapa

Rutas relativas a `ProyectosBase_Legacy/`.

| Legacy | Destino |
|---|---|
| `Crowbar/Core/GameModel/SourceModel*/*MdlFile*`, `CompiledFiles/` | `cr-mdl` |
| `…/SourceQcFile*`, `SourceSmdFile*`, `SourceVtaFile*`, `SourceVrdFile*` | `cr-export` |
| `…/SourceCommon/`, `SourceGlobal/` | `cr-domain` y `cr-mdl/common` |
| `Crowbar/Core/Decompiler/`, `Compiler/`, `Packer/`, `Unpacker/` | casos de uso en `cr-app` |
| `Crowbar/Core/GamePackage/` | `cr-package` |
| `Crowbar/Core/GameSetup/`, `GameApp/` | `cr-game` |
| `Crowbar/Core/Viewer/`, `MappingTool/` | `cr-tools` |
| `Crowbar/Core/Steam/`, `SteamAppInfos/`, `CrowbarSteamPipe/` | `cr-workshop`, `cr-steam-helper` |
| `Crowbar/Core/- Application/AppSettings.vb` | `cr-platform` |
| `Crowbar/Widgets/` | `cr-gui` (rediseño) |
| `CrowbarLauncher/`, `Core/Updater/` | No se porta por ahora (no figura en la directiva) |

Las reglas por juego de `SteamAppInfos/` pasan a ser datos o implementaciones de un trait, no ramas en el caso de uso.

## Versiones MDL en el legacy

Según `SourceModel.Create`. Es la referencia de paridad, no una garantía de que cada caso funcione.

| Versión | Clase | Nota en el código |
|---|---|---|
| 06 | `SourceModel06` | |
| 10 | `SourceModel10` | |
| 2531 | `SourceModel2531` | |
| 27–31 | `SourceModel31` | «NOT FULLY IMPLEMENTED YET» |
| 32 | `SourceModel32` | «NOT FULLY IMPLEMENTED YET» |
| 35, 36 | `SourceModel36` | «NOT FULLY IMPLEMENTED YET» |
| 37 | `SourceModel37` | «NOT FULLY IMPLEMENTED YET» |
| 44–49, 54–56, 58, 59 | `SourceModel49` | |
| 52 | `SourceModel52` | «TODO: Finish» |
| 53 | `SourceModel53` | «TODO: Finish» |

Las versiones 04 y 14 están desactivadas. 38 y 57 aparecen en `SupportedMdlVersion` pero `Create` no tiene decodificador para ellas.

## Fases

Cada fase termina con un binario utilizable y sus tests en verde en ambos SO.

| Fase | Entrega | Requisitos |
|---|---|---|
| 0 | Workspace, CI, `deny.toml`, comprobación de dependencias entre capas | NF-02, NF-04 |
| 1 | CLI: descompilar v44–49 a QC/SMD | F-01, F-02, F-05–F-07, F-19 |
| 2 | VPK/GMA: leer y desempaquetar; lotes | F-03, F-04, F-12 |
| 3 | Compilar, visor, Proton | F-08–F-10 |
| 4 | Empaquetar, revisión, rutas de búsqueda, VTF, inspector | F-11, F-15–F-18 |
| 5 | GUI y modo oscuro | F-21 |
| 6 | Workshop | F-13, F-14 |
| 7 | Resto de versiones MDL, DMX, conversor de imágenes | F-20, F-22 |

El autorigger (A-01) queda fuera de las fases.

## Estado de Phase 1 (completado)

Todas las tareas P1-T01 a P1-T17 están implementadas, compilan y pasan los 4 comandos de verificación de `AGENTS.md` (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`).

La rama `feat/fase-1-descompilador` contiene todo el trabajo de Phase 1.

## Estado de Phase 4 (completado)

Implementado y verificado con los 4 comandos de `AGENTS.md`:

- **F-17** (completado): crate `cr-texture` con `VtfDecoder` (VTF 7.0–7.5; RGBA8888, BGRA8888, RGB888, BGR888, DXT1, DXT3, DXT5; mip mayor, primer fotograma) implementando el puerto `TextureDecoder` de `cr-app`, `vmt::parse` (parser KeyValues propio y mínimo que extrae `$basetexture`, `$bumpmap` e `include`) y `png::encode`. El CLI expone `texture <vtf> -o <png>`.
- **F-11** (completado): escritores `vpk::write_vpk`/`gma::write_gma` en `cr-package` con round-trip contra los lectores, el puerto `PackageWriter` (`VpkWriter` con `split_size: Option<u64>` que rechaza explícitamente la división en lugar de ignorarla silenciosamente, `GmaWriter` con CRC32 final) y el caso de uso `PackFolder`, que rechaza carpetas vacías y destinos dentro de la entrada. `cr-platform` implementa `FolderFiles` (`DiskFolder`) y `AtomicOutput` (`DiskAtomicOutput`, temporal + renombrado: un fallo no deja destino a medias). El CLI expone `pack <carpeta> --format vpk|gma -o <archivo>`.
- **F-15** (completado): puertos `ModelChecksums`, `ModelMaterials`, `VmtParser` y `GameFiles` en `cr-app`, y `CheckModel`, que compara los checksums de VVD/VTX/PHY contra el MDL antes de decodificar y revisa materiales/texturas. `cr-mdl` extrae checksums (`MdlChecksums`) y referencias de material (`MdlMaterials`: `numtextures`/`textureindex` en 0xCC/0xD0 con estructuras de 44 bytes, y `numcdtextures`/`cdtextureindex` en 0xD4/0xD8 con offsets absolutos). `cr-game::game_files::FolderGameFiles` resuelve rutas dentro de la carpeta del juego y `cr-texture::vmt::StandardVmt` implementa el parser VMT, con corte de ciclos de `include`. El CLI expone `check <game_dir> <model.mdl>`.
- **F-16** (completado): `cr-game::search::search_file` y `cr-game::search_paths::SearchPaths`, que implementa `GameFiles` resolviendo `gameinfo.txt` (tokens `|gameinfo_path|` y `|all_source_engine_paths|`, comodines `*`, descarte de rutas inexistentes, búsqueda sin distinguir mayúsculas) y consulta carpetas y VPK a través del puerto `PackageOpener` (`cr-package::opener::VpkOpener`). El CLI expone `find <game_dir> <ruta_relativa>` y `check` usa estas rutas.
- **F-18** (completado): `cr-cli inspect <model.mdl> [--json]`, que muestra nombre, versión, checksum, huesos, materiales, body parts, secuencias y triángulos por LOD. `cr-app::inspect::InspectModel` combina el puerto `ModelInspector` (`cr-mdl::inspect::InspectMdl` para MDL v44–49, que lee `Header`, `read_material_refs` y cuenta triángulos por LOD desde VTX v7 con `read_lod_triangles`) con `load_model_files`. Con `--json` emite `ModelSummary` serializado con serde. CLI tests para `inspect` (incluido `--json`), `pack`, `texture`, `check` y `find` en `apps/cr-cli/tests/`.

## Cómo portar un módulo

1. Leer el código legacy y anotar entradas, salidas y casos especiales.
2. Generar la salida de referencia con Crowbar legacy sobre un modelo propio.
3. Escribir el test de paridad.
4. Implementar siguiendo `principios.md`.
5. Documentar toda diferencia intencionada con el legacy.
