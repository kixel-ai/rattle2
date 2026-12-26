//! What safe Rust can call of a library, for a translator to another language that goes through it. The emitter notes each item
//! as it writes that, so this has no rule of its own on what crosses.

use crate::emit::Emitter;
use crate::interface::Interface;
use crate::types::{Id, Type};
use rattle_ir::surface::Surface;
use std::rc::Rc;

pub use crate::interface::Form;
pub use crate::surface::{Kind, Part, Traits, Value};

type Result<T> = std::result::Result<T, String>;

/// All of a library's `pub` items, in the order that it has them. No two of one module have one name.
#[derive(Default)]
pub struct Api {
    pub functions: Vec<Function>,
    pub types: Vec<Named>,
    pub conversions: Vec<Conversion>,
}

pub struct Function {
    /// In MIR.
    pub path: String,
    /// That of the library which has it, unless a crate is alone.
    pub module: Option<String>,
    pub name: String,
    pub docs: Vec<String>,
    pub owner: Option<Surface>,
    /// Its `self`, `&self` or `&mut self`.
    pub receiver: Option<Surface>,
    pub parameters: Vec<(String, Surface)>,
    pub result: Surface,
    /// Rattle proved that each call of it ends, whatever it gets.
    pub is_total: bool,
}

pub struct Named {
    /// In MIR.
    pub path: String,
    pub module: Option<String>,
    pub name: String,
    pub docs: Vec<String>,
    /// For each variant of an enum.
    pub variant_docs: Vec<Vec<String>>,
    pub lifetimes: Vec<String>,
    pub kind: Rc<Kind>,
    pub is_enum: bool,
    /// What `as` gives of each variant of an enum without fields.
    pub numbers: Vec<i64>,
    pub is_copy: bool,
    pub is_send: bool,
    pub is_sync: bool,
    /// Whether Rattle derives `PartialEq` and `Eq` for it. Rust's type then has both.
    pub is_eq: bool,
    /// Whether Rust's type has a `Hash` too, which agrees with them. It has none if the crate, or that of a part, writes its own.
    pub is_hash: bool,
    /// For a `Copy` type, the larger size and the larger alignment of those that it has for 32 and 64 bits.
    pub room: Option<(u64, u64)>,
}

/// An impl of `From`, or of `TryFrom`, which has an error.
pub struct Conversion {
    pub from: Surface,
    pub to: Surface,
    pub error: Option<Surface>,
}

impl Emitter<'_, '_> {
    pub fn describe(&mut self, name: &str, path: &str, id: Id) -> Result<Named> {
        let interface: &Interface = self.interface;
        let shape = &interface.types[path];
        let is_copy = self.is_copy(id)?;
        let variants = shape.variants.as_deref().unwrap_or_default();
        Ok(Named {
            path: path.to_string(),
            module: self.modules.name(),
            name: name.to_string(),
            docs: shape.docs.clone(),
            variant_docs: variants.iter().map(|it| it.docs.clone()).collect(),
            lifetimes: shape.lifetimes.clone(),
            kind: self.kind(id)?,
            is_enum: shape.variants.is_some(),
            numbers: self.types.program.definitions[path]
                .repr
                .discriminants
                .clone(),
            is_copy,
            is_send: shape.is_send,
            is_sync: shape.is_sync,
            is_eq: self.is_eq(id)?,
            is_hash: self.is_hash(id)?,
            room: match is_copy {
                true => {
                    let [one, other] = self.layouts(id)?;
                    Some((one.size.max(other.size), one.align.max(other.align)))
                }
                false => None,
            },
        })
    }

    /// Whether Rattle derives `==` for a type of the crate, and Rust's compares the same. One that the crate writes itself, or
    /// that a float has a part in, isn't.
    pub fn is_eq(&mut self, id: Id) -> Result<bool> {
        let path = self.path_of(id)?;
        let derives = &self.interface.types[&path].derives;
        let is_derived =
            ["PartialEq", "Eq"].map(|it| derives.iter().any(|own| own == it)) == [true; 2];
        Ok(is_derived
            && match &*self.kind(id)? {
                Kind::Value(it) => it.traits.partial_eq && it.traits.eq,
                Kind::Opaque(_) => self.is_copy(id)? && self.numbers(id, "")?.is_some(),
            })
    }

    /// Whether Rust's type can have a hash of what its `==` compares. The crate's own may be another one, which nothing here
    /// translates.
    pub fn is_hash(&mut self, id: Id) -> Result<bool> {
        if !self.is_eq(id)? {
            return Ok(false);
        }
        Ok(match &*self.kind(id)? {
            Kind::Value(it) => it.traits.hash,
            Kind::Opaque(_) => self.has_no_own_hash(id)?,
        })
    }

    /// Whether no crate writes the hash of this type of numbers, nor of a part of it.
    fn has_no_own_hash(&mut self, id: Id) -> Result<bool> {
        let parts = match self.types.get(id).clone() {
            Type::Array(element, _) => vec![element],
            Type::Named(path, arguments) => {
                let shape = self.interface.types.get(&path);
                if shape.is_some_and(|it| it.has_own("Hash")) {
                    return Ok(false);
                }
                self.types.variants(&path, &arguments)?.concat()
            }
            _ => return Ok(true),
        };
        for it in parts {
            if !self.has_no_own_hash(it)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Each number of an opaque value, from the place that has it, if it has nothing else. A comparison of these reads no
    /// padding.
    pub fn numbers(&mut self, id: Id, place: &str) -> Result<Option<Vec<String>>> {
        let (path, arguments) = match self.types.get(id).clone() {
            Type::Bool | Type::Int(_) | Type::Usize | Type::Isize => {
                return Ok(Some(vec![place.to_string()]));
            }
            Type::Array(element, _) => {
                let is_number =
                    !matches!(self.types.get(element), Type::Named(..) | Type::Array(..));
                let own = self.numbers(element, "")?;
                return Ok(own.filter(|_| is_number).map(|_| vec![place.to_string()]));
            }
            Type::Named(path, arguments) => (path, arguments),
            _ => return Ok(None),
        };
        let interface: &Interface = self.interface;
        // A comparison of its own could find two equal that differ here.
        let is_derived =
            |it: &crate::interface::Shape| it.derives.iter().any(|it| it == "PartialEq");
        if !interface.types.get(&path).is_some_and(is_derived) || !self.is_struct(id)? {
            return Ok(None);
        }
        let mut all = Vec::new();
        for (at, own) in self
            .types
            .variants(&path, &arguments)?
            .concat()
            .into_iter()
            .enumerate()
        {
            match self.numbers(own, &format!("{place}.f{at}"))? {
                Some(it) => all.extend(it),
                None => return Ok(None),
            }
        }
        Ok(Some(all))
    }
}
