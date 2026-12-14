use cr_domain::ids::BoneIndex;
use cr_domain::math::Vec3;
use cr_mdl::common::reader::DecodeError;
use cr_mdl::v44_49::bones::{
    read_attachments, read_bones, read_hitbox_sets, read_materials, read_skin_families,
};

/// Construye un MDL mínimo con cabecera y un bloque de huesos en `bone_offset`.
/// Cada hueso ocupa 216 bytes: nombre(0, null-term), parent(32), posición(36).
fn mdl_with_bones(version: u32, bone_offset: u32, bones: &[(&str, i32, Vec3)]) -> Vec<u8> {
    let mut data = vec![0u8; (bone_offset as usize) + (bones.len() * 216)];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    let name = b"test_model";
    data[12..12 + name.len()].copy_from_slice(name);
    data[156..160].copy_from_slice(&(bones.len() as i32).to_le_bytes());
    data[160..164].copy_from_slice(&(bone_offset as i32).to_le_bytes());

    for (i, (bone_name, parent, position)) in bones.iter().enumerate() {
        let base = bone_offset as usize + i * 216;
        let nb = bone_name.as_bytes();
        let copy = nb.len().min(31);
        data[base..base + copy].copy_from_slice(&nb[..copy]);
        data[base + 32..base + 36].copy_from_slice(&parent.to_le_bytes());
        data[base + 36..base + 40].copy_from_slice(&position.x.to_le_bytes());
        data[base + 40..base + 44].copy_from_slice(&position.y.to_le_bytes());
        data[base + 44..base + 48].copy_from_slice(&position.z.to_le_bytes());
    }

    data
}

/// Construye un MDL mínimo con cabecera y un bloque de attachments en `offset`.
fn mdl_with_attachments(
    version: u32,
    offset: u32,
    attachments: &[(&str, BoneIndex, Vec3)],
) -> Vec<u8> {
    let mut data = vec![0u8; (offset as usize) + (attachments.len() * 216)];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&0i32.to_le_bytes());
    let name = b"test_model";
    data[12..12 + name.len()].copy_from_slice(name);
    data[240..244].copy_from_slice(&(attachments.len() as i32).to_le_bytes());
    data[244..248].copy_from_slice(&(offset as i32).to_le_bytes());

    for (i, (att_name, bone, position)) in attachments.iter().enumerate() {
        let base = offset as usize + i * 216;
        let nb = att_name.as_bytes();
        let copy = nb.len().min(31);
        data[base..base + copy].copy_from_slice(&nb[..copy]);
        data[base + 32..base + 36].copy_from_slice(&(bone.0 as i32).to_le_bytes());
        data[base + 36..base + 40].copy_from_slice(&position.x.to_le_bytes());
        data[base + 40..base + 44].copy_from_slice(&position.y.to_le_bytes());
        data[base + 44..base + 48].copy_from_slice(&position.z.to_le_bytes());
    }

    data
}

#[test]
fn parent_minus_one_is_none() {
    let mdl = mdl_with_bones(44, 128, &[("bone0", -1, Vec3::new(0.0, 0.0, 0.0))]);
    let bones = read_bones(&mdl, 128, 1).unwrap();
    assert_eq!(bones[0].parent, None);
}

#[test]
fn reads_bone_names_and_pose() {
    let mdl = mdl_with_bones(44, 128, &[("spine", -1, Vec3::new(1.0, 2.0, 3.0))]);
    let bones = read_bones(&mdl, 128, 1).unwrap();
    assert_eq!(bones[0].name, "spine");
    assert_eq!(bones[0].position, Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn parent_out_of_range_is_corrupt() {
    let mdl = mdl_with_bones(44, 128, &[("bone0", 5, Vec3::new(0.0, 0.0, 0.0))]);
    let result = read_bones(&mdl, 128, 1);
    assert!(matches!(result, Err(DecodeError::Corrupt { .. })));
}

#[test]
fn reads_skin_families() {
    let mut data = mdl_with_bones(44, 128, &[("bone0", -1, Vec3::new(0.0, 0.0, 0.0))]);
    let skin_offset = 512u32;
    data.resize((skin_offset as usize) + 24, 0);
    data[512..516].copy_from_slice(&2i32.to_le_bytes());
    data[516..520].copy_from_slice(&1i32.to_le_bytes());
    data[520..524].copy_from_slice(&0i32.to_le_bytes());
    data[524..528].copy_from_slice(&2i32.to_le_bytes());
    data[528..532].copy_from_slice(&0i32.to_le_bytes());
    data[532..536].copy_from_slice(&1i32.to_le_bytes());

    let families = read_skin_families(&data, 516, 2).unwrap();
    assert_eq!(families, vec![vec![0usize], vec![0usize, 1usize]]);
}

#[test]
fn reads_attachment_and_hitbox_set() {
    let mdl = mdl_with_attachments(
        44,
        512,
        &[("mouth", BoneIndex(0), Vec3::new(0.0, 0.0, 5.0))],
    );
    let attachments = read_attachments(&mdl, 512, 1).unwrap();
    assert_eq!(attachments[0].name, "mouth");
    assert_eq!(attachments[0].bone, BoneIndex(0));
    assert_eq!(attachments[0].position, Vec3::new(0.0, 0.0, 5.0));

    let mut data = mdl;
    let hb_offset = 1028u32;
    data.resize((hb_offset as usize) + 128, 0);
    data[1028..1032].copy_from_slice(&1i32.to_le_bytes()); // num_boxes in set 0
    data[1032..1036].copy_from_slice(&0i32.to_le_bytes()); // bone index
    data[1036..1040].copy_from_slice(&0i32.to_le_bytes()); // group
    data[1040..1044].copy_from_slice(&(-1.0f32).to_le_bytes());
    data[1044..1048].copy_from_slice(&(-1.0f32).to_le_bytes());
    data[1048..1052].copy_from_slice(&(-1.0f32).to_le_bytes());
    data[1052..1056].copy_from_slice(&(1.0f32).to_le_bytes());
    data[1056..1060].copy_from_slice(&(1.0f32).to_le_bytes());
    data[1060..1064].copy_from_slice(&(1.0f32).to_le_bytes());

    let sets = read_hitbox_sets(&data, 1028, 1).unwrap();
    assert_eq!(sets[0].name, "");
    assert_eq!(sets[0].boxes.len(), 1);
    assert_eq!(sets[0].boxes[0].bone, BoneIndex(0));
    assert_eq!(sets[0].boxes[0].min, Vec3::new(-1.0, -1.0, -1.0));
    assert_eq!(sets[0].boxes[0].max, Vec3::new(1.0, 1.0, 1.0));
}

#[test]
fn reads_materials() {
    let mut data = mdl_with_bones(44, 128, &[("bone0", -1, Vec3::new(0.0, 0.0, 0.0))]);
    let mat_offset = 772u32;
    data.resize((mat_offset as usize) + 200, 0);
    data[772..776].copy_from_slice(&2i32.to_le_bytes());
    let m0 = b"material0";
    data[776..776 + m0.len()].copy_from_slice(m0);
    let m1 = b"material1";
    data[840..840 + m1.len()].copy_from_slice(m1);

    let materials = read_materials(&data, 776, 2).unwrap();
    assert_eq!(
        materials,
        vec!["material0".to_string(), "material1".to_string()]
    );
}
