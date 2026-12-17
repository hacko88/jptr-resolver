//! RFC 6901 pointer parsing and evaluation.

use std::fmt;

use crate::json::Value;

#[derive(Debug, PartialEq)]
pub enum PointerError {
    MissingSlash,
    BadEscape(String),
    MissingToken { token: String },
    NotContainer { token: String, found: &'static str },
}

impl fmt::Display for PointerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PointerError::MissingSlash => write!(f, "pointer must start with '/'"),
            PointerError::BadEscape(raw) => write!(f, "invalid escape '{}'", raw),
            PointerError::MissingToken { token } => write!(f, "no member named '{}'", token),
            PointerError::NotContainer { token, found } => {
                write!(f, "token '{}' cannot index into {}", token, found)
            }
        }
    }
}

impl std::error::Error for PointerError {}

pub fn parse_pointer(text: &str) -> Result<Vec<String>, PointerError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    if !text.starts_with('/') {
        return Err(PointerError::MissingSlash);
    }
    text[1..].split('/').map(decode_token).collect()
}

fn decode_token(raw: &str) -> Result<String, PointerError> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '~' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('0') => out.push('~'),
            Some('1') => out.push('/'),
            Some(other) => return Err(PointerError::BadEscape(format!("~{}", other))),
            None => return Err(PointerError::BadEscape("~".to_string())),
        }
    }
    Ok(out)
}

pub fn resolve<'a>(root: &'a Value, tokens: &[String]) -> Result<&'a Value, PointerError> {
    let mut current = root;
    for token in tokens {
        current = match current {
            Value::Object(map) => map
                .get(token)
                .ok_or_else(|| PointerError::MissingToken { token: token.clone() })?,
            Value::Array(items) => {
                let index = array_index(token)?;
                items
                    .get(index)
                    .ok_or_else(|| PointerError::MissingToken { token: token.clone() })?
            }
            other => {
                return Err(PointerError::NotContainer {
                    token: token.clone(),
                    found: other.type_name(),
                })
            }
        };
    }
    Ok(current)
}

fn array_index(token: &str) -> Result<usize, PointerError> {
    let digits_only = !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit());
    let no_padding = token == "0" || !token.starts_with('0');
    if !digits_only || !no_padding {
        return Err(PointerError::MissingToken { token: token.to_string() });
    }
    token
        .parse::<usize>()
        .map_err(|_| PointerError::MissingToken { token: token.to_string() })
}
