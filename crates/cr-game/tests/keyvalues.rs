use cr_game::keyvalues::{KvError, Node, parse};

#[test]
fn parses_nested_blocks_comments_and_quotes() {
    let input = r#"
        "key1" "value1"
        "key2" "value with spaces"
        "block1"
        {
            "subkey1" "subvalue1"
            "subkey2" "subvalue with \"quotes\""
        }
        // este es un comentario
        /* este es un comentario de bloque */
        "key3" "value3"
    "#;

    let node = parse(input).expect("debe parsear correctamente");

    match node {
        Node::Table(entries) => {
            assert!(
                entries
                    .iter()
                    .any(|(k, v)| k == "key1" && matches!(v, Node::Value(v) if v == "value1"))
            );
            assert!(entries.iter().any(
                |(k, v)| k == "key2" && matches!(v, Node::Value(v) if v == "value with spaces")
            ));
            assert!(
                entries
                    .iter()
                    .any(|(k, v)| k == "key3" && matches!(v, Node::Value(v) if v == "value3"))
            );

            // Verificar bloque anidado
            let block1 = entries.iter().find(|(k, _)| k == "block1");
            assert!(block1.is_some());
            if let Some((_, Node::Table(subentries))) = block1 {
                assert!(subentries.iter().any(
                    |(k, v)| k == "subkey1" && matches!(v, Node::Value(v) if v == "subvalue1")
                ));
                assert!(
                    subentries.iter().any(|(k, v)| k == "subkey2"
                        && matches!(v, Node::Value(v) if v.contains("quotes")))
                );
            } else {
                panic!("block1 debe ser una tabla");
            }
        }
        _ => panic!("debe ser una tabla"),
    }
}

#[test]
fn unterminated_block_is_error() {
    let input = r#"
        "key1" "value1"
        "block1"
        {
            "subkey1" "subvalue1"
    "#;

    let result = parse(input);
    assert!(matches!(result, Err(KvError::ParseError(_))));
}
