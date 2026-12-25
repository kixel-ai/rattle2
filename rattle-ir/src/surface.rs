//! The types in a signature, as `interface.txt` writes them. Whether MIR has the same type there is for its user to check.

use crate::interface::Written;
use crate::syntax::Format;

type Result<T> = std::result::Result<T, String>;

/// The library's `Vec`, as MIR names it.
pub const VEC: &str = "alloc::vec::Vec";
/// A `Vec<u8>` that Rattle proved is UTF-8.
pub const STRING: &str = "std::string::String";

/// A type in a signature, which reads the same in Rattle and in Rust apart from `MaybeNan`.
#[derive(Clone, Debug, PartialEq)]
pub enum Surface {
    Unit,
    Scalar(String),
    /// It can be any NaN, as Rust's can.
    Float(Format),
    /// Rattle's own code doesn't see which NaN it is, and Rust's may.
    MaybeNan(Format),
    Slice {
        lifetime: Option<String>,
        is_mut: bool,
        element: Box<Surface>,
    },
    Str {
        lifetime: Option<String>,
    },
    /// Its block goes to the other side if the elements have one layout there. Otherwise each is converted.
    Vec(Box<Surface>),
    String,
    Array {
        element: Box<Surface>,
        len: u64,
    },
    /// Two or more.
    Tuple(Vec<Surface>),
    Option(Box<Surface>),
    Result(Box<Surface>, Box<Surface>),
    /// A public type of the crate, or of a Rattle crate that it uses.
    Named {
        name: String,
        lifetimes: Vec<String>,
        /// The source says `Self`.
        is_self: bool,
        /// Where Rattle's compiler found it. MIR also has that, but not behind a reference.
        path: Option<String>,
    },
    /// A reference to a public type of the crate, or a `&mut` to a `Vec` or a `String`. If Rust lays that out in its own
    /// way, MIR gets a value of its own for the call.
    Reference {
        lifetime: Option<String>,
        is_mut: bool,
        target: Box<Surface>,
    },
    /// `&mut (dyn FnMut(..) -> R + Unconditional + Drop)`, or `&` with `Fn`.
    Callback(Callback),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Callback {
    pub lifetime: Option<String>,
    pub is_mut: bool,
    pub parameters: Vec<Surface>,
    pub result: Box<Surface>,
}

impl Callback {
    /// The Rust type of a pointer to one.
    pub fn rust(&self) -> String {
        self.rust_with(&bare)
    }

    /// As [`Surface::rust_with`].
    pub fn rust_with(&self, named: Naming) -> String {
        let parameters = self.parameters.iter().map(|it| it.rust_with(named));
        let parameters: Vec<String> = parameters.collect();
        let result = match &*self.result {
            Surface::Unit => String::new(),
            it => format!(" -> {}", it.rust_with(named)),
        };
        let (access, name) = if self.is_mut {
            ("mut ", "FnMut")
        } else {
            ("", "Fn")
        };
        format!(
            "&{}{access}dyn {name}({}){result}",
            lifetime(&self.lifetime),
            parameters.join(", ")
        )
    }
}

/// What Rust calls one of the crate's types, by its name and its path in MIR.
pub type Naming<'a> = &'a dyn Fn(&str, Option<&str>) -> String;

fn bare(name: &str, _: Option<&str>) -> String {
    name.to_string()
}

fn lifetime(it: &Option<String>) -> String {
    it.as_ref().map_or(String::new(), |it| format!("{it} "))
}

fn rust_float(format: Format) -> &'static str {
    match format {
        Format::F32 => "f32",
        Format::F64 => "f64",
    }
}

impl Surface {
    /// Reads a type in a signature. `Self` is the owner of the `impl` that it is in.
    pub fn read(written: &Written, owner: Option<&Surface>) -> Result<Surface> {
        let mut surface = Surface::parse_in(&written.text, owner)?;
        let mut paths = written.paths.iter();
        surface.find(&mut paths)?;
        if let Some(it) = paths.next() {
            return Err(format!("`{}` doesn't name {it}", written.text));
        }
        Ok(surface)
    }

    fn find<'a>(&mut self, paths: &mut impl Iterator<Item = &'a String>) -> Result<()> {
        match self {
            Surface::Option(inner)
            | Surface::Reference { target: inner, .. }
            | Surface::Array { element: inner, .. }
            | Surface::Slice { element: inner, .. } => inner.find(paths),
            Surface::Tuple(fields) => fields.iter_mut().try_for_each(|it| it.find(paths)),
            Surface::Callback(it) => {
                it.parameters.iter_mut().try_for_each(|it| it.find(paths))?;
                it.result.find(paths)
            }
            Surface::Result(ok, err) => {
                ok.find(paths)?;
                err.find(paths)
            }
            Surface::Vec(element) => match paths.next() {
                Some(it) if it == VEC => element.find(paths),
                _ => Err("its `Vec` isn't the library's".into()),
            },
            Surface::String => match paths.next() {
                Some(it) if it == STRING => Ok(()),
                _ => Err("its `String` isn't the library's".into()),
            },
            Surface::Named { name, path, .. } => {
                let found = paths.next();
                if found.is_none_or(|it| {
                    let last = it.rsplit("::").next();
                    plant!(last != Some(name), "crate-alias" => last.is_none())
                }) {
                    return Err(format!(
                        "`{name}` isn't the name of a public type of the crate"
                    ));
                }
                *path = found.cloned();
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn parse(text: &str) -> Result<Surface> {
        Surface::parse_in(text, None)
    }

    fn parse_in(text: &str, owner: Option<&Surface>) -> Result<Surface> {
        let refused = |error| format!("no safe Rust type for `{text}`: {error}");
        let tokens = lex(text).map_err(refused)?;
        let mut parser = Parser {
            tokens,
            at: 0,
            depth: 0,
            owner,
        };
        let surface = parser.surface().map_err(refused)?;
        match parser.peek() {
            None => Ok(surface),
            Some(it) => Err(refused(format!("`{it}` is left over"))),
        }
    }

    /// The types that it is made of.
    pub fn parts(&self) -> Vec<&Surface> {
        match self {
            Surface::Slice { element: it, .. }
            | Surface::Array { element: it, .. }
            | Surface::Vec(it)
            | Surface::Option(it)
            | Surface::Reference { target: it, .. } => vec![it],
            Surface::Result(ok, err) => vec![ok, err],
            Surface::Tuple(fields) => fields.iter().collect(),
            Surface::Callback(it) => it.parameters.iter().chain([&*it.result]).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether it leads to a value that MIR only has the address of, and doesn't name.
    pub fn has_reference(&self) -> bool {
        matches!(self, Surface::Reference { .. })
            || self.parts().into_iter().any(Surface::has_reference)
    }

    /// Whether it has a type of the crate in it.
    pub fn has_named(&self) -> bool {
        matches!(self, Surface::Named { .. }) || self.parts().into_iter().any(Surface::has_named)
    }

    /// The same type outside of the `impl` that it is in.
    fn without_self(mut self) -> Surface {
        match &mut self {
            Surface::Named { is_self, .. } => *is_self = false,
            Surface::Slice { element: it, .. }
            | Surface::Array { element: it, .. }
            | Surface::Vec(it)
            | Surface::Option(it) => **it = it.clone().without_self(),
            Surface::Result(ok, err) => {
                **ok = ok.clone().without_self();
                **err = err.clone().without_self();
            }
            Surface::Tuple(fields) => {
                for it in fields {
                    *it = it.clone().without_self();
                }
            }
            _ => {}
        }
        self
    }

    pub fn rust(&self) -> String {
        self.rust_with(&bare)
    }

    /// Its Rust where the crate's types have these names.
    pub fn rust_with(&self, named: Naming) -> String {
        match self {
            Surface::Unit => "()".into(),
            Surface::Scalar(name) => name.clone(),
            Surface::Float(format) | Surface::MaybeNan(format) => rust_float(*format).into(),
            Surface::Slice {
                lifetime: it,
                is_mut,
                element,
            } => {
                let access = if *is_mut { "mut " } else { "" };
                format!("&{}{access}[{}]", lifetime(it), element.rust_with(named))
            }
            Surface::Str { lifetime: it } => format!("&{}str", lifetime(it)),
            Surface::Vec(element) => format!("Vec<{}>", element.rust_with(named)),
            Surface::String => "String".into(),
            Surface::Array { element, len } => format!("[{}; {len}]", element.rust_with(named)),
            Surface::Tuple(fields) => {
                let fields: Vec<String> = fields.iter().map(|it| it.rust_with(named)).collect();
                format!("({})", fields.join(", "))
            }
            Surface::Option(inner) => format!("Option<{}>", inner.rust_with(named)),
            Surface::Result(ok, err) => {
                format!("Result<{}, {}>", ok.rust_with(named), err.rust_with(named))
            }
            Surface::Named { is_self: true, .. } => "Self".into(),
            Surface::Named {
                name,
                lifetimes,
                path,
                ..
            } => {
                let name = named(name, path.as_deref());
                match lifetimes[..] {
                    [] => name,
                    _ => format!("{name}<{}>", lifetimes.join(", ")),
                }
            }
            Surface::Reference {
                lifetime: it,
                is_mut,
                target,
            } => {
                let access = if *is_mut { "mut " } else { "" };
                format!("&{}{access}{}", lifetime(it), target.rust_with(named))
            }
            Surface::Callback(it) => it.rust_with(named),
        }
    }
}

// ---- Reading one

struct Parser<'a> {
    /// What `Self` is.
    owner: Option<&'a Surface>,
    tokens: Vec<String>,
    at: usize,
    /// How many types this one is in.
    depth: usize,
}

fn lex(text: &str) -> Result<Vec<String>> {
    let mut tokens = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let is_word = |it: char| it.is_ascii_alphanumeric() || it == '_';
        let len = if first == '\'' {
            1 + rest[1..].find(|it| !is_word(it)).unwrap_or(rest.len() - 1)
        } else if is_word(first) {
            rest.find(|it| !is_word(it)).unwrap_or(rest.len())
        } else if rest.starts_with("->") || rest.starts_with("::") {
            2
        } else if "&<>()[],;+".contains(first) {
            1
        } else {
            return Err(format!("no rule for its `{first}`"));
        };
        tokens.push(rest[..len].to_string());
        rest = rest[len..].trim_start();
    }
    Ok(tokens)
}

impl Parser<'_> {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.at).map(String::as_str)
    }

    fn take(&mut self, token: &str) -> bool {
        let is_there = self.peek() == Some(token);
        self.at += usize::from(is_there);
        is_there
    }

    fn expect(&mut self, token: &str) -> Result<()> {
        if self.take(token) {
            return Ok(());
        }
        let found = self.peek().unwrap_or("its end");
        Err(format!("expected `{token}` and not `{found}`"))
    }

    fn next(&mut self) -> Result<String> {
        let token = self.peek().ok_or("it ends too early")?.to_string();
        self.at += 1;
        Ok(token)
    }

    fn lifetime(&mut self) -> Option<String> {
        let it = self.peek().filter(|it| it.starts_with('\''))?.to_string();
        self.at += 1;
        Some(it)
    }

    fn surface(&mut self) -> Result<Surface> {
        self.depth += 1;
        let surface = self.outer()?;
        self.depth -= 1;
        Ok(surface)
    }

    fn outer(&mut self) -> Result<Surface> {
        let word = self.next()?;
        Ok(match word.as_str() {
            "(" => {
                let mut fields = Vec::new();
                while !self.take(")") {
                    fields.push(self.surface()?);
                    if !self.take(",") {
                        self.expect(")")?;
                        break;
                    }
                }
                match fields.len() {
                    0 => Surface::Unit,
                    1 => return Err("it has parentheses, or a tuple of one".into()),
                    _ => Surface::Tuple(fields),
                }
            }
            "[" => {
                let element = Box::new(self.surface()?);
                self.expect(";")?;
                let len = self.next()?;
                let len = len
                    .replace('_', "")
                    .parse()
                    .map_err(|_| format!("the length `{len}` isn't written as a decimal number"))?;
                self.expect("]")?;
                Surface::Array { element, len }
            }
            "String" => Surface::String,
            "&" => self.reference()?,
            "f32" => Surface::Float(Format::F32),
            "f64" => Surface::Float(Format::F64),
            "bool" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32"
            | "i64" | "i128" | "isize" => Surface::Scalar(word),
            "MaybeNan" => {
                self.expect("<")?;
                let Surface::Float(format) = self.surface()? else {
                    return Err("`MaybeNan` is only for floats".into());
                };
                self.expect(">")?;
                Surface::MaybeNan(format)
            }
            "Vec" => {
                self.expect("<")?;
                let element = self.surface()?;
                self.expect(">")?;
                Surface::Vec(Box::new(element))
            }
            "Option" => {
                self.expect("<")?;
                let inner = self.surface()?;
                self.expect(">")?;
                Surface::Option(Box::new(inner))
            }
            "Result" => {
                self.expect("<")?;
                let ok = self.surface()?;
                self.expect(",")?;
                let err = self.surface()?;
                self.expect(">")?;
                Surface::Result(Box::new(ok), Box::new(err))
            }
            "Self" => match self.owner {
                Some(Surface::Named {
                    name, lifetimes, ..
                }) => Surface::Named {
                    name: name.clone(),
                    lifetimes: lifetimes.clone(),
                    is_self: true,
                    path: None,
                },
                _ => return Err("there is no type for its `Self`".into()),
            },
            _ if word.starts_with(|it: char| it.is_ascii_alphabetic()) => {
                // The compiler found where the whole path leads, so its last name is enough.
                let mut word = word;
                while self.take("::") {
                    word = self.next()?;
                }
                let mut lifetimes = Vec::new();
                if self.take("<") {
                    loop {
                        lifetimes.push(self.lifetime().ok_or("it has generic arguments")?);
                        if !self.take(",") {
                            break;
                        }
                    }
                    self.expect(">")?;
                }
                Surface::Named {
                    name: word,
                    lifetimes,
                    is_self: false,
                    path: None,
                }
            }
            _ => return Err(format!("no rule for its `{word}`")),
        })
    }

    fn reference(&mut self) -> Result<Surface> {
        let lifetime = self.lifetime();
        let is_mut = self.take("mut");
        if self.take("[") {
            let element = self.surface()?;
            if self.take(";") {
                return Err("a reference to an array should be to a slice".into());
            }
            self.expect("]")?;
            // Others would need a copy. `check` looks at a type of the crate.
            let (Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::Array { .. }
            | Surface::Named { .. }) = element
            else {
                return Err(
                    "a slice's elements have to be numbers, `bool`, arrays or a `Copy` struct"
                        .into(),
                );
            };
            return Ok(Surface::Slice {
                lifetime,
                is_mut,
                element: Box::new(element),
            });
        }
        if !is_mut && self.take("str") {
            return Ok(Surface::Str { lifetime });
        }
        if self.take("(") {
            let callback = self.callback(lifetime, is_mut)?;
            self.expect(")")?;
            return Ok(callback);
        }
        match self.surface() {
            Ok(Surface::Vec(it)) if !is_mut => {
                let it = it.rust();
                Err(format!("a `&Vec<{it}>` should be a `&[{it}]`"))
            }
            Ok(Surface::String) if !is_mut => Err("a `&String` should be a `&str`".into()),
            Ok(target @ (Surface::Named { .. } | Surface::Vec(_) | Surface::String)) => {
                Ok(Surface::Reference {
                    lifetime,
                    is_mut,
                    target: Box::new(target),
                })
            }
            _ => Err("no rule for what its reference leads to".into()),
        }
    }

    fn callback(&mut self, lifetime: Option<String>, is_mut: bool) -> Result<Surface> {
        self.expect("dyn")?;
        if self.depth > 1 {
            return Err("a callback is inside another type".into());
        }
        // Rust gives its closure for one call only, by the address of a local.
        if lifetime.as_ref().is_some_and(|it| it != "'_") {
            return Err("a callback with a named lifetime could be kept after the call".into());
        }
        self.expect(if is_mut { "FnMut" } else { "Fn" })?;
        self.expect("(")?;
        let mut parameters = Vec::new();
        while !self.take(")") {
            parameters.push(self.surface()?);
            if !self.take(",") {
                self.expect(")")?;
                break;
            }
        }
        let result = match self.take("->") {
            true => self.surface()?,
            false => Surface::Unit,
        };
        if self.tokens[..self.at]
            .iter()
            .skip(2)
            .any(|it| it.starts_with('\'') && *it != "'_")
        {
            return Err("a callback's own types have a named lifetime".into());
        }
        if parameters
            .iter()
            .chain([&result])
            .any(Surface::has_reference)
        {
            return Err(
                "a callback takes and gives types of the crate, a `Vec` and a `String` only by value"
                    .into(),
            );
        }
        let mut is_unconditional = false;
        while self.take("+") {
            match self.next()?.as_str() {
                "Unconditional" => is_unconditional = true,
                "Drop" => {}
                other => return Err(format!("Rust's closure may not be `{other}`")),
            }
        }
        if !is_unconditional {
            return Err("the closure may have a `requires`, as it isn't `Unconditional`".into());
        }
        Ok(Surface::Callback(Callback {
            lifetime,
            is_mut,
            parameters,
            result: Box::new(result),
        }))
    }
}

impl Callback {
    /// The same one, for code that is in no `impl` and gives it no lifetime.
    pub fn alone(&self) -> Callback {
        let parameters = self.parameters.iter().cloned();
        Callback {
            lifetime: None,
            is_mut: self.is_mut,
            parameters: parameters.map(Surface::without_self).collect(),
            result: Box::new(self.result.as_ref().clone().without_self()),
        }
    }

    /// The types of the crate that it takes and gives.
    pub fn named(&self) -> Vec<&Surface> {
        let mut left: Vec<&Surface> = self.parameters.iter().chain([&*self.result]).collect();
        let mut found = Vec::new();
        while let Some(it) = left.pop() {
            left.extend(it.parts());
            if let Surface::Named { .. } = it {
                found.push(it);
            }
        }
        found
    }
}
