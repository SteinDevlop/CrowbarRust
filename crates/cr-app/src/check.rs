//! cr-app::check — caso de uso: revisar un modelo (F-15).
//!
//! Compara los checksums de los archivos compañeros (VVD, VTX, PHY) con el
//! del MDL antes de decodificar, para informar todos los desajustes a la vez.
//! Opcionalmente revisa materiales (`$cdmaterials`) y sus texturas.

use std::collections::HashSet;

use crate::decompile::{DecompileError, load_model_files};
use crate::game_files::GameFiles;
use crate::ports::{Companion, DecodeError, ModelFiles, ModelSource, RelPath};

/// Hallazgo de la revisión de un modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    ChecksumMismatch(Companion),
    MissingCompanion(Companion),
    MissingMaterial(String),
    MissingTexture { material: String, texture: String },
}

/// Puerto: extrae los checksums de los compañeros presentes en un modelo.
///
/// Lo implementan los adaptadores de formato (cr-mdl); cr-app no conoce el
/// layout binario.
pub trait ModelChecksums: Send + Sync {
    fn checksums(&self, files: &ModelFiles) -> Result<Vec<(Companion, i32)>, DecodeError>;
}

/// Materiales referenciados por un MDL: carpetas `$cdmaterials` y nombres.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaterialRefs {
    /// Carpetas `$cdmaterials` (relativas a `materials/`).
    pub dirs: Vec<String>,
    /// Nombres de material (sin extensión).
    pub materials: Vec<String>,
}

/// Puerto: extrae las referencias de material de un MDL.
pub trait ModelMaterials: Send + Sync {
    fn materials(&self, mdl: &[u8]) -> Result<MaterialRefs, DecodeError>;
}

/// Datos relevantes de un material VMT.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VmtInfo {
    pub basetexture: Option<String>,
    pub bumpmap: Option<String>,
    pub include: Option<String>,
}

/// Puerto: parsea un material VMT.
pub trait VmtParser: Send + Sync {
    fn parse(&self, source: &str) -> VmtInfo;
}

/// Caso de uso: revisar un modelo antes de decodificarlo.
pub struct CheckModel<'a> {
    pub checksums: &'a dyn ModelChecksums,
    /// Revisión de materiales; `None` la desactiva.
    pub materials: Option<&'a dyn ModelMaterials>,
    /// Parser VMT; requerido con `materials` y `game`.
    pub vmt: Option<&'a dyn VmtParser>,
    /// Acceso a los archivos del juego; requerido con `materials`.
    pub game: Option<&'a dyn GameFiles>,
}

impl<'a> CheckModel<'a> {
    /// Crea un `CheckModel` que solo revisa checksums.
    pub fn checksums_only(checksums: &'a dyn ModelChecksums) -> Self {
        Self {
            checksums,
            materials: None,
            vmt: None,
            game: None,
        }
    }

    /// Devuelve todos los hallazgos encontrados.
    ///
    /// El checksum del MDL es la referencia; cada compañero presente cuyo
    /// checksum difiera produce un `Finding::ChecksumMismatch`. Si hay
    /// `materials`+`vmt`+`game`, revisa además materiales y texturas.
    pub fn execute(
        &self,
        source: &dyn ModelSource,
        mdl: &RelPath,
    ) -> Result<Vec<Finding>, DecompileError> {
        let files = load_model_files(source, mdl).map_err(DecompileError::Store)?;
        let checksums = self
            .checksums
            .checksums(&files)
            .map_err(DecompileError::Decode)?;

        let expected = checksums
            .iter()
            .find(|(companion, _)| *companion == Companion::Mdl)
            .map(|(_, value)| *value);

        let mut findings = Vec::new();
        if let Some(expected) = expected {
            for (companion, actual) in &checksums {
                if *companion != Companion::Mdl && *actual != expected {
                    findings.push(Finding::ChecksumMismatch(*companion));
                }
            }
        }

        self.check_materials(&files, &mut findings)?;

        Ok(findings)
    }

    fn check_materials(
        &self,
        files: &ModelFiles,
        findings: &mut Vec<Finding>,
    ) -> Result<(), DecompileError> {
        let (Some(materials), Some(vmt), Some(game)) = (self.materials, self.vmt, self.game) else {
            return Ok(());
        };

        let refs = materials
            .materials(&files.mdl)
            .map_err(DecompileError::Decode)?;
        if refs.materials.is_empty() {
            return Ok(());
        }

        for material in &refs.materials {
            let candidates = material_candidates(material, &refs.dirs);
            let found = first_existing(game, &candidates)?;

            let Some((vmt_rel, location)) = found else {
                let name = candidates
                    .first()
                    .cloned()
                    .unwrap_or_else(|| material.clone());
                findings.push(Finding::MissingMaterial(name));
                continue;
            };

            let mut visited = HashSet::new();
            self.collect_textures(game, vmt, &vmt_rel, &location, &mut visited, findings)?;
        }

        Ok(())
    }

    fn collect_textures(
        &self,
        game: &dyn GameFiles,
        vmt: &dyn VmtParser,
        vmt_rel: &RelPath,
        location: &crate::game_files::FileLocation,
        visited: &mut HashSet<String>,
        findings: &mut Vec<Finding>,
    ) -> Result<(), DecompileError> {
        // Corte de ciclos de `include`: cada VMT se procesa una sola vez.
        if !visited.insert(vmt_rel.as_str().to_string()) {
            return Ok(());
        }

        let bytes = game
            .read(location, vmt_rel)
            .map_err(DecompileError::Store)?;
        let info = vmt.parse(&String::from_utf8_lossy(&bytes));
        let material_name = vmt_rel.as_str().to_string();

        for texture in [info.basetexture, info.bumpmap].into_iter().flatten() {
            let texture_path = texture_path(&texture);
            let Ok(rel) = RelPath::new(&texture_path) else {
                continue;
            };
            let locations = game.find_all(&rel).map_err(DecompileError::Store)?;
            if locations.is_empty() {
                findings.push(Finding::MissingTexture {
                    material: material_name.clone(),
                    texture: texture_path,
                });
            }
        }

        if let Some(include) = info.include {
            let include_path = include_path(&include);
            if let Ok(rel) = RelPath::new(&include_path)
                && let Ok(locations) = game.find_all(&rel)
                && let Some(next) = locations.into_iter().next()
            {
                self.collect_textures(game, vmt, &rel, &next, visited, findings)?;
            }
        }

        Ok(())
    }
}

fn first_existing(
    game: &dyn GameFiles,
    candidates: &[String],
) -> Result<Option<(RelPath, crate::game_files::FileLocation)>, DecompileError> {
    for candidate in candidates {
        let Ok(rel) = RelPath::new(candidate) else {
            continue;
        };
        let locations = game.find_all(&rel).map_err(DecompileError::Store)?;
        if let Some(location) = locations.into_iter().next() {
            return Ok(Some((rel, location)));
        }
    }
    Ok(None)
}

/// Construye las rutas candidatas de un VMT bajo `materials/`.
fn material_candidates(material: &str, dirs: &[String]) -> Vec<String> {
    let normalized = material.replace('\\', "/");
    let file = if normalized.to_ascii_lowercase().ends_with(".vmt") {
        normalized
    } else {
        format!("{normalized}.vmt")
    };

    if file.contains('/') {
        return vec![with_materials_prefix(&file)];
    }

    if dirs.is_empty() {
        return vec![with_materials_prefix(&file)];
    }

    dirs.iter()
        .map(|dir| with_materials_prefix(&format!("{}{}", normalize_dir(dir), file)))
        .collect()
}

/// Normaliza una carpeta `$cdmaterials` y garantiza `/` final.
fn normalize_dir(dir: &str) -> String {
    let mut normalized = dir.replace('\\', "/");
    while normalized.ends_with('/') {
        normalized.pop();
    }
    if normalized.is_empty() {
        String::new()
    } else {
        normalized.push('/');
        normalized
    }
}

/// Antepone `materials/` si la ruta no lo tiene ya.
fn with_materials_prefix(path: &str) -> String {
    let trimmed = path.trim_start_matches('/');
    if trimmed.to_ascii_lowercase().starts_with("materials/") {
        trimmed.to_string()
    } else {
        format!("materials/{trimmed}")
    }
}

/// Ruta de un VTF a partir de `$basetexture`/`$bumpmap`.
fn texture_path(texture: &str) -> String {
    let normalized = texture.replace('\\', "/");
    let file = if normalized.to_ascii_lowercase().ends_with(".vtf") {
        normalized
    } else {
        format!("{normalized}.vtf")
    };
    with_materials_prefix(&file)
}

/// Ruta de un `include` (relativa a `materials/`).
fn include_path(include: &str) -> String {
    with_materials_prefix(&include.replace('\\', "/"))
}
