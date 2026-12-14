use cr_app::texture::RgbaImage;

#[test]
fn encodes_png_signature() {
    let image = RgbaImage {
        width: 2,
        height: 1,
        pixels: vec![255, 0, 0, 255, 0, 0, 255, 255],
    };
    let bytes = cr_texture::encode_png(&image).unwrap();
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
    assert!(bytes.len() > 8);
}
