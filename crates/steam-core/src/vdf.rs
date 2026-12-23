//! Lecture du format texte VDF utilisé par les fichiers de configuration de Steam.

use std::{iter::Peekable, str::Chars};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Map(Vec<(String, Value)>),
}

impl Value {
    /// Cherche une clé sans tenir compte de la casse, comme le fait Steam.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries()
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            Value::Map(_) => None,
        }
    }

    pub fn entries(&self) -> &[(String, Value)] {
        match self {
            Value::Map(entries) => entries,
            Value::Text(_) => &[],
        }
    }
}

enum Token {
    Text(String),
    Open,
    Close,
}

/// Renvoie `None` si le fichier est mal formé.
pub fn parse(input: &str) -> Option<Value> {
    let mut chars = input.trim_start_matches('\u{feff}').chars().peekable();
    // Pile des blocs ouverts : le nom du bloc et ses entrées.
    let mut stack: Vec<(String, Vec<(String, Value)>)> = vec![(String::new(), Vec::new())];
    let mut key: Option<String> = None;

    while let Some(token) = next_token(&mut chars)? {
        match token {
            Token::Text(text) => match key.take() {
                None => key = Some(text),
                Some(name) => stack.last_mut()?.1.push((name, Value::Text(text))),
            },
            Token::Open => stack.push((key.take()?, Vec::new())),
            Token::Close => {
                if key.is_some() || stack.len() < 2 {
                    return None;
                }
                let (name, entries) = stack.pop()?;
                stack.last_mut()?.1.push((name, Value::Map(entries)));
            }
        }
    }

    if key.is_some() || stack.len() != 1 {
        return None;
    }
    Some(Value::Map(stack.pop()?.1))
}

/// `None` signale une erreur, `Some(None)` la fin du fichier.
fn next_token(chars: &mut Peekable<Chars>) -> Option<Option<Token>> {
    loop {
        match chars.next() {
            None => return Some(None),
            Some(c) if c.is_whitespace() => {}
            Some('{') => return Some(Some(Token::Open)),
            Some('}') => return Some(Some(Token::Close)),
            Some('/') if chars.peek() == Some(&'/') => {
                chars.by_ref().find(|c| *c == '\n');
            }
            Some('"') => {
                let mut text = String::new();
                loop {
                    match chars.next()? {
                        '"' => return Some(Some(Token::Text(text))),
                        '\\' => match chars.next()? {
                            'n' => text.push('\n'),
                            't' => text.push('\t'),
                            other => text.push(other),
                        },
                        other => text.push(other),
                    }
                }
            }
            Some(first) => {
                let mut text = String::from(first);
                while let Some(c) =
                    chars.next_if(|c| !c.is_whitespace() && !matches!(c, '{' | '}' | '"'))
                {
                    text.push(c);
                }
                return Some(Some(Token::Text(text)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_blocks_escapes_and_comments() {
        let value = parse("\"Root\"\n{\n // note\n \"a\" \"x \\\"y\\\" C:\\\\z\"\n \"b\" { \"c\" \"1\" }\n}")
            .unwrap();
        let root = value.get("root").unwrap();
        assert_eq!(root.get("a").unwrap().text(), Some("x \"y\" C:\\z"));
        assert_eq!(root.get("B").unwrap().get("c").unwrap().text(), Some("1"));
    }

    #[test]
    fn rejects_malformed_input() {
        for input in ["\"a\" {", "}", "\"a\"", "\"a", "{ }"] {
            assert_eq!(parse(input), None, "{input}");
        }
    }
}
