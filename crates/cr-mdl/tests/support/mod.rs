//! cr-mdl::tests::support — constructores de MDL/VVD/VTX sintéticos para tests.

use cr_domain::ids::BoneIndex;
use cr_domain::math::Vec3;

/// Crea un buffer de MDL válido con cabecera mínima y un bloque de huesos en `bone_offset`.
/// Cada hueso ocupa 216 bytes según el plan de fase 1.
pub fn mdl_with_bones(
    version: u32,
    bone_offset: u32,
    bones: &[BoneData],
) -> Vec<u8> {
    let mut data = vec![0u8; (bone_offset as usize) + (bones.len() * 216)];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes()); // checksum
    // nombre en offset 12, 64 bytes
    let name = b"test_model";
    data[12..12 + name.len()].copy_from_slice(name);
    // bone_count en offset 156, bone_offset en 160
    data[156..160].copy_from_slice(&(bones.len() as i32).to_le_bytes());
    data[160..164].copy_from_slice(&(bone_offset as i32).to_le_bytes());

    for (i, bone) in bones.iter().enumerate() {
        let base = bone_offset as usize + i * 216;
        // name en el hueso: string null-terminated en offset 0 del hueso
        let name_bytes = bone.name.as_bytes();
        let copy = name_bytes.len().min(31);
        data[base..base + copy].copy_from_slice(&name_bytes[..copy]);
        // byte 31 queda como null terminator (buffer inicializado en ceros)
        // parent en offset 32 del hueso (i32)
        data[base + 32..base + 36].copy_from_slice(&bone.parent.to_le_bytes());
        // pos en offset 32 del hueso (3 f32)
        data[base + 32..base + 36].copy_from_slice(&bone.position.x.to_le_bytes());
        data[base + 36..base + 40].copy_from_slice(&bone.position.y.to_le_bytes());
        data[base + 40..base + 44].copy_from_slice(&bone.position.z.to_le_bytes());
    }

    data
}

/// Datos de un hueso sintético.
pub struct BoneData {
    pub name: String,
    pub parent: i32,
    pub position: Vec3,
}

impl BoneData {
    pub fn root(name: &str) -> Self {
        Self {
            name: name.to_string(),
            parent: -1,
            position: Vec3::new(0.0, 0.0, 0.0),
        }
    }
}

/// Crea un MDL con attachment en el offset dado.
pub fn mdl_with_attachments(
    version: u32,
    attachment_offset: u32,
    attachments: &[AttachmentData],
) -> Vec<u8> {
    let mut data = vec![
        0u8;
        (attachment_offset as usize) + (attachments.len() * 216)
    ];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    let name = b"test_model";
    data[12..12 + name.len()].copy_from_slice(name);
    // attachment_count en offset 240 (según plan: attachments en 240)
    data[240..244].copy_from_slice(&(attachments.len() as i32).to_le_bytes());
    data[244..248].copy_from_slice(&(attachment_offset as i32).to_le_bytes());

    for (i, att) in attachments.iter().enumerate() {
        let base = attachment_offset as usize + i * 216;
        let name_bytes = att.name.as_bytes();
        let copy = name_bytes.len().min(31);
        data[base..base + copy].copy_from_slice(&name_bytes[..copy]);
        // byte 31 queda como null terminator
        // bone en offset 32 del attachment (i32)
        data[base + 32..base + 36].copy_from_slice(&(att.bone.0 as i32).to_le_bytes());
        // posición en offset 36 (3 f32)
        data[base + 36..base + 40].copy_from_slice(&att.position.x.to_le_bytes());
        data[base + 40..base + 44].copy_from_slice(&att.position.y.to_le_bytes());
        data[base + 44..base + 48].copy_from_slice(&att.position.z.to_le_bytes());
    }

    data
}

/// Datos de un attachment sintético.
pub struct AttachmentData {
    pub name: String,
    pub bone: BoneIndex,
    pub position: Vec3,
}
