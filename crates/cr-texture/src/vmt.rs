//! cr-texture::vmt — parser KeyValues mínimo para materiales VMT (F-17).
//!
//! Extrae `$basetexture`, `$bumpmap` e `include`. No depende de otros
//! adaptadores (R-02): el parser es propio y deliberadamente pequeño.

use cr_app::check::{VmtInfo, VmtParser};

/// Implementación de `VmtParser` (puerto de cr-app) sobre este parser.
#[derive(Debug, Default, Clone, Copy)]
pub struct StandardVmt;

impl VmtParser for StandardVmt {
    fn parse(&self, source: &str) -> VmtInfo {
        let vmt = parse(source);
        VmtInfo {
            basetexture: vmt.basetexture,
            bumpmap: vmt.bumpmap,
            include: vmt.include,
        }
    }
}

/// Material VMT reducido a lo que necesita la revisión de modelos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vmt {
    pub shader: String,
    pub basetexture: Option<String>,
    pub bumpmap: Option<String>,
    pub include: Option<String>,
}

enum Token {
    Str(String),
    Open,
    Close,
}

/// Parsea un material VMT y devuelve sus claves relevantes.
pub fn parse(source: &str) -> Vmt {
    let tokens = tokenize(source);

    let mut shader = String::new();
    let mut i = 0;
    while i < tokens.len() {
        if let Token::Str(s) = &tokens[i] {
            shader = s.clone();
            i += 1;
            break;
        }
        i += 1;
    }

    let mut basetexture = None;
    let mut bumpmap = None;
    let mut include = None;

    let mut depth = 0i32;
    while i < tokens.len() {
        match &tokens[i] {
            Token::Open => {
                depth += 1;
                i += 1;
            }
            Token::Close => {
                depth -= 1;
                i += 1;
            }
            Token::Str(key) => {
                if depth == 1
                    && let Some(Token::Str(value)) = tokens.get(i + 1)
                {
                    match key.to_ascii_lowercase().as_str() {
                        "$basetexture" => basetexture = Some(value.clone()),
                        "$bumpmap" => bumpmap = Some(value.clone()),
                        "include" => include = Some(value.clone()),
                        _ => {}
                    }
                    i += 2;
                    continue;
                }
                i += 1;
            }
        }
    }

    Vmt {
        shader,
        basetexture,
        bumpmap,
        include,
    }
}

fn tokenize(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != '"' {
                    s.push(chars[i]);
                    i += 1;
                }
                i += 1; // comilla de cierre
                tokens.push(Token::Str(s));
            }
            '{' => {
                tokens.push(Token::Open);
                i += 1;
            }
            '}' => {
                tokens.push(Token::Close);
                i += 1;
            }
            '/' if i + 1 < chars.len() && chars[i + 1] == '/' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            c if c.is_whitespace() => i += 1,
            _ => {
                let start = i;
                while i < chars.len() {
                    let ch = chars[i];
                    if ch.is_whitespace() || ch == '{' || ch == '}' || ch == '"' {
                        break;
                    }
                    i += 1;
                }
                tokens.push(Token::Str(chars[start..i].iter().collect()));
            }
        }
    }

    tokens
}
