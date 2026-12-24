//! The types that cross between safe Rust and MIR, and how a value of each does.

use crate::emit::{Emitter, number};
use crate::interface::{Form, Variant, Written};
use crate::ops::{Number, Scalar};
use crate::syntax::{Format, Int};
use crate::types::{Id, Type};

type Result<T> = std::result::Result<T, String>;

/// The `Vec` that crosses, as MIR names it. Rust frees its block, so the allocator has to be the one that `rt` has.
const VEC: &str = "alloc::vec::Vec";
const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";
/// A `Vec<u8>` that Rattle proved is UTF-8.
const STRING: &str = "std::string::String";
/// How a type that the compiler made starts, such as a tuple.
const GENERATED: &str = "generated_";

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
        let parameters: Vec<String> = self.parameters.iter().map(Surface::rust).collect();
        let result = match &*self.result {
            Surface::Unit => String::new(),
            it => format!(" -> {}", it.rust()),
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
    fn parts(&self) -> Vec<&Surface> {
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
                format!("&{}{access}[{}]", lifetime(it), element.rust())
            }
            Surface::Str { lifetime: it } => format!("&{}str", lifetime(it)),
            Surface::Vec(element) => format!("Vec<{}>", element.rust()),
            Surface::String => "String".into(),
            Surface::Array { element, len } => format!("[{}; {len}]", element.rust()),
            Surface::Tuple(fields) => {
                let fields: Vec<String> = fields.iter().map(Surface::rust).collect();
                format!("({})", fields.join(", "))
            }
            Surface::Option(inner) => format!("Option<{}>", inner.rust()),
            Surface::Result(ok, err) => format!("Result<{}, {}>", ok.rust(), err.rust()),
            Surface::Named { is_self: true, .. } => "Self".into(),
            Surface::Named {
                name, lifetimes, ..
            } => match lifetimes[..] {
                [] => name.clone(),
                _ => format!("{name}<{}>", lifetimes.join(", ")),
            },
            Surface::Reference {
                lifetime: it,
                is_mut,
                target,
            } => {
                let access = if *is_mut { "mut " } else { "" };
                format!("&{}{access}{}", lifetime(it), target.rust())
            }
            Surface::Callback(it) => it.rust(),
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

// ---- Values

/// Rust lays out what this leads to in its own way, so MIR can't have its address.
fn only_a_parameter(surface: &Surface) -> String {
    format!(
        "no translation here for `{}`, which has to be a function's own parameter",
        surface.rust()
    )
}

/// What a public type of the crate is in Rust.
pub enum Kind {
    /// Rust can only pass its values on. If all its fields are public, this is why it isn't a [`Value`].
    Opaque(Option<String>),
    Value(Value),
}

/// A struct or an enum with nothing to hide. Rust has one of its own, with the same variants and fields.
pub struct Value {
    /// The one variant of a struct has no name.
    pub variants: Vec<(String, Form, Vec<Part>)>,
    /// The order of a struct's fields in memory, if Rust has them just as MIR does.
    pub order: Option<Vec<usize>>,
    pub traits: Traits,
}

pub struct Part {
    pub name: String,
    pub docs: Vec<String>,
    pub surface: Surface,
    pub id: Id,
}

/// What a type can derive.
#[derive(Clone, Copy)]
pub struct Traits {
    pub clone: bool,
    pub debug: bool,
    pub partial_eq: bool,
    pub eq: bool,
}

impl Traits {
    pub const ALL: Traits = Traits {
        clone: true,
        debug: true,
        partial_eq: true,
        eq: true,
    };

    pub fn and(self, other: Traits) -> Traits {
        Traits {
            clone: self.clone && other.clone,
            debug: self.debug && other.debug,
            partial_eq: self.partial_eq && other.partial_eq,
            eq: self.eq && other.eq,
        }
    }
}

/// A public type of the crate, once something has used it.
pub struct Wrapped {
    pub name: String,
    pub id: Id,
}

impl Emitter<'_, '_> {
    /// Checks that MIR's type is this one, or names both.
    pub fn check(&mut self, surface: &Surface, id: Id) -> Result<()> {
        if self.is_same(surface, id)? {
            return Ok(());
        }
        Err(format!(
            "`{}` in the source is {} in its MIR",
            surface.rust(),
            self.types.name(id)
        ))
    }

    /// Whether MIR's type is this one. If it is, but Rust can't have it, this fails.
    pub fn is_same(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        Ok(match (surface, self.types.get(id).clone()) {
            (Surface::Unit, Type::Unit) => true,
            (Surface::Scalar(name), own) => match Scalar::of(&own) {
                Some(Scalar::Bool | Scalar::Number(Number { .. })) => *name == self.types.name(id),
                _ => false,
            },
            (Surface::Float(format), Type::Float(own))
            | (Surface::MaybeNan(format), Type::MaybeNan(own)) => *format == own,
            (
                Surface::Slice {
                    is_mut, element, ..
                },
                Type::Named(path, arguments),
            ) => {
                let expected = match is_mut {
                    true => "core::slice::MutSlice",
                    false => "core::slice::RefSlice",
                };
                match arguments[..] {
                    [own] if path == expected && self.is_same(element, own)? => {
                        self.check_element(element, own)?;
                        true
                    }
                    _ => false,
                }
            }
            (Surface::Str { .. }, Type::Named(path, _)) => path == "core::str::RefStr",
            (Surface::Vec(element), Type::Named(path, arguments)) => match arguments[..] {
                [own, ..]
                    if path == VEC && id == self.vec(own) && self.is_same(element, own)? =>
                {
                    self.check_room(element, own)?;
                    true
                }
                _ => false,
            },
            (Surface::String, Type::Named(path, _)) => path == STRING,
            (Surface::Array { element, len }, Type::Array(own, own_len)) => {
                *len == own_len && self.is_same(element, own)?
            }
            (Surface::Tuple(surfaces), Type::Named(..)) => match self.tuple(id)? {
                Some(own) if own.len() == surfaces.len() => {
                    let mut is_same = true;
                    for (surface, own) in surfaces.iter().zip(own) {
                        is_same = is_same && self.is_same(surface, own)?;
                    }
                    is_same
                }
                _ => false,
            },
            (Surface::Option(inner), Type::Named(path, arguments)) => match arguments[..] {
                [own] if path == "core::option::Option" => self.is_same(inner, own)?,
                _ => false,
            },
            (Surface::Result(ok, err), Type::Named(path, arguments)) => match arguments[..] {
                [own_ok, own_err] if path == "core::result::Result" => {
                    self.is_same(ok, own_ok)? && self.is_same(err, own_err)?
                }
                _ => false,
            },
            (
                Surface::Named {
                    name, path: known, ..
                },
                Type::Named(path, arguments),
            ) => {
                arguments.is_empty()
                    && self.interface.types.contains_key(&path)
                    && path.rsplit("::").next() == Some(name)
                    && known.as_ref().is_none_or(|it| *it == path)
            }
            (Surface::Reference { target, .. }, Type::NonNull) => {
                let own = self.target(target)?;
                self.check(target, own)?;
                true
            }
            (Surface::Callback(it), Type::Named(path, _)) => {
                path == match it.is_mut {
                    true => "core::object::MutDyn",
                    false => "core::object::RefDyn",
                }
            }
            _ => false,
        })
    }

    /// Rust's slice and MIR's have the same elements only if the wrapper is MIR's own type.
    fn check_element(&mut self, element: &Surface, id: Id) -> Result<()> {
        // `incoming` looks at the alignment of a `u128`.
        if let Surface::Scalar(_) = element {
            return Ok(());
        }
        if !self.is_exact(element, id)? {
            return Err(format!(
                "a slice of `{}` would need a copy, as Rust lays it out in its own way",
                element.rust()
            ));
        }
        let mut element = element;
        let mut id = id;
        while let (Surface::Array { element: inner, .. }, Type::Array(own, _)) =
            (element, self.types.get(id))
        {
            (element, id) = (inner, *own);
        }
        match element {
            Surface::Named { name, .. } if !self.is_copy(id)? => {
                Err(format!("the elements of a slice of `{name}` aren't `Copy`"))
            }
            _ => Ok(()),
        }
    }

    /// The two count the room for elements without a size differently, and Rust may align a `u128` less.
    fn check_room(&mut self, element: &Surface, id: Id) -> Result<()> {
        let is_empty = self
            .layouts(id)?
            .iter()
            .any(|it| it.size == plant!(0, "vec-room" => 1));
        if is_empty || self.is_wide(id) {
            return Err(format!(
                "no translation for a `Vec` of `{}`, whose elements have no size or are of 128 bits",
                element.rust()
            ));
        }
        Ok(())
    }

    /// The fields of a tuple. It is as good as one if it only looks the same.
    fn tuple(&mut self, id: Id) -> Result<Option<Vec<Id>>> {
        let Type::Named(path, arguments) = self.types.get(id).clone() else {
            return Ok(None);
        };
        if !path.starts_with(GENERATED) || !self.is_struct(id)? {
            return Ok(None);
        }
        let variants = self.types.variants(&path, &arguments)?;
        Ok((variants == [arguments]).then(|| variants.concat()))
    }

    /// Whether Rust has the same bytes for it as MIR, so that either can use the other's address.
    pub fn is_exact(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        Ok(match surface {
            Surface::Unit | Surface::Float(_) | Surface::MaybeNan(_) => true,
            Surface::Scalar(name) => !name.ends_with("128"),
            Surface::Array { element, .. } => match *self.types.get(id) {
                Type::Array(own, _) => self.is_exact(element, own)?,
                _ => false,
            },
            Surface::Named { .. } if self.variants_of(id).is_some() => false,
            Surface::Named { .. } => match &*self.kind(id)? {
                Kind::Opaque(_) => true,
                Kind::Value(it) => it.order.is_some(),
            },
            _ => false,
        })
    }

    /// Whether a value of its own for MIR takes no more than moving this one. If it is also `shared`, two may be there
    /// at once: none of its types can change through a `&`, as an opaque one might.
    pub fn is_shallow(&mut self, surface: &Surface, id: Id, is_shared: bool) -> Result<bool> {
        let own = match (surface, self.types.get(id).clone()) {
            (Surface::Vec(element), Type::Named(_, arguments)) => {
                return self.is_exact(element, arguments[0]);
            }
            (Surface::Slice { is_mut, .. }, _) => return Ok(!(*is_mut && is_shared)),
            (Surface::Named { .. }, _) => {
                let kind = self.kind(id)?;
                let Kind::Value(it) = &*kind else {
                    return Ok(plant!(!is_shared, "value-shared" => true) || self.is_copy(id)?);
                };
                for part in it.variants.iter().flat_map(|(.., parts)| parts) {
                    if !self.is_shallow(&part.surface, part.id, is_shared)? {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            (Surface::Tuple(_), _) => self.tuple(id)?.unwrap_or_default(),
            (Surface::Array { .. }, Type::Array(own, _)) => vec![own],
            (Surface::Option(_) | Surface::Result(..), Type::Named(_, arguments)) => arguments,
            _ => return Ok(true),
        };
        for (surface, own) in surface.parts().into_iter().zip(own) {
            if !self.is_shallow(surface, own, is_shared)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// What a type that has it as a field can derive.
    pub fn traits_of(&mut self, surface: &Surface, id: Id) -> Result<Traits> {
        let all = Traits::ALL;
        let none = Traits {
            clone: false,
            debug: false,
            partial_eq: false,
            eq: false,
        };
        let own = match (surface, self.types.get(id).clone()) {
            (Surface::Float(_) | Surface::MaybeNan(_), _) => {
                return Ok(Traits { eq: false, ..all });
            }
            (Surface::Reference { .. } | Surface::Callback(_), _) => return Ok(none),
            (Surface::Named { .. }, _) => {
                return Ok(match &*self.kind(id)? {
                    Kind::Value(it) => it.traits,
                    Kind::Opaque(_) => Traits {
                        clone: self.is_copy(id)?,
                        ..none
                    },
                });
            }
            (Surface::Tuple(fields), _) if fields.len() > 12 => return Ok(none),
            (Surface::Tuple(_), _) => self.tuple(id)?.unwrap_or_default(),
            (Surface::Array { .. }, Type::Array(own, _)) => vec![own],
            (_, Type::Named(_, arguments)) => arguments,
            _ => Vec::new(),
        };
        let mut traits = all;
        for (surface, own) in surface.parts().into_iter().zip(own) {
            traits = traits.and(self.traits_of(surface, own)?);
        }
        if let Surface::Slice { is_mut: true, .. } = surface {
            traits.clone = false;
        }
        Ok(traits)
    }

    /// Whether Rust has a type of its own for a public type of the crate. What is wrong with one, its wrapper says.
    pub fn is_value(&mut self, id: Id) -> bool {
        self.variants_of(id).is_some() || matches!(self.kind(id).as_deref(), Ok(Kind::Value(_)))
    }

    /// The variants of a public enum of the crate.
    pub fn variants_of(&self, id: Id) -> Option<&[Variant]> {
        match self.types.get(id) {
            Type::Named(path, _) => self.interface.types.get(path)?.variants.as_deref(),
            _ => None,
        }
    }

    /// Whether a value of this type could hold a reference that isn't `'static`.
    pub fn may_borrow(&self, surface: &Surface) -> bool {
        match surface {
            Surface::Unit
            | Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::String => false,
            Surface::Vec(_)
            | Surface::Array { .. }
            | Surface::Tuple(_)
            | Surface::Option(_)
            | Surface::Result(..) => surface.parts().into_iter().any(|it| self.may_borrow(it)),
            // The source may leave its lifetimes out.
            Surface::Named { path, .. } => {
                let shape = path.as_ref().and_then(|it| self.interface.types.get(it));
                shape.is_none_or(|it| !it.lifetimes.is_empty() || !it.generics.is_empty())
            }
            Surface::Slice { .. }
            | Surface::Str { .. }
            | Surface::Reference { .. }
            | Surface::Callback(_) => true,
        }
    }

    /// The `Vec` of this in MIR.
    pub fn vec(&mut self, element: Id) -> Id {
        let global = self.types.intern(Type::Named(GLOBAL.into(), Vec::new()));
        let witness = Type::Witness(GLOBAL_ALLOCATOR.into(), Vec::new());
        let witness = self.types.intern(witness);
        self.types
            .intern(Type::Named(VEC.into(), vec![element, global, witness]))
    }

    /// MIR's types for this `Vec`, its header and its allocator. The pin fixes what the header's numbers are: the
    /// capacity, and then the length.
    fn vec_types(&mut self, id: Id) -> Result<[String; 3]> {
        if plant!(!self.types.has_own_heap(), "other-allocator" => false) {
            return Err("no translation for its `Vec`, as the crate has a `#[global_allocator]`, and Rust another".into());
        }
        let changed = || "its `Vec` isn't the one that mir2rs knows".to_string();
        let Type::Named(path, arguments) = self.types.get(id).clone() else {
            return Err(changed());
        };
        let [header, global] = match self.types.variants(&path, &arguments)?.as_slice() {
            [fields] => <[Id; 2]>::try_from(fields.as_slice()).map_err(|_| changed())?,
            _ => return Err(changed()),
        };
        let Type::Named(path, arguments) = self.types.get(header).clone() else {
            return Err(changed());
        };
        let fields = match self.types.variants(&path, &arguments)?.as_slice() {
            [fields] => fields.clone(),
            _ => return Err(changed()),
        };
        let fields: Vec<&Type> = fields.iter().map(|&it| self.types.get(it)).collect();
        if fields != [&Type::NonNull, &Type::Usize, &Type::Usize] || arguments.len() != 1 {
            return Err(changed());
        }
        Ok([self.ty(id)?, self.ty(header)?, self.ty(global)?])
    }

    /// MIR's `Vec` for one of Rust's, which this takes.
    fn vec_incoming(&mut self, element: &Surface, id: Id, value: &str) -> Result<String> {
        let [ty, header, global] = self.vec_types(id)?;
        let own = self.argument(id, 0)?;
        // A stand-in may give another `Vec` than MIR's, and the element's name here makes rustc say so.
        let is_exact = self.is_exact(element, own)?;
        let (item, items) = match plant!(is_exact, "vec-elements" => true) {
            true => {
                self.wrap(element, own);
                (element.rust(), value.to_string())
            }
            false => {
                let it = self.incoming(element, own, "it")?;
                let items = format!("{value}.into_iter().map(|it| {it}).collect::<Vec<_>>()");
                (self.ty(own)?, items)
            }
        };
        let parts = plant!(
            format!("rt::vec_parts::<{item}>"),
            "vec-named" => "rt::vec_parts".to_string(),
        );
        let (first, second) = plant!(("capacity", "len"), "vec-order" => ("len", "capacity"));
        Ok(format!(
            "{{ let (block, capacity, len) = {parts}({items}); \
             {ty} {{ f0: {header} {{ f0: block, f1: {first}, f2: {second} }}, f1: {global} {{}} }} }}"
        ))
    }

    /// Rust's `Vec` for one of MIR's.
    fn vec_outgoing(&mut self, element: &Surface, id: Id, value: &str) -> Result<String> {
        self.vec_types(id)?;
        let own = self.argument(id, 0)?;
        let (ty, rest) = match self.is_exact(element, own)? {
            true => {
                self.wrap(element, own);
                (element.rust(), String::new())
            }
            false => {
                let value = self.outgoing(element, own, "it")?;
                let rest = format!(".into_iter().map(|it| {value}).collect::<Vec<_>>()");
                (self.ty(own)?, rest)
            }
        };
        Ok(format!(
            "{{ let it = {value}.f0; rt::vec_from::<{ty}>(it.f0, it.f1, it.f2){rest} }}"
        ))
    }

    /// The `Vec<u8>` in MIR's `String`.
    fn string_bytes(&mut self, id: Id) -> Result<Id> {
        let bytes = self.only_field(id)?;
        let byte = self.types.intern(Type::Int(Int::U8));
        match bytes == self.vec(byte) {
            true => Ok(bytes),
            false => Err("its `String` isn't the one that mir2rs knows".into()),
        }
    }

    /// Whether Rust's type is a `#[repr(transparent)]` struct around MIR's. An array of them goes over as a whole, since
    /// LLVM copies each one by itself after a `map`.
    fn is_transparent(&mut self, surface: &Surface, id: Id) -> Result<bool> {
        Ok(matches!(surface, Surface::Named { .. }) && !self.is_value(id) && self.is_copy(id)?)
    }

    /// MIR's value for one of Rust's, which has to be a place.
    pub fn incoming(&mut self, surface: &Surface, id: Id, place: &str) -> Result<String> {
        self.check(surface, id)?;
        let ty = self.ty(id)?;
        Ok(match surface {
            Surface::Unit | Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_) => {
                place.to_string()
            }
            Surface::Slice {
                is_mut, element, ..
            } => {
                let start = match is_mut {
                    true => format!("{place}.as_mut_ptr()"),
                    false => format!("{place}.as_ptr().cast_mut()"),
                };
                let own = self.argument(id, 0)?;
                self.wrap(element, own);
                // The length comes first, since a use of a `&mut` ends the pointer from it.
                let own = format!("{ty} {{ f1: {place}.len(), f0: {start}.cast() }}");
                match &**element {
                    // On armv7, Rust aligns these less than Rattle does.
                    Surface::Scalar(name)
                        if name.ends_with(plant!("128", "wide-slice" => "256")) =>
                    {
                        format!("{{ const _: () = rt::check_layout::<{name}>(16, 16); {own} }}")
                    }
                    _ => own,
                }
            }
            Surface::Str { .. } => {
                let bytes = self.only_field(id)?;
                let bytes = self.ty(bytes)?;
                format!(
                    "{ty} {{ f0: {bytes} {{ f1: {place}.len(), f0: {place}.as_ptr().cast_mut() }} }}"
                )
            }
            Surface::Vec(element) => self.vec_incoming(element, id, place)?,
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let element = Surface::Scalar("u8".into());
                let bytes = self.vec_incoming(&element, bytes, &format!("{place}.into_bytes()"))?;
                format!("{ty} {{ f0: {bytes} }}")
            }
            Surface::Array { element, .. } => {
                let Type::Array(own, _) = *self.types.get(id) else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                match self.incoming(element, own, "it")? {
                    it if it == "it" => place.to_string(),
                    _ if self.is_transparent(element, own)? => {
                        format!("core::mem::transmute::<_, {ty}>({place})")
                    }
                    it => format!("{place}.map(|it| {it})"),
                }
            }
            Surface::Tuple(surfaces) => {
                let own = self.tuple(id)?.unwrap_or_default();
                let mut fields = Vec::new();
                for (index, (surface, own)) in surfaces.iter().zip(own).enumerate() {
                    fields.push(self.incoming(surface, own, &format!("all.{index}"))?);
                }
                let value = self.construct(id, 0, &fields)?;
                format!("{{ let mut all = {place}; {value} }}")
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let inner = self.incoming(inner, own, "it")?;
                format!("match {place} {{ None => {ty}::v0(), Some(it) => {ty}::v1({inner}) }}")
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.incoming(ok, own_ok, "it")?;
                let err = self.incoming(err, own_err, "it")?;
                format!("match {place} {{ Ok(it) => {ty}::v0({ok}), Err(it) => {ty}::v1({err}) }}")
            }
            Surface::Named { name, .. } => {
                self.wrap(surface, id);
                if self.is_value(id) {
                    return Ok(format!("{name}__into_mir({place})"));
                }
                match self.is_copy(id)? {
                    true => format!("{place}.0"),
                    // MIR has the value now, and drops it.
                    false => {
                        plant!(
                            format!("core::mem::ManuallyDrop::new({place}).0.get().read()"),
                            "owned-twice" => format!("{place}.0.get().read()"),
                        )
                    }
                }
            }
            Surface::Reference { is_mut, target, .. } => {
                let own = self.target(target)?;
                self.wrap(target, own);
                if self.is_lent(target, own)? {
                    return Err(only_a_parameter(surface));
                }
                match is_mut {
                    true => format!("core::ptr::from_mut({place}).cast::<u8>()"),
                    false => format!("core::ptr::from_ref({place}).cast_mut().cast::<u8>()"),
                }
            }
            Surface::Callback(callback) => {
                let table = self.external(callback)?;
                format!("{ty} {{ f0: (&raw mut {place}).cast(), f1: {table} }}")
            }
        })
    }

    /// Rust's value for one of MIR's.
    pub fn outgoing(&mut self, surface: &Surface, id: Id, value: &str) -> Result<String> {
        self.check(surface, id)?;
        let ty = self.ty(id)?;
        Ok(match surface {
            Surface::Unit | Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_) => {
                value.to_string()
            }
            Surface::Slice {
                is_mut, element, ..
            } => {
                let own = self.argument(id, 0)?;
                self.wrap(element, own);
                let end = if *is_mut { "_mut" } else { "" };
                let element = element.rust();
                let len = plant!(
                    "it.f1",
                    "slice-length" => "it.f1 + 1",
                    "stand-in-room" => "it.f1 - 1",
                );
                format!(
                    "{{ let it = {value}; core::slice::from_raw_parts{end}(it.f0.cast::<{element}>(), {len}) }}"
                )
            }
            Surface::Str { .. } => format!(
                "{{ let it = {value}.f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }}"
            ),
            Surface::Vec(element) => self.vec_outgoing(element, id, value)?,
            Surface::String => {
                let bytes = self.string_bytes(id)?;
                let element = Surface::Scalar("u8".into());
                let bytes = self.vec_outgoing(&element, bytes, &format!("{value}.f0"))?;
                format!("String::from_utf8_unchecked({bytes})")
            }
            Surface::Array { element, .. } => {
                let Type::Array(own, _) = *self.types.get(id) else {
                    return Err(format!("{} isn't an array", self.types.name(id)));
                };
                match self.outgoing(element, own, "it")? {
                    it if it == "it" => value.to_string(),
                    _ if self.is_transparent(element, own)? => {
                        format!("core::mem::transmute::<{ty}, _>({value})")
                    }
                    it => format!("{value}.map(|it| {it})"),
                }
            }
            Surface::Tuple(surfaces) => {
                let own = self.tuple(id)?.unwrap_or_default();
                let mut fields = Vec::new();
                for (index, (surface, own)) in surfaces.iter().zip(own).enumerate() {
                    let value = format!("all.f{}", plant!(index, "tuple-field" => index ^ 1));
                    fields.push(self.outgoing(surface, own, &value)?);
                }
                format!("{{ let all: {ty} = {value}; ({}) }}", fields.join(", "))
            }
            Surface::Option(inner) => {
                let own = self.argument(id, 0)?;
                let some = self.payload(inner, id, own, (1, 0))?;
                format!(
                    "{{ let it: {ty} = {value}; match rt::Enum::variant_of(&it) {{ 0 => None, _ => Some({some}) }} }}"
                )
            }
            Surface::Result(ok, err) => {
                let (own_ok, own_err) = (self.argument(id, 0)?, self.argument(id, 1)?);
                let ok = self.payload(ok, id, own_ok, (0, 0))?;
                let err = self.payload(err, id, own_err, (1, 0))?;
                format!(
                    "{{ let it: {ty} = {value}; match rt::Enum::variant_of(&it) {{ 0 => Ok({ok}), _ => Err({err}) }} }}"
                )
            }
            Surface::Named { name, .. } => {
                self.wrap(surface, id);
                if self.is_value(id) {
                    return Ok(format!("{name}__from_mir({value})"));
                }
                let value = match self.is_copy(id)? {
                    true => value.to_string(),
                    false => format!("core::cell::UnsafeCell::new({value})"),
                };
                format!("{name}({value}, core::marker::PhantomData)")
            }
            Surface::Reference { is_mut, target, .. } => {
                let own = self.target(target)?;
                self.wrap(target, own);
                let name = match &**target {
                    Surface::Named { name, .. } if !self.is_lent(target, own)? => name,
                    _ => return Err(only_a_parameter(surface)),
                };
                match is_mut {
                    true => format!("&mut *{value}.cast::<{name}>()"),
                    false => format!("&*{value}.cast::<{name}>()"),
                }
            }
            Surface::Callback(_) => return Err("a function can't give a callback".into()),
        })
    }

    /// Whether MIR has no use for the address of Rust's value, and needs one of its own.
    pub fn is_lent(&mut self, target: &Surface, own: Id) -> Result<bool> {
        Ok(match target {
            Surface::Named { .. } => self.is_value(own) && !self.is_exact(target, own)?,
            _ => true,
        })
    }

    /// The type that a reference leads to, which MIR doesn't say.
    pub fn target(&mut self, target: &Surface) -> Result<Id> {
        match target {
            Surface::Vec(element) => {
                let element = self.target(element)?;
                Ok(self.vec(element))
            }
            Surface::String => Ok(self.types.intern(Type::Named(STRING.into(), Vec::new()))),
            Surface::Scalar(name) => scalar(name).map(|it| self.types.intern(it)),
            Surface::Float(format) => Ok(self.types.intern(Type::Float(*format))),
            Surface::MaybeNan(format) => Ok(self.types.intern(Type::MaybeNan(*format))),
            Surface::Array { element, len } => {
                let element = self.target(element)?;
                Ok(self.types.intern(Type::Array(element, *len)))
            }
            Surface::Named {
                path: Some(path), ..
            } => Ok(self.types.intern(Type::Named(path.clone(), Vec::new()))),
            _ => Err(format!(
                "no translation for a reference to `{}` here",
                target.rust()
            )),
        }
    }

    /// The Rust type for one of MIR's that has no source, if MIR says all that there is to know of it.
    pub fn surface_of(&mut self, id: Id) -> Result<Surface> {
        let own = self.types.get(id).clone();
        if let Some(Scalar::Bool | Scalar::Number(_)) = Scalar::of(&own) {
            return Ok(Surface::Scalar(self.types.name(id)));
        }
        let refused =
            |emitter: &Self| Err(format!("no safe Rust type for {}", emitter.types.name(id)));
        Ok(match own {
            Type::Unit => Surface::Unit,
            Type::Array(element, len) => Surface::Array {
                element: Box::new(self.surface_of(element)?),
                len,
            },
            Type::Named(path, arguments) => match (path.as_str(), &arguments[..]) {
                (STRING, []) => Surface::String,
                (VEC, &[element, ..]) if id == self.vec(element) => {
                    Surface::Vec(Box::new(self.surface_of(element)?))
                }
                ("core::option::Option", &[inner]) => {
                    Surface::Option(Box::new(self.surface_of(inner)?))
                }
                ("core::result::Result", &[ok, err]) => Surface::Result(
                    Box::new(self.surface_of(ok)?),
                    Box::new(self.surface_of(err)?),
                ),
                (_, []) if let Some(shape) = self.interface.types.get(&path) => {
                    if let Some(it) = shape.lifetimes.first() {
                        return Err(format!("no name here for the lifetime `{it}` of {path}"));
                    }
                    Surface::Named {
                        name: path.rsplit("::").next().unwrap_or(&path).to_string(),
                        lifetimes: Vec::new(),
                        is_self: false,
                        path: Some(path),
                    }
                }
                _ => match self.tuple(id)? {
                    Some(fields) if fields.len() > 1 => {
                        let fields: Result<_> =
                            fields.into_iter().map(|it| self.surface_of(it)).collect();
                        Surface::Tuple(fields?)
                    }
                    _ => return refused(self),
                },
            },
            _ => return refused(self),
        })
    }

    /// Whether a public type of the crate is `Copy`. If it isn't, its wrapper drops it.
    pub fn is_copy(&self, id: Id) -> Result<bool> {
        let shape = match self.types.get(id) {
            Type::Named(path, _) => self.interface.types.get(path),
            _ => None,
        };
        let shape = shape.ok_or_else(|| format!("{} isn't the crate's", self.types.name(id)))?;
        Ok(shape.derives.iter().any(|it| it == "Copy"))
    }

    /// The field of this type, by its variant and its number, of the enum `it`.
    pub fn payload(
        &mut self,
        surface: &Surface,
        id: Id,
        own: Id,
        (variant, field): (usize, usize),
    ) -> Result<String> {
        let ty = self.ty(own)?;
        let [narrow, wide] = self.layouts(id)?;
        let at = plant!(field, "enum-field" => 0);
        let offset = number(narrow.offsets[variant][at], wide.offsets[variant][at]);
        self.outgoing(
            surface,
            own,
            &format!("rt::field::<_, {ty}>(&it, {variant}, {offset})"),
        )
    }

    /// Whether dropping it does anything, for a type that Rust has just as MIR does.
    pub fn has_drop(&self, surface: &Surface, id: Id) -> Result<bool> {
        match (surface, self.types.get(id)) {
            (Surface::Array { element, .. }, &Type::Array(own, _)) => self.has_drop(element, own),
            (Surface::Named { .. }, _) => Ok(!self.is_copy(id)?),
            _ => Ok(false),
        }
    }

    fn argument(&self, id: Id, index: usize) -> Result<Id> {
        match self.types.get(id) {
            Type::Named(_, arguments) => arguments.get(index).copied(),
            _ => None,
        }
        .ok_or_else(|| format!("{} has no such argument", self.types.name(id)))
    }

    fn only_field(&mut self, id: Id) -> Result<Id> {
        let Type::Named(path, arguments) = self.types.get(id).clone() else {
            return Err(format!("{} has no fields", self.types.name(id)));
        };
        match self.types.variants(&path, &arguments)?.as_slice() {
            [fields] if fields.len() == 1 => Ok(fields[0]),
            _ => Err(format!("{path} doesn't have one field")),
        }
    }

    pub fn wrap(&mut self, surface: &Surface, id: Id) {
        if let (Surface::Array { element, .. }, &Type::Array(own, _)) =
            (surface, self.types.get(id))
        {
            return self.wrap(element, own);
        }
        let Surface::Named { name, .. } = surface else {
            return;
        };
        if !self.wrapped.iter().any(|it| it.id == id) {
            self.wrapped.push(Wrapped {
                name: name.clone(),
                id,
            });
        }
    }
}

/// MIR's type for a number or `bool`.
fn scalar(name: &str) -> Result<Type> {
    Ok(match name {
        "bool" => Type::Bool,
        "usize" => Type::Usize,
        "isize" => Type::Isize,
        "u8" => Type::Int(Int::U8),
        "u16" => Type::Int(Int::U16),
        "u32" => Type::Int(Int::U32),
        "u64" => Type::Int(Int::U64),
        "u128" => Type::Int(Int::U128),
        "i8" => Type::Int(Int::I8),
        "i16" => Type::Int(Int::I16),
        "i32" => Type::Int(Int::I32),
        "i64" => Type::Int(Int::I64),
        "i128" => Type::Int(Int::I128),
        _ => return Err(format!("`{name}` isn't a number")),
    })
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
