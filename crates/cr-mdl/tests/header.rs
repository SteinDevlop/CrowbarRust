use cr_domain::ids::MdlVersion;
use cr_mdl::common::header::Header;
use cr_mdl::common::reader::Companion;
use proptest::prelude::*;

#[test]
fn reads_name_version_checksum() {
    let data = mdl_bytes(44, 0x12345678, "test_model");
    let header = Header::read(&data).unwrap();
    assert_eq!(header.version, MdlVersion(44));
    assert_eq!(header.checksum, 0x12345678);
    assert_eq!(header.name.as_str(), "test_model");
}

#[test]
fn reads_static_prop_flag() {
    let mut data = mdl_bytes(49, 0, "static_prop_model");
    // bandera static_prop en el offset 152 (byte 152 = bit 0)
    data[152] = 1;
    let header = Header::read(&data).unwrap();
    assert!(header.static_prop);
}

#[test]
fn huge_bone_count_is_corrupt() {
    let mut data = mdl_bytes(44, 0, "huge_bones");
    // boneCount en el offset 156 (i32::MAX)
    data[156..160].copy_from_slice(&i32::MAX.to_le_bytes());
    let result = Header::read(&data);
    assert!(matches!(
        result,
        Err(cr_mdl::common::reader::DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: 156,
            ..
        })
    ));
}

#[test]
fn negative_offset_is_corrupt() {
    let mut data = mdl_bytes(44, 0, "negative_offset");
    // bones offset en el offset 160 (i32::MIN → negativo)
    data[160..164].copy_from_slice(&(-1i32).to_le_bytes());
    let result = Header::read(&data);
    assert!(matches!(
        result,
        Err(cr_mdl::common::reader::DecodeError::Corrupt {
            file: Companion::Mdl,
            offset: 160,
            ..
        })
    ));
}

#[test]
fn non_utf8_name_is_replaced() {
    // nombre con bytes no UTF-8 (0xFF 0xFF) en las posiciones 1 y 2
    let mut data = mdl_bytes(44, 0, "name");
    data[13] = 0xFF;
    data[14] = 0xFF;
    let header = Header::read(&data).unwrap();
    // los bytes no UTF-8 se reemplazan con U+FFFD
    assert!(header.name.as_str().contains('\u{FFFD}'));
}

proptest::proptest! {
    #[test]
    fn header_read_never_panics_on_arbitrary_bytes(data in any::<Vec<u8>>()) {
        let _ = Header::read(&data);
    }
}

fn mdl_bytes(version: u32, checksum: i32, name: &str) -> Vec<u8> {
    let mut data = vec![0u8; 320];
    data[0..4].copy_from_slice(b"IDST");
    data[4..8].copy_from_slice(&version.to_le_bytes());
    data[8..12].copy_from_slice(&checksum.to_le_bytes());
    let name_bytes = name.as_bytes();
    let copy_len = name_bytes.len().min(64);
    data[12..12 + copy_len].copy_from_slice(&name_bytes[..copy_len]);
    data
}
