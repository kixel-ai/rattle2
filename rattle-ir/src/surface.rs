//! The types of an [interface](crate::interface) that can cross to another language. Whether MIR has the same type there is for
//! its user to check.

pub use crate::interface::{STRING, VEC};
use crate::interface::{
    Access, Bound, DYN, MUT_DYN, MUT_SLICE, OPTION, RESULT, SLICE, STR, Type, is_elided,
};
use crate::syntax::Format;

type Result<T> = std::result::Result<T, String>;

const FN: &str = "core::ops::Fn";
const FN_MUT: &str = "core::ops::FnMut";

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
        /// It is the type of the `impl` that this is in, with the same lifetimes.
        is_self: bool,
        /// As MIR names it.
        path: String,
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
            "&{access}dyn {name}({}){result}",
            parameters.join(", ")
        )
    }
}

/// What Rust calls one of the crate's types, by its name and its path in MIR.
pub type Naming<'a> = &'a dyn Fn(&str, &str) -> String;

fn bare(name: &str, _: &str) -> String {
    name.to_string()
}

fn lifetime(it: &Option<String>) -> String {
    it.as_ref().map_or(String::new(), |it| format!("{it} "))
}

impl Surface {
    /// Reads a type of a signature or a field. `owner` is that of the `impl` that it is in, which it can call `Self`.
    pub fn read(ty: &Type, owner: Option<&Type>) -> Result<Surface> {
        let read = callback(ty).unwrap_or_else(|| surface(ty, owner));
        read.map_err(|error| format!("no safe Rust type for `{ty}`: {error}"))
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

    pub fn rust(&self) -> String {
        self.rust_with(&bare)
    }

    /// Its Rust where the crate's types have these names.
    pub fn rust_with(&self, named: Naming) -> String {
        match self {
            Surface::Unit => "()".into(),
            Surface::Scalar(name) => name.clone(),
            Surface::Float(format) | Surface::MaybeNan(format) => format.rust().into(),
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
                let name = named(name, path);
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

/// The crates of Rattle's library, of whose types only the ones with a rule here can cross.
const LIBRARY: [&str; 7] = ["access", "alloc", "core", "global", "heap", "os", "std"];

/// A lifetime by its name, if the source has one. What a closure takes any of needs none.
fn named(lifetime: &str) -> Result<Option<String>> {
    match lifetime {
        _ if is_elided(lifetime) || lifetime.starts_with("'^") => Ok(None),
        // `mirtext` has no more of it.
        "'?" => Err("a lifetime in it has no name".into()),
        _ => Ok(Some(lifetime.to_owned())),
    }
}

fn surface(ty: &Type, owner: Option<&Type>) -> Result<Surface> {
    let inner = |it: &Type| -> Result<_> { Ok(Box::new(surface(it, owner)?)) };
    Ok(match ty {
        Type::Unit => Surface::Unit,
        Type::Scalar(name) if name != "char" => Surface::Scalar(name.clone()),
        Type::Float(format) => Surface::Float(*format),
        Type::MaybeNan(format) => Surface::MaybeNan(*format),
        Type::Array(element, len) => match **len {
            Type::Number(len) => Surface::Array {
                element: inner(element)?,
                len,
            },
            _ => return Err(format!("no rule for the length `{len}`")),
        },
        Type::Tuple(all) if all.len() > 1 => {
            let fields = all.iter().map(|it| surface(it, owner));
            Surface::Tuple(fields.collect::<Result<_>>()?)
        }
        Type::Tuple(_) => return Err("it has a tuple of one".into()),
        Type::Reference {
            access: access @ (Access::Shared | Access::Unique),
            lifetime,
            target,
        } => {
            let is_mut = *access == Access::Unique;
            match (&**target, surface(target, owner)) {
                (Type::Array(..), _) => {
                    return Err("a reference to an array should be to a slice".into());
                }
                (_, Ok(Surface::Vec(it))) if !is_mut => {
                    let it = it.rust();
                    return Err(format!("a `&Vec<{it}>` should be a `&[{it}]`"));
                }
                (_, Ok(Surface::String)) if !is_mut => {
                    return Err("a `&String` should be a `&str`".into());
                }
                (_, Ok(to @ (Surface::Named { .. } | Surface::Vec(_) | Surface::String))) => {
                    Surface::Reference {
                        lifetime: named(lifetime)?,
                        is_mut,
                        target: Box::new(to),
                    }
                }
                (Type::Named { .. }, Err(error)) => return Err(error),
                _ => return Err("no rule for what its reference leads to".into()),
            }
        }
        Type::Named {
            arguments,
            lifetimes,
            path,
        } => {
            let arguments = Type::own_arguments(arguments);
            let first = || match &lifetimes[..] {
                [it] => named(it),
                // A private field's, whose type is MIR's.
                [] => Ok(None),
                _ => Err(format!("`{ty}` has no lifetime of its own")),
            };
            match (path.as_str(), arguments) {
                (VEC, [element]) => Surface::Vec(inner(element)?),
                (STRING, []) => Surface::String,
                (OPTION, [it]) => Surface::Option(inner(it)?),
                (RESULT, [ok, err]) => Surface::Result(inner(ok)?, inner(err)?),
                (STR, []) => Surface::Str { lifetime: first()? },
                (SLICE | MUT_SLICE, [element]) => {
                    let element = surface(element, owner)?;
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
                    Surface::Slice {
                        lifetime: first()?,
                        is_mut: path == MUT_SLICE,
                        element: Box::new(element),
                    }
                }
                (DYN | MUT_DYN, _) => return Err("a callback is inside another type".into()),
                _ => {
                    let of = path.split("::").next().unwrap_or_default();
                    if LIBRARY.contains(&of) || path.starts_with('#') {
                        return Err(format!(
                            "`{path}` isn't the name of a public type of the crate"
                        ));
                    }
                    if !arguments.is_empty() {
                        return Err("it has generic arguments".into());
                    }
                    let own = lifetimes.iter().map(|it| {
                        let own = named(it)?;
                        Ok(own.unwrap_or_else(|| "'_".to_owned()))
                    });
                    Surface::Named {
                        name: path.rsplit("::").next().unwrap_or_default().to_owned(),
                        lifetimes: own.collect::<Result<_>>()?,
                        is_self: owner == Some(ty),
                        path: path.clone(),
                    }
                }
            }
        }
        Type::Reference { .. }
        | Type::Never
        | Type::Scalar(_)
        | Type::Pointer { .. }
        | Type::MaybeUninit(_)
        | Type::Number(_)
        | Type::Dyn(_)
        | Type::Parameter(_)
        | Type::Other(_) => return Err(format!("no rule for its `{ty}`")),
    })
}

/// A `&dyn` or a `&mut dyn`, or `None` for anything else.
fn callback(ty: &Type) -> Option<Result<Surface>> {
    let Type::Named {
        arguments,
        lifetimes,
        path,
    } = ty
    else {
        return None;
    };
    let is_mut = match path.as_str() {
        DYN => false,
        MUT_DYN => true,
        _ => return None,
    };
    let ([Type::Dyn(bounds)], [lifetime]) = (&arguments[..], &lifetimes[..]) else {
        return Some(Err("it isn't one closure".into()));
    };
    let read = || {
        // Rust gives its closure for one call only, by the address of a local.
        if named(lifetime)?.is_some() {
            return Err("a callback with a named lifetime could be kept after the call".into());
        }
        let expected = if is_mut { FN_MUT } else { FN };
        let of = |it: &&Bound| it.path == expected;
        let (Some(closure), None) = (
            bounds.iter().find(of),
            bounds.iter().filter(of).nth(1),
        ) else {
            let name = expected.rsplit("::").next().unwrap_or_default();
            return Err(format!("it isn't an `{name}`"));
        };
        for it in bounds {
            match it.path.as_str() {
                "core::marker::Unconditional" | "core::ops::Drop" => {}
                path if path == expected => {}
                _ => return Err(format!("Rust's closure may not be `{it}`")),
            }
        }
        if !bounds.iter().any(|it| it.path == "core::marker::Unconditional") {
            return Err("the closure may have a `requires`, as it isn't `Unconditional`".into());
        }
        let (Some(takes), [(_, gives)]) = (closure.closure(), &closure.bindings[..]) else {
            return Err(format!("no rule for the closure `{closure}`"));
        };
        // Each has its own, as Rust gives it if none is written.
        check_closure_lifetimes(takes, gives)?;
        let plain = |it: &Type| surface(it, None);
        let parameters = takes.iter().map(plain).collect::<Result<Vec<_>>>()?;
        let result = plain(gives)?;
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
        Ok(Surface::Callback(Callback {
            is_mut,
            parameters,
            result: Box::new(result),
        }))
    };
    Some(read())
}

/// Rust's closure is for any lifetimes, and says nothing of which are the same but what Rust takes for granted: that the only
/// one that it takes is the one that it gives.
fn check_closure_lifetimes(takes: &[Type], gives: &Type) -> Result<()> {
    let own = |it: &Type| -> Vec<String> {
        let own = it.lifetimes().into_iter().map(str::to_owned);
        own.collect()
    };
    let taken: Vec<String> = takes.iter().flat_map(own).collect();
    let given = own(gives);
    if !taken.iter().chain(&given).all(|it| it.starts_with("'^")) {
        return Err("a callback's own types have a named lifetime".into());
    }
    let is_once = |it: &String| taken.iter().filter(|other| *other == it).count() == 1;
    let is_only = |it: &String| taken == [it.clone()];
    if !taken.iter().all(is_once) || !given.iter().all(is_only) {
        return Err("two of a callback's own types have one lifetime".into());
    }
    Ok(())
}

impl Callback {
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
