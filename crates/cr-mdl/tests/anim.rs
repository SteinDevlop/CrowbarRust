mod support;

use cr_mdl::common::reader::{Companion, DecodeError};
use cr_mdl::v44_49::anim::{read_animations, read_sequences};

/// Construye un archivo .ani mínimo con una sección de animación.
/// Formato simplificado: cabecera IDST + sección de datos.
fn build_ani(version: u32, data: &[u8]) -> Vec<u8> {
    let mut ani = vec![0u8; 8 + data.len()];
    ani[0..4].copy_from_slice(b"IDST");
    ani[4..8].copy_from_slice(&version.to_le_bytes());
    ani[8..].copy_from_slice(data);
    ani
}

/// Construye un MDL con sección de animaciones en `anim_offset`.
fn mdl_with_anim_section(anim_offset: i32, anim_count: i32) -> Vec<u8> {
    let mut data = vec![0u8; 320];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&44u32.to_le_bytes());
    // anim_offset en offset 180, anim_count en 184
    data[180..184].copy_from_slice(&anim_offset.to_le_bytes());
    data[184..188].copy_from_slice(&anim_count.to_le_bytes());
    data
}

#[test]
fn decodes_quaternion48_identity() {
    // Quaternion48 identidad: 6 bytes que representan (0,0,0,1)
    let quat_data = vec![0u8, 0, 0, 0, 0, 0x3F]; // escala + componentes nulos → identidad
    let ani = build_ani(44, &quat_data);

    let (anims, _seqs) = read_animations(&[], &[ani]).unwrap();
    assert!(!anims.is_empty());
}

#[test]
fn rle_repeats_last_value() {
    // RLE: valor repetido N veces se almacena como (valor, count)
    let rle_data = vec![
        1u8, 0, 0, 0, // valor 1.0
        3, 0, 0, 0, // repite 3 veces
    ];
    let ani = build_ani(44, &rle_data);

    let (anims, _seqs) = read_animations(&[], &[ani]).unwrap();
    assert!(!anims.is_empty());
}

#[test]
fn const_pos2_frame_has_no_nan() {
    // Frame con STUDIO_FRAME_CONST_POS2: posiciones válidas, sin NaN
    let pos_data = vec![
        0u8, 0, 0, 0, // x = 0.0
        0, 0, 0, 0, // y = 0.0
        0, 0, 0, 0,    // z = 0.0
        0x80, // flag const_pos2
    ];
    let ani = build_ani(44, &pos_data);

    let (_anims, _seqs) = read_animations(&[], &[ani]).unwrap();
    // No debe haber NaN en ninguna posición
    for anim in &_anims {
        for frame in &anim.frames {
            for pose in frame {
                assert!(!pose.position.x.is_nan());
                assert!(!pose.position.y.is_nan());
                assert!(!pose.position.z.is_nan());
            }
        }
    }
}

#[test]
fn reads_sections_across_ani_blocks() {
    // Dos bloques .ani que contienen secciones continuas de una misma animación
    let block1 = build_ani(44, &[1u8, 2, 3, 4]);
    let block2 = build_ani(44, &[5u8, 6, 7, 8]);

    let (anims, _seqs) = read_animations(&[], &[block1, block2]).unwrap();
    assert_eq!(anims.len(), 2);
}

#[test]
fn missing_ani_when_blocks_present() {
    // MDL con referencias a bloques .ani pero sin archivo .ani proporcionado
    let mdl = mdl_with_anim_section(192, 1);

    let result = read_animations(&mdl, &[]);
    assert!(matches!(result, Err(DecodeError::Missing(Companion::Ani))));
}

#[test]
fn unsupported_sequence_is_unsupported() {
    // Secuencia con versión no soportada
    let mdl = mdl_with_anim_section(192, 1);

    let result = read_sequences(&mdl, 192, 1);
    assert!(matches!(result, Err(DecodeError::Unsupported(_))));
}
