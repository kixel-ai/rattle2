//! The syntax of a type in Rust, for no more than the types that [`crate::Paths::read`] has a rule for. It refuses the rest.

use crate::Result;

/// A type as it is written, less its parentheses.
pub enum Syntax {
    Never,
    /// The empty one is `()`.
    Tuple(Vec<Syntax>),
    Slice(Box<Syntax>),
    Array(Box<Syntax>, Length),
    Pointer {
        is_mut: bool,
        target: Box<Syntax>,
    },
    /// `fn(A) -> B`, whose types nothing reads.
    Function,
    Reference {
        lifetime: Option<String>,
        is_mut: bool,
        target: Box<Syntax>,
    },
    Dyn(Vec<Trait>),
    Path(Path),
}

pub enum Length {
    Number(u64),
    Parameter(String),
}

/// `a::b::C<'a, T>`.
pub struct Path {
    pub name: String,
    pub arguments: Vec<Argument>,
}

pub enum Argument {
    Lifetime(String),
    Type(Syntax),
}

/// A bound of a `dyn`.
pub struct Trait {
    pub path: String,
    pub closure: Option<Closure>,
}

/// The `(A, B) -> C` of a `Fn`.
pub struct Closure {
    pub takes: Vec<Syntax>,
    pub gives: Option<Box<Syntax>>,
}

/// Reads all of the text as one type.
pub fn parse(text: &str) -> Result<Syntax> {
    let mut parser = Parser {
        tokens: tokens(text)?,
        next: 0,
    };
    let ty = parser.ty(true)?;
    match parser.peek() {
        "" => Ok(ty),
        _ => Err(parser.unexpected()),
    }
}

/// Those that can't be a name in a path.
const KEYWORDS: [&str; 34] = [
    "_", "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where",
];

fn is_word(it: char) -> bool {
    it.is_alphanumeric() || it == '_'
}

/// Names, lifetimes, numbers, `::`, `->` and single characters.
fn tokens(text: &str) -> Result<Vec<&str>> {
    let mut all = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let word = |it: &str| it.find(|it| !is_word(it)).unwrap_or(it.len());
        let len = match first {
            '\'' => 1 + word(&rest[1..]),
            it if is_word(it) => word(rest),
            _ if rest.starts_with("::") || rest.starts_with("->") => 2,
            it if "()[]<>,;&*!+".contains(it) => 1,
            it => return Err(format!("no type has `{it}`")),
        };
        let (token, after) = rest.split_at(len);
        let name = token.strip_prefix('\'');
        if name.is_some_and(|it| !is_name(it)) || token.starts_with('\'') && after.starts_with('\'')
        {
            return Err(format!("`{token}` is no lifetime"));
        }
        all.push(token);
        rest = after.trim_start();
    }
    Ok(all)
}

fn is_name(it: &str) -> bool {
    it.starts_with(|it: char| is_word(it) && !it.is_numeric())
}

struct Parser<'t> {
    tokens: Vec<&'t str>,
    next: usize,
}

impl<'t> Parser<'t> {
    /// The next token, or an empty one at the end.
    fn peek(&self) -> &'t str {
        self.tokens.get(self.next).copied().unwrap_or("")
    }

    fn unexpected(&self) -> String {
        match self.peek() {
            "" => "the type has no end".into(),
            it => format!("no rule for `{it}` here"),
        }
    }

    fn eat(&mut self, token: &str) -> bool {
        let is_next = self.peek() == token;
        self.next += usize::from(is_next);
        is_next
    }

    fn expect(&mut self, token: &str) -> Result<()> {
        match self.eat(token) {
            true => Ok(()),
            false => Err(self.unexpected()),
        }
    }

    fn lifetime(&mut self) -> Option<String> {
        let it = self.peek();
        it.starts_with('\'').then(|| {
            self.next += 1;
            it.to_owned()
        })
    }

    fn name(&mut self) -> Result<&'t str> {
        let it = self.peek();
        if !is_name(it) || KEYWORDS.contains(&it) {
            return Err(self.unexpected());
        }
        self.next += 1;
        Ok(it)
    }

    /// Items up to this token, with a comma between each two and maybe after the last. Also whether it is after the last.
    fn list<T>(
        &mut self,
        end: &str,
        item: impl Fn(&mut Self) -> Result<T>,
    ) -> Result<(Vec<T>, bool)> {
        let (mut all, mut has_comma) = (Vec::new(), false);
        while !self.eat(end) {
            if !all.is_empty() && !has_comma {
                return Err(self.unexpected());
            }
            all.push(item(self)?);
            has_comma = self.eat(",");
        }
        Ok((all, has_comma))
    }

    /// A `+` can come after a bound only where `many` says so, as `&dyn A + B` is ambiguous.
    fn ty(&mut self, many: bool) -> Result<Syntax> {
        if self.eat("(") {
            let (mut all, has_comma) = self.list(")", |it| it.ty(true))?;
            return Ok(match all.pop() {
                Some(only) if all.is_empty() && !has_comma => only,
                last => {
                    all.extend(last);
                    Syntax::Tuple(all)
                }
            });
        }
        if self.eat("!") {
            return Ok(Syntax::Never);
        }
        if self.eat("[") {
            let element = Box::new(self.ty(true)?);
            let ty = match self.eat(";") {
                true => Syntax::Array(element, self.length()?),
                false => Syntax::Slice(element),
            };
            self.expect("]")?;
            return Ok(ty);
        }
        if self.eat("*") {
            let is_mut = self.eat("mut");
            if !is_mut {
                self.expect("const")?;
            }
            let target = Box::new(self.ty(false)?);
            return Ok(Syntax::Pointer { is_mut, target });
        }
        if self.eat("&") {
            return Ok(Syntax::Reference {
                lifetime: self.lifetime(),
                is_mut: self.eat("mut"),
                target: Box::new(self.ty(false)?),
            });
        }
        if self.eat("fn") {
            self.closure()?;
            return Ok(Syntax::Function);
        }
        if self.eat("dyn") {
            let first = self.bound()?;
            return self.bounds(first, many);
        }
        let name = self.path()?;
        if self.eat("<") {
            let (arguments, _) = self.list(">", |it| match it.lifetime() {
                Some(it) => Ok(Argument::Lifetime(it)),
                None => it.ty(true).map(Argument::Type),
            })?;
            return Ok(Syntax::Path(Path { name, arguments }));
        }
        // Without a `dyn`, more than one bound says that they are bounds.
        if many && self.peek() == "+" {
            let (path, closure) = (name, None);
            return self.bounds(Trait { path, closure }, many);
        }
        let arguments = Vec::new();
        Ok(Syntax::Path(Path { name, arguments }))
    }

    /// A number, or a parameter's name.
    fn length(&mut self) -> Result<Length> {
        let it = self.peek();
        if !it.starts_with(|it: char| it.is_ascii_digit()) {
            return Ok(Length::Parameter(self.name()?.to_owned()));
        }
        self.next += 1;
        let digits = it.replace('_', "");
        let digits = digits.strip_suffix("usize").unwrap_or(&digits);
        let (digits, radix) = match digits.get(..2) {
            Some("0x") => (&digits[2..], 16),
            Some("0o") => (&digits[2..], 8),
            Some("0b") => (&digits[2..], 2),
            _ => (digits, 10),
        };
        let number = u64::from_str_radix(digits, radix);
        let number = number.map_err(|error| format!("`{it}` is no length: {error}"))?;
        Ok(Length::Number(number))
    }

    fn path(&mut self) -> Result<String> {
        let mut path = self.name()?.to_owned();
        while self.eat("::") {
            path = format!("{path}::{}", self.name()?);
        }
        Ok(path)
    }

    fn bounds(&mut self, first: Trait, many: bool) -> Result<Syntax> {
        let mut all = vec![first];
        while many && self.eat("+") {
            all.push(self.bound()?);
        }
        Ok(Syntax::Dyn(all))
    }

    fn bound(&mut self) -> Result<Trait> {
        let path = self.path()?;
        let closure = match self.peek() {
            "(" => Some(self.closure()?),
            _ => None,
        };
        Ok(Trait { path, closure })
    }

    fn closure(&mut self) -> Result<Closure> {
        self.expect("(")?;
        let (takes, _) = self.list(")", |it| it.ty(true))?;
        let gives = match self.eat("->") {
            true => Some(Box::new(self.ty(false)?)),
            false => None,
        };
        Ok(Closure { takes, gives })
    }
}
