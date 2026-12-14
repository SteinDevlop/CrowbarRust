use cr_texture::vmt;

#[test]
fn reads_basetexture_and_include() {
    let source = r#"
    "VertexLitGeneric"
    {
        // material properties
        "$basetexture" "models/props/crate"
        "$bumpmap" "models/props/crate_normal"
        include "models/props/base.vmt"
    }
    "#;

    let parsed = vmt::parse(source);
    assert_eq!(parsed.shader, "VertexLitGeneric");
    assert_eq!(parsed.basetexture.as_deref(), Some("models/props/crate"));
    assert_eq!(parsed.bumpmap.as_deref(), Some("models/props/crate_normal"));
    assert_eq!(parsed.include.as_deref(), Some("models/props/base.vmt"));
}

#[test]
fn missing_keys_are_none() {
    let source = r#""UnlitGeneric" { "$basetexture" "x" }"#;
    let parsed = vmt::parse(source);
    assert_eq!(parsed.basetexture.as_deref(), Some("x"));
    assert_eq!(parsed.bumpmap, None);
    assert_eq!(parsed.include, None);
}
