//! The language of conditions, `any(unix, target_os = "wasi")`, and what it says for the one target.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// What is known of the target. A name that it doesn't have is an error, since a typo would remove code.
#[derive(Clone, Debug, Default)]
pub struct Target {
    /// What is on, like `unix`.
    pub on: BTreeSet<String>,
    /// What is off, like `miri`.
    pub off: BTreeSet<String>,
    /// The values of `target_os` and the like.
    pub values: BTreeMap<String, Vec<String>>,
}

/// The conditions of a crate.
#[derive(Clone, Debug, Default)]
pub struct Conditions {
    pub target: Target,
    /// All features in its manifest, and whether they are on.
    pub features: BTreeMap<String, bool>,
}

/// `test` is the one thing that stays open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    True,
    False,
    Test,
    NotTest,
}

impl Truth {
    fn new(in_test: bool, otherwise: bool) -> Self {
        match (in_test, otherwise) {
            (true, true) => Truth::True,
            (false, false) => Truth::False,
            (true, false) => Truth::Test,
            (false, true) => Truth::NotTest,
        }
    }

    pub fn and(self, other: Self) -> Self {
        let both = |it: Self| {
            (
                matches!(it, Truth::True | Truth::Test),
                matches!(it, Truth::True | Truth::NotTest),
            )
        };
        let ((a, b), (c, d)) = (both(self), both(other));
        Truth::new(a && c, b && d)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Predicate {
    Literal(bool),
    Name(String),
    Value(String, String),
    Not(Box<Predicate>),
    All(Vec<Predicate>),
    Any(Vec<Predicate>),
}

impl Predicate {
    pub fn parse(text: &str) -> Result<Self, String> {
        let tokens = tokens(text)?;
        let mut parser = Parser {
            tokens: &tokens,
            position: 0,
        };
        let predicate = parser.predicate()?;
        // A comma may be at the end.
        parser.take(",");
        match parser.tokens.get(parser.position) {
            None => Ok(predicate),
            Some(token) => Err(format!("`{token}` after the condition `{text}`")),
        }
    }

    fn holds(&self, conditions: &Conditions, in_test: bool) -> Result<bool, String> {
        let target = &conditions.target;
        Ok(match self {
            Predicate::Literal(value) => *value,
            Predicate::Name(name) if name == "test" => in_test,
            Predicate::Name(name) if target.on.contains(name) => true,
            Predicate::Name(name) if target.off.contains(name) => false,
            Predicate::Name(name) => {
                return Err(format!("the target doesn't say whether `{name}` holds"));
            }
            Predicate::Value(name, value) if name == "feature" => {
                match conditions.features.get(value) {
                    Some(is_on) => *is_on,
                    None => return Err(format!("the crate has no feature `{value}`")),
                }
            }
            Predicate::Value(name, value) => match target.values.get(name) {
                Some(values) => values.contains(value),
                None => return Err(format!("the target has no value for `{name}`")),
            },
            Predicate::Not(inner) => !inner.holds(conditions, in_test)?,
            Predicate::All(parts) => {
                let parts: Vec<bool> = parts
                    .iter()
                    .map(|it| it.holds(conditions, in_test))
                    .collect::<Result<_, _>>()?;
                parts.into_iter().all(|it| it)
            }
            Predicate::Any(parts) => {
                let parts: Vec<bool> = parts
                    .iter()
                    .map(|it| it.holds(conditions, in_test))
                    .collect::<Result<_, _>>()?;
                parts.into_iter().any(|it| it)
            }
        })
    }
}

impl Conditions {
    pub fn truth(&self, predicate: &str) -> Result<Truth, String> {
        let predicate = Predicate::parse(predicate)?;
        Ok(Truth::new(
            predicate.holds(self, true)?,
            predicate.holds(self, false)?,
        ))
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl Parser<'_> {
    fn take(&mut self, sign: &str) -> bool {
        let is_next = matches!(self.tokens.get(self.position), Some(Token::Sign(it)) if it.to_string() == sign);
        self.position += usize::from(is_next);
        is_next
    }

    fn expect(&mut self, sign: &str) -> Result<(), String> {
        if self.take(sign) {
            Ok(())
        } else {
            Err(format!("a condition without its `{sign}`"))
        }
    }

    fn predicate(&mut self) -> Result<Predicate, String> {
        let Some(Token::Word(name)) = self.tokens.get(self.position) else {
            return Err("a condition without a name".to_owned());
        };
        self.position += 1;
        if self.take("=") {
            let Some(Token::Text(value)) = self.tokens.get(self.position) else {
                return Err(format!("`{name}` has no value"));
            };
            self.position += 1;
            return Ok(Predicate::Value(name.clone(), value.clone()));
        }
        if !self.take("(") {
            return Ok(match name.as_str() {
                "true" => Predicate::Literal(true),
                "false" => Predicate::Literal(false),
                _ => Predicate::Name(name.clone()),
            });
        }
        let mut parts = Vec::new();
        while !self.take(")") {
            parts.push(self.predicate()?);
            if !self.take(",") {
                self.expect(")")?;
                break;
            }
        }
        match (name.as_str(), parts.len()) {
            ("all", _) => Ok(Predicate::All(parts)),
            ("any", _) => Ok(Predicate::Any(parts)),
            ("not", 1) => Ok(Predicate::Not(Box::new(parts.remove(0)))),
            _ => Err(format!("`{name}` with {} conditions", parts.len())),
        }
    }
}

enum Token {
    Word(String),
    Text(String),
    Sign(char),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Word(word) => write!(f, "{word}"),
            Token::Text(text) => write!(f, "{text:?}"),
            Token::Sign(sign) => write!(f, "{sign}"),
        }
    }
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let (mut tokens, mut rest) = (Vec::new(), text);
    while let Some(first) = rest.chars().next() {
        if first.is_whitespace() {
            rest = rest.trim_start();
        } else if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |it| it.1);
        } else if first == '"' {
            let Some((value, after)) = rest[1..].split_once('"') else {
                return Err("a text without an end".into());
            };
            tokens.push(Token::Text(value.to_owned()));
            rest = after;
        } else if first.is_alphanumeric() || first == '_' {
            let end = rest
                .find(|it: char| !it.is_alphanumeric() && it != '_')
                .unwrap_or(rest.len());
            tokens.push(Token::Word(rest[..end].to_owned()));
            rest = &rest[end..];
        } else if "(),=".contains(first) {
            tokens.push(Token::Sign(first));
            rest = &rest[1..];
        } else {
            return Err(format!("`{first}` in the condition `{text}`"));
        }
    }
    Ok(tokens)
}

#[cfg(test)]
pub(crate) mod test;
