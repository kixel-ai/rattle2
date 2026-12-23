//! The types that cross between safe Rust and MIR, and how a value of each does.

use crate::emit::{Emitter, number};
use crate::interface::{Variant, Written};
use crate::ops::{Number, Scalar};
use crate::syntax::{Format, Int};
use crate::types::{Id, Type};

type Result<T> = std::result::Result<T, String>;

/// The one `Vec` that crosses, as MIR names it. Rust frees its block, so the allocator has to be the one that `rt` has.
const VEC: &str = "alloc::vec::Vec";
const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";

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
    /// `Vec<u8>`, whose block goes to the other side.
    Vec,
    /// `&mut Vec<u8>`. The two lay out a `Vec` in different ways, so MIR gets one of its own for the call.
    VecMut {
        lifetime: Option<String>,
    },
    Option(Box<Surface>),
    Result(Box<Surface>, Box<Surface>),
    /// A public type of the crate.
    Named {
        name: String,
        lifetimes: Vec<String>,
        /// The source says `Self`.
        is_self: bool,
        /// Where Rattle's compiler found it. MIR also has that, but not behind a reference.
        path: Option<String>,
    },
    /// A reference to a public type of the crate.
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
        // Nothing needs to know these, since a callback can't have a reference to one.
        if !matches!(surface, Surface::Callback(_)) {
            surface.find(&mut paths)?;
            if let Some(it) = paths.next() {
                return Err(format!("`{}` doesn't name {it}", written.text));
            }
        }
        Ok(surface)
    }

    fn find<'a>(&mut self, paths: &mut impl Iterator<Item = &'a String>) -> Result<()> {
        match self {
            Surface::Option(inner)
            | Surface::Reference { target: inner, .. }
            | Surface::Slice { element: inner, .. } => inner.find(paths),
            Surface::Result(ok, err) => {
                ok.find(paths)?;
                err.find(paths)
            }
            Surface::Vec | Surface::VecMut { .. } => match paths.next() {
                Some(it) if it == VEC => Ok(()),
                _ => Err("its `Vec` isn't the library's".into()),
            },
            Surface::Named { name, path, .. } => {
                let found = paths.next();
                if found.is_none_or(|it| it.rsplit("::").next() != Some(name)) {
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

    /// Whether it leads to a type of the crate, which MIR doesn't name, or to a `Vec`.
    pub fn has_reference(&self) -> bool {
        match self {
            Surface::Reference { .. } | Surface::VecMut { .. } => true,
            Surface::Option(inner) => inner.has_reference(),
            Surface::Result(ok, err) => ok.has_reference() || err.has_reference(),
            _ => false,
        }
    }

    /// Whether a callback can take or give it. The code that calls one has no name for the types of the crate.
    fn is_plain(&self) -> bool {
        match self {
            Surface::Unit
            | Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::Str { .. } => true,
            Surface::Slice { element: it, .. } | Surface::Option(it) => it.is_plain(),
            Surface::Result(ok, err) => ok.is_plain() && err.is_plain(),
            Surface::Vec
            | Surface::VecMut { .. }
            | Surface::Named { .. }
            | Surface::Reference { .. }
            | Surface::Callback(_) => false,
        }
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
            Surface::Vec => "Vec<u8>".into(),
            Surface::VecMut { lifetime: it } => format!("&{}mut Vec<u8>", lifetime(it)),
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
        } else if rest.starts_with("->") {
            2
        } else if "&<>()[],+".contains(first) {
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
                self.expect(")")
                    .map_err(|_| "it has a tuple or parentheses".to_string())?;
                Surface::Unit
            }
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
                if self.surface()? != Surface::Scalar("u8".into()) {
                    return Err("the only `Vec` that crosses is `Vec<u8>`".into());
                }
                self.expect(">")?;
                Surface::Vec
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
            self.expect("]")?;
            // Others would need a copy. `check` looks at a type of the crate.
            let (Surface::Scalar(_)
            | Surface::Float(_)
            | Surface::MaybeNan(_)
            | Surface::Named { .. }) = element
            else {
                return Err(
                    "a slice's elements have to be numbers, `bool` or a `Copy` struct".into(),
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
            Ok(target @ Surface::Named { .. }) => Ok(Surface::Reference {
                lifetime,
                is_mut,
                target: Box::new(target),
            }),
            Ok(Surface::Vec) if is_mut => Ok(Surface::VecMut { lifetime }),
            Ok(Surface::Vec) => Err("a `&Vec<u8>` should be a `&[u8]`".into()),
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
        if !parameters.iter().chain([&result]).all(Surface::is_plain) {
            return Err("no rule for a type of the crate or a `Vec` in a callback".into());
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

/// Rust lays out a `Vec` and an enum in its own way, so MIR can't have the address of one.
fn only_a_parameter(surface: &Surface) -> String {
    let way = match surface {
        Surface::VecMut { .. } => "be a function's own parameter",
        _ => "lead to a `Copy` enum, be a `&`, and be a function's own parameter",
    };
    format!(
        "no translation here for `{}`, which has to {way}",
        surface.rust()
    )
}

/// A public type of the crate, once something has used it.
pub struct Wrapped {
    pub name: String,
    pub id: Id,
}

impl Emitter<'_, '_> {
    /// Checks that MIR's type is this one, or names both.
    pub fn check(&mut self, surface: &Surface, id: Id) -> Result<()> {
        let is_same = match (surface, self.types.get(id).clone()) {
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
                    [own] if path == expected => {
                        self.check(element, own)?;
                        self.check_element(element, own)?;
                        true
                    }
                    _ => false,
                }
            }
            (Surface::Str { .. }, Type::Named(path, _)) => path == "core::str::RefStr",
            (Surface::Vec, Type::Named(..)) => id == self.vec(),
            (Surface::VecMut { .. }, Type::NonNull) => true,
            (Surface::Option(inner), Type::Named(path, arguments)) => match arguments[..] {
                [own] if path == "core::option::Option" => {
                    self.check(inner, own)?;
                    true
                }
                _ => false,
            },
            (Surface::Result(ok, err), Type::Named(path, arguments)) => match arguments[..] {
                [own_ok, own_err] if path == "core::result::Result" => {
                    self.check(ok, own_ok)?;
                    self.check(err, own_err)?;
                    true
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
        };
        if is_same {
            return Ok(());
        }
        Err(format!(
            "`{}` in the source is {} in its MIR",
            surface.rust(),
            self.types.name(id)
        ))
    }

    /// Rust's slice and MIR's have the same elements only if the wrapper is MIR's own type.
    fn check_element(&self, element: &Surface, id: Id) -> Result<()> {
        let Surface::Named { name, .. } = element else {
            return Ok(());
        };
        if self.variants_of(id).is_some() {
            return Err(format!(
                "a slice of the enum `{name}` would need a copy, as Rust lays it out in its own way"
            ));
        }
        if !self.is_copy(id)? {
            return Err(format!("the elements of a slice of `{name}` aren't `Copy`"));
        }
        Ok(())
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
            | Surface::Vec => false,
            Surface::Option(inner) => self.may_borrow(inner),
            Surface::Result(ok, err) => self.may_borrow(ok) || self.may_borrow(err),
            // The source may leave its lifetimes out.
            Surface::Named { path, .. } => {
                let shape = path.as_ref().and_then(|it| self.interface.types.get(it));
                shape.is_none_or(|it| !it.lifetimes.is_empty() || !it.generics.is_empty())
            }
            Surface::Slice { .. }
            | Surface::Str { .. }
            | Surface::VecMut { .. }
            | Surface::Reference { .. }
            | Surface::Callback(_) => true,
        }
    }

    /// `Vec<u8>` in MIR.
    pub fn vec(&mut self) -> Id {
        let byte = self.types.intern(Type::Int(Int::U8));
        let global = self.types.intern(Type::Named(GLOBAL.into(), Vec::new()));
        let witness = Type::Witness(GLOBAL_ALLOCATOR.into(), Vec::new());
        let witness = self.types.intern(witness);
        self.types
            .intern(Type::Named(VEC.into(), vec![byte, global, witness]))
    }

    /// MIR's types for a `Vec<u8>`, its header and its allocator. The pin fixes what the header's numbers are: the
    /// capacity, and then the length.
    fn vec_types(&mut self) -> Result<[String; 3]> {
        if !self.types.has_own_heap() {
            return Err("no translation for its `Vec`, as the crate has a `#[global_allocator]`, and Rust another".into());
        }
        let id = self.vec();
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

    /// MIR's `Vec<u8>` for one of Rust's, which this takes.
    pub fn vec_incoming(&mut self, value: &str) -> Result<String> {
        let [ty, header, global] = self.vec_types()?;
        Ok(format!(
            "{{ let (block, capacity, len) = rt::vec_parts({value}); \
             {ty} {{ f0: {header} {{ f0: block, f1: capacity, f2: len }}, f1: {global} {{}} }} }}"
        ))
    }

    /// Rust's `Vec<u8>` for one of MIR's.
    pub fn vec_outgoing(&mut self, value: &str) -> Result<String> {
        self.vec_types()?;
        Ok(format!(
            "{{ let it = {value}.f0; rt::vec_from(it.f0, it.f1, it.f2) }}"
        ))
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
                    Surface::Scalar(name) if name.ends_with("128") => {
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
            Surface::Vec => self.vec_incoming(place)?,
            Surface::VecMut { .. } => return Err(only_a_parameter(surface)),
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
                if self.variants_of(id).is_some() {
                    return Ok(format!("{name}__into_mir({place})"));
                }
                match self.is_copy(id)? {
                    true => format!("{place}.0"),
                    // MIR has the value now, and drops it.
                    false => {
                        format!("core::mem::ManuallyDrop::new({place}).0.get().read()")
                    }
                }
            }
            Surface::Reference { is_mut, target, .. } => {
                let own = self.target(target)?;
                self.wrap(target, own);
                if self.variants_of(own).is_some() {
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
                format!(
                    "{{ let it = {value}; core::slice::from_raw_parts{end}(it.f0.cast::<{element}>(), it.f1) }}"
                )
            }
            Surface::Str { .. } => format!(
                "{{ let it = {value}.f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }}"
            ),
            Surface::Vec => self.vec_outgoing(value)?,
            Surface::VecMut { .. } => return Err(only_a_parameter(surface)),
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
                if self.variants_of(id).is_some() {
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
                let Surface::Named { name, .. } = &**target else {
                    return Err("a reference has to lead to a type of the crate".into());
                };
                if self.variants_of(own).is_some() {
                    return Err(only_a_parameter(surface));
                }
                match is_mut {
                    true => format!("&mut *{value}.cast::<{name}>()"),
                    false => format!("&*{value}.cast::<{name}>()"),
                }
            }
            Surface::Callback(_) => return Err("a function can't give a callback".into()),
        })
    }

    /// The type that a reference leads to, which MIR doesn't say.
    pub fn target(&mut self, target: &Surface) -> Result<Id> {
        match target {
            Surface::Named {
                path: Some(path), ..
            } => Ok(self.types.intern(Type::Named(path.clone(), Vec::new()))),
            _ => Err(format!(
                "no translation for a reference to `{}` in a conversion",
                target.rust()
            )),
        }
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
        let offset = number(narrow.offsets[variant][field], wide.offsets[variant][field]);
        self.outgoing(
            surface,
            own,
            &format!("rt::field::<_, {ty}>(&it, {variant}, {offset})"),
        )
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
