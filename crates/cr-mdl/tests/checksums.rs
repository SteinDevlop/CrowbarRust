use cr_app::check::ModelChecksums;
use cr_app::ports::{Companion, ModelFiles};
use cr_mdl::checksums::MdlChecksums;

fn mdl_bytes(checksum: i32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(b"IDST");
    data.extend_from_slice(&44i32.to_le_bytes());
    data.extend_from_slice(&checksum.to_le_bytes());
    data
}

fn vvd_bytes(checksum: i32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(b"IDSV");
    data.extend_from_slice(&1i32.to_le_bytes());
    data.extend_from_slice(&checksum.to_le_bytes());
    data.resize(64, 0);
    data
}

fn vtx_bytes(checksum: i32) -> Vec<u8> {
    let mut data = vec![0u8; 36];
    data[0..4].copy_from_slice(&7i32.to_le_bytes());
    data[16..20].copy_from_slice(&checksum.to_le_bytes());
    data
}

fn phy_bytes(checksum: i32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(b"VPHY");
    data.extend_from_slice(&1i32.to_le_bytes());
    data.extend_from_slice(&checksum.to_le_bytes());
    data
}

#[test]
fn extracts_checksums_from_all_present_companions() {
    let files = ModelFiles {
        mdl: mdl_bytes(111),
        vvd: Some(vvd_bytes(111)),
        vtx: Some(vtx_bytes(111)),
        phy: Some(phy_bytes(111)),
        ani: None,
    };

    let checksums = MdlChecksums.checksums(&files).unwrap();
    assert!(checksums.contains(&(Companion::Mdl, 111)));
    assert!(checksums.contains(&(Companion::Vvd, 111)));
    assert!(checksums.contains(&(Companion::Vtx, 111)));
    assert!(checksums.contains(&(Companion::Phy, 111)));
}

#[test]
fn skips_absent_companions() {
    let files = ModelFiles {
        mdl: mdl_bytes(42),
        vvd: None,
        vtx: None,
        phy: None,
        ani: None,
    };

    let checksums = MdlChecksums.checksums(&files).unwrap();
    assert_eq!(checksums, vec![(Companion::Mdl, 42)]);
}

#[test]
fn truncated_mdl_is_corrupt() {
    let files = ModelFiles {
        mdl: b"IDST".to_vec(),
        vvd: None,
        vtx: None,
        phy: None,
        ani: None,
    };

    assert!(MdlChecksums.checksums(&files).is_err());
}
