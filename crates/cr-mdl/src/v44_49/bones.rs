//! cr-mdl::v44_49::bones — lectura de huesos, materiales, attachments y hitboxes (v44–49).

use crate::common::reader::{Companion, Cursor, DecodeError};
use cr_domain::ids::BoneIndex;
use cr_domain::math::Vec3;
use cr_domain::model::{Attachment, Bone, Hitbox, HitboxSet};

const BONE_SIZE: usize = 216;

pub fn read_bones(
    data: &[u8],
    bone_offset: i32,
    bone_count: i32,
) -> Result<Vec<Bone>, DecodeError> {
    if bone_offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: bone_offset as u64,
            reason: "bone offset negativo",
        });
    }
    let start = bone_offset as usize;
    if start + bone_count as usize * BONE_SIZE > data.len() {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: start as u64,
            reason: "bones exceden los datos",
        });
    }

    let mut bones = Vec::with_capacity(bone_count as usize);
    for i in 0..bone_count as usize {
        let base = start + i * BONE_SIZE;
        let mut cursor = Cursor::new(&data[base..], Companion::Mdl);
        cursor.at(0)?;
        let name = cursor.c_str()?;
        cursor.at(32)?;
        let parent = cursor.i32()?;
        let parent_index = if parent == -1 {
            None
        } else if parent < -1 || parent >= bone_count {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: (base + 32) as u64,
                reason: "bone parent fuera de rango",
            });
        } else {
            Some(BoneIndex(parent as usize))
        };
        cursor.at(36)?;
        let position = Vec3 {
            x: cursor.f32()?,
            y: cursor.f32()?,
            z: cursor.f32()?,
        };

        bones.push(Bone {
            name,
            parent: parent_index,
            position,
            rotation: Vec3::default(),
            surface_prop: String::new(),
            procedural: None,
        });
    }

    Ok(bones)
}

pub fn read_skin_families(
    data: &[u8],
    offset: i32,
    count: i32,
) -> Result<Vec<Vec<usize>>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "skin family offset negativo",
        });
    }
    let mut cursor = Cursor::new(data, Companion::Mdl);
    cursor.at(offset as u64)?;

    let mut families = Vec::with_capacity(count as usize);
    for _ in 0..count as usize {
        let num_skins = cursor.i32()?;
        let num_skins = cursor.count(num_skins, 4)?;
        let mut family = Vec::with_capacity(num_skins);
        for _ in 0..num_skins {
            let skin = cursor.i32()? as usize;
            family.push(skin);
        }
        families.push(family);
    }

    Ok(families)
}

pub fn read_attachments(
    data: &[u8],
    offset: i32,
    count: i32,
) -> Result<Vec<Attachment>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "attachment offset negativo",
        });
    }
    let mut attachments = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let base = offset as usize + i * BONE_SIZE;
        if base + 48 > data.len() {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: base as u64,
                reason: "attachment excede los datos",
            });
        }
        let mut cursor = Cursor::new(&data[base..], Companion::Mdl);
        cursor.at(0)?;
        let name = cursor.c_str()?;
        cursor.at(32)?;
        let bone = BoneIndex(cursor.i32()? as usize);
        cursor.at(36)?;
        let position = Vec3 {
            x: cursor.f32()?,
            y: cursor.f32()?,
            z: cursor.f32()?,
        };

        attachments.push(Attachment {
            name,
            bone,
            position,
            rotation: Vec3::default(),
        });
    }

    Ok(attachments)
}

pub fn read_hitbox_sets(
    data: &[u8],
    offset: i32,
    count: i32,
) -> Result<Vec<HitboxSet>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "hitbox set offset negativo",
        });
    }
    let mut cursor = Cursor::new(data, Companion::Mdl);
    cursor.at(offset as u64)?;

    let mut sets = Vec::with_capacity(count as usize);
    for _ in 0..count as usize {
        let num_boxes = cursor.i32()? as usize;
        let mut boxes = Vec::with_capacity(num_boxes);
        for _ in 0..num_boxes {
            let bone = BoneIndex(cursor.i32()? as usize);
            let group = cursor.i32()?;
            let min = Vec3 {
                x: cursor.f32()?,
                y: cursor.f32()?,
                z: cursor.f32()?,
            };
            let max = Vec3 {
                x: cursor.f32()?,
                y: cursor.f32()?,
                z: cursor.f32()?,
            };
            boxes.push(Hitbox {
                bone,
                group,
                min,
                max,
            });
        }
        sets.push(HitboxSet {
            name: String::new(),
            boxes,
        });
    }

    Ok(sets)
}

pub fn read_materials(data: &[u8], offset: i32, count: i32) -> Result<Vec<String>, DecodeError> {
    if offset < 0 {
        return Err(DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: offset as u64,
            reason: "material offset negativo",
        });
    }
    let mut materials = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let base = offset as usize + i * 64;
        if base + 64 > data.len() {
            return Err(DecodeError::Corrupt {
                file: Companion::Mdl,
                offset: base as u64,
                reason: "material excede los datos",
            });
        }
        let mut cursor = Cursor::new(&data[base..], Companion::Mdl);
        cursor.at(0)?;
        let name = cursor.fixed_str(64)?;
        materials.push(name);
    }

    Ok(materials)
}
