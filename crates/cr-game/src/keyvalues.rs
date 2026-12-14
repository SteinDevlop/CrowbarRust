//! cr-game::keyvalues — parser de archivos KeyValues de Valve.

use std::fmt;

/// Nodo del árbol KeyValues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// Valor simple (string).
    Value(String),
    /// Tabla con pares clave-valor y sub-tablas.
    Table(Vec<(String, Node)>),
}

/// Error de parseo de KeyValues.
#[derive(Debug)]
pub enum KvError {
    ParseError(String),
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::ParseError(s) => write!(f, "ParseError: {}", s),
        }
    }
}

impl std::error::Error for KvError {}

/// Parsea un archivo KeyValues.
pub fn parse(input: &str) -> Result<Node, KvError> {
    let tokens = tokenize(input)?;
    let mut pos: usize = 0;
    let node = parse_value_tokens(&tokens, &mut pos)?;
    skip_ws_tokens(&tokens, &mut pos);
    if pos < tokens.len() {
        return Err(KvError::ParseError(
            "unexpected trailing content".to_string(),
        ));
    }
    Ok(node)
}

/// Token types.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    String(String),
    OpenBrace,
    CloseBrace,
}

/// Tokenize input into a list of tokens.
fn tokenize(input: &str) -> Result<Vec<Token>, KvError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;

    while pos < chars.len() {
        let c = chars[pos];

        // Skip whitespace
        if c.is_whitespace() {
            pos += 1;
            continue;
        }

        // Skip line comments
        if c == '/' && pos + 1 < chars.len() && chars[pos + 1] == '/' {
            pos += 2;
            while pos < chars.len() && chars[pos] != '\n' && chars[pos] != '\r' {
                pos += 1;
            }
            continue;
        }

        // Skip block comments
        if c == '/' && pos + 1 < chars.len() && chars[pos + 1] == '*' {
            pos += 2;
            let mut closed = false;
            while pos + 1 < chars.len() {
                if chars[pos] == '*' && chars[pos + 1] == '/' {
                    pos += 2;
                    closed = true;
                    break;
                }
                pos += 1;
            }
            if !closed {
                return Err(KvError::ParseError(
                    "unterminated block comment".to_string(),
                ));
            }
            continue;
        }

        // String literal
        if c == '"' {
            pos += 1;
            let mut s = String::new();
            while pos < chars.len() {
                let c = chars[pos];
                if c == '\\' && pos + 1 < chars.len() {
                    pos += 1;
                    match chars[pos] {
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        '/' => s.push('/'),
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        c => s.push(c),
                    }
                    pos += 1;
                } else if c == '"' {
                    pos += 1;
                    tokens.push(Token::String(s));
                    break;
                } else {
                    s.push(c);
                    pos += 1;
                }
            }
            if pos >= chars.len() {
                return Err(KvError::ParseError("unterminated string".to_string()));
            }
            continue;
        }

        // Braces
        if c == '{' {
            tokens.push(Token::OpenBrace);
            pos += 1;
            continue;
        }
        if c == '}' {
            tokens.push(Token::CloseBrace);
            pos += 1;
            continue;
        }

        // Unexpected character
        return Err(KvError::ParseError(format!(
            "unexpected character: {:?}",
            c
        )));
    }

    Ok(tokens)
}

/// Parse tokens into a Node (reads multiple key-value pairs at top level).
/// Stops (without consuming) at `CloseBrace` so recursive sub-block calls can
/// handle the closing brace themselves.
fn parse_value_tokens(tokens: &[Token], pos: &mut usize) -> Result<Node, KvError> {
    let mut entries = Vec::new();

    loop {
        skip_ws_tokens(tokens, pos);

        match tokens.get(*pos) {
            None => break,
            Some(Token::CloseBrace) => break,
            Some(Token::String(key)) => {
                let key = key.clone();
                *pos += 1;
                skip_ws_tokens(tokens, pos);

                match tokens.get(*pos) {
                    Some(Token::String(value)) => {
                        let value_str = value.clone();
                        *pos += 1;
                        entries.push((key, Node::Value(value_str)));
                    }
                    Some(Token::OpenBrace) => {
                        *pos += 1; // consume {
                        let sub_node = parse_value_tokens(tokens, pos)?;
                        skip_ws_tokens(tokens, pos);
                        match tokens.get(*pos) {
                            Some(Token::CloseBrace) => {
                                *pos += 1; // consume }
                            }
                            _ => {
                                return Err(KvError::ParseError("expected }".to_string()));
                            }
                        }
                        entries.push((key, sub_node));
                    }
                    _ => {
                        return Err(KvError::ParseError(
                            "expected string or { after key".to_string(),
                        ));
                    }
                }
            }
            _ => return Err(KvError::ParseError("expected quoted string".to_string())),
        }
    }

    Ok(Node::Table(entries))
}

fn skip_ws_tokens(_tokens: &[Token], _pos: &mut usize) {
    // Tokenizer already removes whitespace, so this is a no-op.
}
