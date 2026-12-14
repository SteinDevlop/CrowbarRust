use cr_app::texture::{TextureDecoder, TextureError};
use cr_texture::vtf::VtfDecoder;

const FMT_RGBA8888: i32 = 0;
const FMT_RGB888: i32 = 2;
const FMT_BGR888: i32 = 3;
const FMT_BGRA8888: i32 = 12;
const FMT_DXT1: i32 = 13;
const FMT_DXT3: i32 = 14;
const FMT_DXT5: i32 = 15;

/// Construye un VTF v7.2 con un solo mip (4x4) y sin low-res image.
fn build_vtf(format: i32, width: u16, height: u16, mip0: &[u8]) -> Vec<u8> {
    let mut d = vec![0u8; 80];
    d[0..4].copy_from_slice(b"VTF\0");
    d[4..8].copy_from_slice(&7u32.to_le_bytes()); // major
    d[8..12].copy_from_slice(&2u32.to_le_bytes()); // minor
    d[12..16].copy_from_slice(&80u32.to_le_bytes()); // header size
    d[16..18].copy_from_slice(&width.to_le_bytes());
    d[18..20].copy_from_slice(&height.to_le_bytes());
    d[20..24].copy_from_slice(&0u32.to_le_bytes()); // flags
    d[24..26].copy_from_slice(&1u16.to_le_bytes()); // frames
    d[26..28].copy_from_slice(&0u16.to_le_bytes()); // first frame
    d[52..56].copy_from_slice(&format.to_le_bytes()); // high-res format
    d[56] = 1; // mipmap count
    d[57..61].copy_from_slice(&(-1i32).to_le_bytes()); // low-res format = none
    d[63..65].copy_from_slice(&1u16.to_le_bytes()); // depth
    d.extend_from_slice(mip0);
    d
}

fn expected_red_4x4() -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..16 {
        out.extend_from_slice(&[255, 0, 0, 255]);
    }
    out
}

#[test]
fn decodes_rgba8888() {
    let pixels: Vec<u8> = (0..16u8).flat_map(|i| [i, i, i, 255]).collect();
    let file = build_vtf(FMT_RGBA8888, 4, 4, &pixels);
    let image = VtfDecoder.decode(&file).unwrap();
    assert_eq!(image.width, 4);
    assert_eq!(image.height, 4);
    assert_eq!(image.pixels, pixels);
}

#[test]
fn decodes_bgra8888_swaps_red_and_blue() {
    // BGRA: [B,G,R,A] = [10,20,30,255] -> RGBA [30,20,10,255]
    let mut pixels = Vec::new();
    for _ in 0..16 {
        pixels.extend_from_slice(&[10, 20, 30, 255]);
    }
    let file = build_vtf(FMT_BGRA8888, 4, 4, &pixels);
    let image = VtfDecoder.decode(&file).unwrap();
    let expected: Vec<u8> = (0..16).flat_map(|_| [30u8, 20, 10, 255]).collect();
    assert_eq!(image.pixels, expected);
}

#[test]
fn decodes_rgb888_adds_opaque_alpha() {
    let mut pixels = Vec::new();
    for _ in 0..16 {
        pixels.extend_from_slice(&[10, 20, 30]);
    }
    let file = build_vtf(FMT_RGB888, 4, 4, &pixels);
    let image = VtfDecoder.decode(&file).unwrap();
    let expected: Vec<u8> = (0..16).flat_map(|_| [10u8, 20, 30, 255]).collect();
    assert_eq!(image.pixels, expected);
}

#[test]
fn decodes_bgr888_swaps_and_adds_alpha() {
    let mut pixels = Vec::new();
    for _ in 0..16 {
        pixels.extend_from_slice(&[10, 20, 30]); // B,G,R
    }
    let file = build_vtf(FMT_BGR888, 4, 4, &pixels);
    let image = VtfDecoder.decode(&file).unwrap();
    let expected: Vec<u8> = (0..16).flat_map(|_| [30u8, 20, 10, 255]).collect();
    assert_eq!(image.pixels, expected);
}

#[test]
fn decodes_dxt1_solid_red_block() {
    // color0 = red (0xF800), color1 = blue (0x001F); indices = 0 -> all red.
    let block = [0x00u8, 0xF8, 0x1F, 0x00, 0, 0, 0, 0];
    let file = build_vtf(FMT_DXT1, 4, 4, &block);
    let image = VtfDecoder.decode(&file).unwrap();
    assert_eq!(image.pixels, expected_red_4x4());
}

#[test]
fn decodes_dxt3_solid_red_opaque() {
    // 8 bytes of 0x0F nibbles = fully opaque alpha; red color block.
    let mut block = vec![0xFFu8; 8];
    block.extend_from_slice(&[0x00, 0xF8, 0x1F, 0x00, 0, 0, 0, 0]);
    let file = build_vtf(FMT_DXT3, 4, 4, &block);
    let image = VtfDecoder.decode(&file).unwrap();
    assert_eq!(image.pixels, expected_red_4x4());
}

#[test]
fn decodes_dxt5_solid_red_opaque() {
    // alpha endpoints a0=a1=255, indices=0 -> alpha 255; red color block.
    let mut block = vec![255u8, 255, 0, 0, 0, 0, 0, 0];
    block.extend_from_slice(&[0x00, 0xF8, 0x1F, 0x00, 0, 0, 0, 0]);
    let file = build_vtf(FMT_DXT5, 4, 4, &block);
    let image = VtfDecoder.decode(&file).unwrap();
    assert_eq!(image.pixels, expected_red_4x4());
}

#[test]
fn not_vtf_is_rejected() {
    let err = VtfDecoder.decode(b"not a vtf file").unwrap_err();
    assert_eq!(err, TextureError::NotVtf);
}

#[test]
fn unsupported_format_is_rejected() {
    let file = build_vtf(99, 4, 4, &[0u8; 64]);
    let err = VtfDecoder.decode(&file).unwrap_err();
    assert_eq!(err, TextureError::Unsupported(99));
}

#[test]
fn truncated_is_error() {
    let mut file = build_vtf(FMT_RGBA8888, 4, 4, &[]);
    file.truncate(60);
    let err = VtfDecoder.decode(&file).unwrap_err();
    assert_eq!(err, TextureError::Truncated);
}

#[test]
fn oversized_dimensions_are_error() {
    let file = build_vtf(FMT_RGBA8888, 65535, 65535, &[]);
    let err = VtfDecoder.decode(&file).unwrap_err();
    assert_eq!(err, TextureError::Truncated);
}
