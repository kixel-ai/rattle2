//! What a crate's public items ask of a caller, as a [package](crate::pkg) has it. MIR has none of this.

use crate::syntax::Format;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};

/// The library's `Vec`, as MIR names it.
pub const VEC: &str = "alloc::vec::Vec";
/// A `Vec<u8>` that Rattle proved is UTF-8.
pub const STRING: &str = "std::string::String";
pub const OPTION: &str = "core::option::Option";
pub const RESULT: &str = "core::result::Result";
/// An integer that isn't zero.
pub const NON_ZERO: &str = "core::num::nonzero::NonZero";
/// `start..end`.
pub const RANGE: &str = "core::ops::range::Range";
/// `&[T]`, `&mut [T]` and `&str`.
pub const SLICE: &str = "core::slice::RefSlice";
pub const MUT_SLICE: &str = "core::slice::MutSlice";
pub const STR: &str = "core::str::RefStr";
/// `&dyn` and `&mut dyn`.
pub const DYN: &str = "core::object::RefDyn";
pub const MUT_DYN: &str = "core::object::MutDyn";
/// The allocator that a `Vec` or a `Box` has if its source names none.
const GLOBAL: &str = "alloc::alloc::Global";

/// A type as the compiler resolved it, so no alias is left in it. [`Surface::read`](crate::surface::Surface::read) says which of
/// them can cross a boundary.
///
/// A lifetime is `'static`, or has the name that the item declares. One that the source leaves out is `'_` and a number, and one
/// that a closure takes any of is `'^` and two. In one item, the same text always means the same one.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Type {
    Unit,
    Never,
    /// A `bool`, a `char` or an integer.
    Scalar(String),
    /// It can be any NaN, as Rust's can.
    Float(Format),
    /// Rattle's own code doesn't see which NaN it is.
    MaybeNan(Format),
    Reference {
        access: Access,
        lifetime: String,
        target: Box<Type>,
    },
    Pointer {
        is_mutable: bool,
        target: Box<Type>,
    },
    /// The element, and a [`Type::Number`] or a parameter.
    Array(Box<Type>, Box<Type>),
    MaybeUninit(Box<Type>),
    Tuple(Vec<Type>),
    /// The argument for a `const` parameter.
    Number(u64),
    /// A type of some crate. `&[T]`, `&str` and `&dyn` are such types of Rattle's library.
    Named {
        arguments: Vec<Type>,
        lifetimes: Vec<String>,
        path: String,
    },
    Dyn(Vec<Bound>),
    /// A parameter of the item, by its name.
    Parameter(String),
    /// What `mirtext` has no more than a word for.
    Other(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    Shared,
    Unique,
    Pinned,
    Owning,
    OwningPinned,
}

/// A trait, as a `dyn` has it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    pub arguments: Vec<Type>,
    /// Its associated types, by their number in the trait.
    pub bindings: Vec<(usize, Type)>,
    #[serde(rename = "trait")]
    pub path: String,
}

/// The type whose `impl` a method is in, and that impl's lifetimes.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    pub lifetimes: Vec<String>,
    #[serde(rename = "type")]
    pub ty: Type,
}

/// A function's parameter that isn't its receiver.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    /// `_` if the source gives it none.
    pub name: String,
    #[serde(rename = "type")]
    pub ty: Type,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    /// The keywords of its contract, and `where`.
    pub clauses: Vec<String>,
    pub docs: Vec<String>,
    /// Parameters for types, numbers and levels.
    pub generics: Vec<String>,
    /// Rattle proved that each call of it ends, whatever it gets.
    pub is_total: bool,
    pub is_unsafe: bool,
    pub lifetimes: Vec<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub owner: Option<Owner>,
    pub parameters: Vec<Parameter>,
    /// Such as the type of `&mut self`.
    #[serde(deserialize_with = "Option::deserialize")]
    pub receiver: Option<Type>,
    pub result: Type,
    /// Declaration lines for imports and contract-bearing functions, without the body.
    pub source: Vec<String>,
}

/// How the source writes a variant's fields.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    Unit,
    Tuple,
    Named,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub docs: Vec<String>,
    pub fields: Vec<Field>,
    pub form: Form,
    /// Its ghost fields, each of which is an invariant.
    pub ghosts: Vec<String>,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub docs: Vec<String>,
    /// An enum's fields are as public as it is, whatever this says.
    pub is_public: bool,
    pub name: String,
    /// The compiler tells no other crate of a private field, so its type is from MIR: a reference there is a [`Type::Other`], and
    /// no lifetime is left.
    #[serde(rename = "type")]
    pub ty: Type,
}

impl Display for Variance {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Variance::Covariant => "covariant",
            Variance::Contravariant => "contravariant",
            Variance::Invariant => "invariant",
        })
    }
}

/// How a type may be used for the same one with another lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Variance {
    /// With a shorter one.
    Covariant,
    /// With a longer one.
    Contravariant,
    /// With no other. A lifetime that no field has is this too, and one of a type that may have a function pointer.
    Invariant,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub derives: Vec<String>,
    pub docs: Vec<String>,
    /// The function that drops a value and all that it holds.
    #[serde(deserialize_with = "Option::deserialize")]
    pub drop: Option<String>,
    /// Whether `Drop` came from `#[derive(Drop)]` rather than a written impl.
    pub is_derived_drop: bool,
    /// The public fields that its invariant mentions.
    pub exposed: Vec<String>,
    /// A struct's, in the order that MIR has: the public ones come first.
    pub fields: Vec<Field>,
    /// C layout order, including private fields. MIR numbers public fields first.
    pub c_order: Vec<String>,
    pub generics: Vec<String>,
    /// A struct's ghost fields, each of which is an invariant.
    pub ghosts: Vec<String>,
    /// The crate says itself what the type's values are.
    pub has_owns: bool,
    /// Of `Clone`, `Debug`, `PartialEq`, `Eq` and `Hash`, those that it has, derived or not.
    pub implements: Vec<String>,
    /// The type carries `#[non_exhaustive]` in its defining crate.
    pub is_non_exhaustive: bool,
    /// Rattle's compiler found that it is `Send` and `Sync`, whatever its lifetimes.
    pub is_send: bool,
    pub is_sync: bool,
    pub lifetimes: Vec<String>,
    /// How each of its lifetimes may vary.
    pub variances: Vec<Variance>,
    /// What its `repr` says, such as `C` or `u8`. Without one, C can't know its layout.
    pub reprs: Vec<String>,
    /// `None` for a struct.
    #[serde(deserialize_with = "Option::deserialize")]
    pub variants: Option<Vec<Variant>>,
}

impl Shape {
    /// Whether the crate writes this trait's `impl` itself, which may do something else than a derived one.
    pub fn has_own(&self, name: &str) -> bool {
        let is_it = |it: &String| it == name;
        self.implements.iter().any(is_it) && !self.derives.iter().any(is_it)
    }

    /// Whether only its crate makes one, and looks into it. An enum's fields are never private.
    pub fn has_private(&self) -> bool {
        self.fields.iter().any(|it| !it.is_public)
    }

    /// Whether nothing drops a value that its owner forgets.
    pub fn is_linear(&self) -> bool {
        let mut derives = self.derives.iter();
        self.drop.is_none() && !derives.any(|it| it == "Copy" || it == "Drop")
    }
}

/// An `impl` of `From` or `TryFrom`, which is how safe Rust makes a type with an invariant, and reads it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Impl {
    pub arguments: Vec<Type>,
    /// It has a parameter that isn't a plain lifetime, or a bound of one.
    pub is_bounded: bool,
    /// The exact MIR function implementing `from` or `try_from`.
    pub method_path: String,
    pub module: String,
    #[serde(rename = "trait")]
    pub trait_name: String,
    /// `TryFrom::Error`, when this is a fallible conversion.
    #[serde(deserialize_with = "Option::deserialize")]
    pub error: Option<Type>,
    #[serde(rename = "type")]
    pub ty: Type,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    /// By its own mark or its crate's, of which `source` only has the first.
    pub is_total: bool,
    /// Its lines, without the body.
    pub source: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub functions: BTreeMap<String, Signature>,
    /// The public functions of the crates it uses that its exports, conversions and destructors reach, exported or not. What only a type
    /// of the interface leads to is in its MIR and not here. A Rust function can stand in for one, and has to
    /// do what this says. One that isn't here, such as a trait's method or what a macro makes, has no declaration that could be compared.
    pub declared: BTreeMap<String, Declaration>,
    /// The compiler's names in MIR of `Drop` and the closures' traits.
    pub drop_trait: String,
    pub fn_trait: String,
    pub fn_mut_trait: String,
    /// Layout-sensitive constructs by crate, including uses folded before MIR.
    pub needs_64bit: Vec<String>,
    pub impls: Vec<Impl>,
    /// The functions that one of our crates only declares, in an `unsafe extern "Rattle"`. Whoever defines one is a stranger to that
    /// crate, whose proof takes the contract as given. MIR has the definition, by the path that [`declared`] gives.
    pub imports: BTreeMap<String, Signature>,
    pub name: String,
    /// What the crate's `targets` attribute names. A package has it beside the interface.
    #[serde(skip)]
    pub targets: BTreeMap<String, Vec<String>>,
    pub types: BTreeMap<String, Shape>,
}

/// The path that MIR has for a function which some crate only declares: `raw::extern-call` for `raw::call`.
pub fn declared(path: &str) -> String {
    match path.rsplit_once("::") {
        Some((module, name)) => format!("{module}::extern-{name}"),
        None => format!("extern-{path}"),
    }
}

/// Whether the source leaves this lifetime out, or writes `'_`.
pub fn is_elided(lifetime: &str) -> bool {
    let number = lifetime.strip_prefix("'_");
    number.is_some_and(|it| it.bytes().all(|it| it.is_ascii_digit()))
}

/// The last name of a path.
fn last(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

impl Signature {
    /// Fails if Rust would take a lifetime that the result leaves out for another than Rattle did, as it can if an alias or
    /// `Self` has it.
    pub fn check_elided(&self) -> Result<(), String> {
        Self::check_lifetimes(
            self.receiver.as_ref(),
            self.parameters.iter().map(|it| &it.ty),
            &self.result,
            self.owner.as_ref(),
        )
    }

    /// A conversion's method is identified by its impl. It is not an exported free function.
    pub fn check_conversion(
        argument: &Type,
        result: &Type,
        error: Option<&Type>,
    ) -> Result<(), String> {
        for ty in [result].into_iter().chain(error) {
            Self::check_lifetimes(None, [argument], ty, None)?;
        }
        Ok(())
    }

    fn check_lifetimes<'a>(
        receiver: Option<&'a Type>,
        parameters: impl IntoIterator<Item = &'a Type>,
        result: &Type,
        owner: Option<&Owner>,
    ) -> Result<(), String> {
        let all: Vec<_> = receiver
            .into_iter()
            .chain(parameters)
            .flat_map(Type::lifetimes)
            .filter(|it| !it.starts_with("'^"))
            .collect();
        let of_rust = match (receiver, &all[..]) {
            (Some(Type::Reference { lifetime, .. }), _) => Some(lifetime.as_str()),
            (_, [only]) => Some(*only),
            _ => None,
        };
        let mut left = vec![result];
        while let Some(it) = left.pop() {
            if owner.is_some_and(|own| own.ty == *it) {
                continue;
            }
            let own = match it {
                Type::Reference { lifetime, .. } => std::slice::from_ref(lifetime),
                Type::Named { lifetimes, .. } => lifetimes,
                _ => &[],
            };
            if own
                .iter()
                .any(|it| is_elided(it) && of_rust != Some(it.as_str()))
            {
                return Err(format!(
                    "its result `{}` has a lifetime without a name, which Rust would take for another. Give it one",
                    result
                ));
            }
            left.extend(it.parts());
        }
        Ok(())
    }
}

impl Type {
    /// The types that it names, in the order of its text.
    pub fn parts(&self) -> Vec<&Type> {
        match self {
            Type::Reference { target: it, .. }
            | Type::Pointer { target: it, .. }
            | Type::MaybeUninit(it) => vec![it],
            Type::Array(element, len) => vec![element, len],
            Type::Tuple(all) | Type::Named { arguments: all, .. } => all.iter().collect(),
            Type::Dyn(bounds) => bounds.iter().flat_map(Bound::parts).collect(),
            Type::Unit
            | Type::Never
            | Type::Scalar(_)
            | Type::Float(_)
            | Type::MaybeNan(_)
            | Type::Number(_)
            | Type::Parameter(_)
            | Type::Other(_) => Vec::new(),
        }
    }

    /// Whether this or a part of it is so.
    pub fn any(&self, test: &impl Fn(&Type) -> bool) -> bool {
        test(self) || self.parts().into_iter().any(|it| it.any(test))
    }

    /// The path of a type that is no reference or parameter.
    pub fn path(&self) -> Option<&str> {
        match self {
            Type::Named { path, .. } => Some(path),
            _ => None,
        }
    }

    /// The arguments but for the allocator that each `Vec` has.
    pub(crate) fn own_arguments(arguments: &[Type]) -> &[Type] {
        match arguments {
            [own @ .., Type::Named { path, .. }] if path == GLOBAL => own,
            _ => arguments,
        }
    }

    /// Each lifetime in it, in the order of its text.
    pub fn lifetimes(&self) -> Vec<&str> {
        let own: Vec<&String> = match self {
            Type::Reference { lifetime, .. } => vec![lifetime],
            Type::Named { lifetimes, .. } => lifetimes.iter().collect(),
            _ => Vec::new(),
        };
        let own = own.into_iter().map(String::as_str);
        let parts = self.parts().into_iter();
        own.chain(parts.flat_map(Type::lifetimes)).collect()
    }
}

/// How Rattle's source would write it, for messages.
impl Display for Type {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        let is_named = |it: &&String| !is_elided(it) && !it.starts_with("'^");
        match self {
            Type::Unit => to.write_str("()"),
            Type::Never => to.write_str("!"),
            Type::Scalar(it) | Type::Parameter(it) | Type::Other(it) => to.write_str(it),
            Type::Float(it) => to.write_str(it.rust()),
            Type::MaybeNan(it) => write!(to, "MaybeNan<{}>", it.rust()),
            Type::Reference {
                access,
                lifetime,
                target,
            } => {
                to.write_str("&")?;
                if let Some(it) = Some(lifetime).filter(is_named) {
                    write!(to, "{it} ")?;
                }
                let access = match access {
                    Access::Shared => "",
                    Access::Unique => "mut ",
                    Access::Pinned => "pin mut ",
                    Access::Owning => "own ",
                    Access::OwningPinned => "pin own ",
                };
                write!(to, "{access}{target}")
            }
            Type::Pointer { is_mutable, target } => {
                let access = if *is_mutable { "mut" } else { "const" };
                write!(to, "*{access} {target}")
            }
            Type::Array(element, len) => write!(to, "[{element}; {len}]"),
            Type::MaybeUninit(it) => write!(to, "MaybeUninit<{it}>"),
            Type::Tuple(all) => match &all[..] {
                [it] => write!(to, "({it},)"),
                _ => write!(to, "({})", joined(all)),
            },
            Type::Number(it) => write!(to, "{it}"),
            Type::Named {
                arguments,
                lifetimes,
                path,
            } => {
                let access = match path.as_str() {
                    SLICE | STR | DYN => Some("&"),
                    MUT_SLICE | MUT_DYN => Some("&mut "),
                    _ => None,
                };
                let lifetimes = lifetimes.iter().filter(is_named);
                let arguments = Type::own_arguments(arguments);
                let Some(access) = access else {
                    let own = lifetimes.map(|it| it.to_string());
                    let own = own.chain(arguments.iter().map(|it| it.to_string()));
                    let own: Vec<String> = own.collect();
                    to.write_str(last(path))?;
                    return match own[..] {
                        [] => Ok(()),
                        _ => write!(to, "<{}>", own.join(", ")),
                    };
                };
                let lifetime: Option<&String> = lifetimes.into_iter().next();
                let (start, end) = access.split_at(1);
                to.write_str(start)?;
                if let Some(it) = lifetime {
                    write!(to, "{it} ")?;
                }
                to.write_str(end)?;
                match (path.as_str(), arguments) {
                    (STR, _) => to.write_str("str"),
                    (SLICE | MUT_SLICE, [it]) => write!(to, "[{it}]"),
                    (_, [it]) => write!(to, "({it})"),
                    _ => write!(to, "{}", last(path)),
                }
            }
            Type::Dyn(bounds) => {
                let bounds: Vec<String> = bounds.iter().map(|it| it.to_string()).collect();
                write!(to, "dyn {}", bounds.join(" + "))
            }
        }
    }
}

impl Display for Bound {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        let name = last(&self.path);
        match (self.closure(), &self.bindings[..]) {
            (Some(takes), []) => write!(to, "{name}({})", joined(takes)),
            (Some(takes), [(_, Type::Unit)]) => write!(to, "{name}({})", joined(takes)),
            (Some(takes), [(_, gives)]) => write!(to, "{name}({}) -> {gives}", joined(takes)),
            _ if self.arguments.is_empty() => to.write_str(name),
            _ => write!(to, "{name}<{}>", joined(&self.arguments)),
        }
    }
}

impl Bound {
    fn parts(&self) -> impl Iterator<Item = &Type> {
        let given = self.bindings.iter().map(|it| &it.1);
        self.arguments.iter().chain(given)
    }

    /// What it takes, if it is the trait of a closure.
    pub fn closure(&self) -> Option<&[Type]> {
        let is_closure = matches!(
            self.path.as_str(),
            "core::ops::Fn" | "core::ops::FnMut" | "core::ops::FnOnce"
        );
        match self.arguments.last() {
            Some(Type::Tuple(all)) if is_closure => Some(all),
            Some(Type::Unit) if is_closure => Some(&[]),
            _ => None,
        }
    }
}

fn joined(all: &[Type]) -> String {
    let all: Vec<String> = all.iter().map(|it| it.to_string()).collect();
    all.join(", ")
}

/// Prefix of a layout requirement that only applies when eight-byte scalars have four-byte alignment.
pub const NARROW4: &str = "Narrow4: ";

impl Interface {
    /// A diagnostic for the first requirement this target violates. Unknown requirements
    /// are conservatively treated as applying to every narrow target.
    pub fn width_error(&self, abi: crate::layout::Abi) -> Option<&str> {
        use crate::layout::Abi;
        match abi {
            Abi::Wide => None,
            Abi::Narrow4 => self.needs_64bit.first(),
            Abi::Narrow8 => self.needs_64bit.iter().find(|it| !it.starts_with(NARROW4)),
        }
        .map(String::as_str)
    }
}
