//! What safe Rust can call of a library, for a translator to another language that goes through it. The emitter notes each item
//! as it writes that, so this has no rule of its own on what crosses.

use crate::emit::{self, Emitter, Goal, Request};
use crate::interface::Interface;
use crate::layout::Width;
use crate::parse;
use crate::types::{Id, Type, Types};
use rattle_ir::surface::Surface;
use std::collections::BTreeMap;
use std::rc::Rc;

pub use crate::interface::Form;
pub use crate::surface::{Kind, Part, Traits, Value};

type Result<T> = std::result::Result<T, String>;

/// All of a library's `pub` items, in the order that it has them. No two have one name.
#[derive(Default)]
pub struct Api {
    pub functions: Vec<Function>,
    pub types: Vec<Named>,
    pub conversions: Vec<Conversion>,
}

pub struct Function {
    /// In MIR.
    pub path: String,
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
    /// Its size and alignment, if they are the same for 32 and 64 bits and no byte of a value is padding.
    pub dense: Option<(u64, u64)>,
}

/// An impl of `From`, or of `TryFrom`, which has an error.
pub struct Conversion {
    pub from: Surface,
    pub to: Surface,
    pub error: Option<Surface>,
}

/// The API of the Rust that `mir2rs` makes of a crate, of which safe Rust can call these exports.
pub fn api(
    interface: &Interface,
    mir: &str,
    exports: &[String],
    stand_ins: &BTreeMap<String, String>,
) -> Result<Api> {
    let program = parse::parse(mir)?;
    let output = emit::emit(
        &mut Types::new(&program),
        &Request {
            interface,
            stand_ins,
            exports,
            entries: &[],
            goal: Goal::Speed,
            avx2: false,
        },
    )?;
    Ok(output.api)
}

impl Emitter<'_, '_> {
    pub fn describe(&mut self, name: &str, path: &str, id: Id) -> Result<Named> {
        let interface: &Interface = self.interface;
        let shape = &interface.types[path];
        let is_copy = self.is_copy(id)?;
        let variants = shape.variants.as_deref().unwrap_or_default();
        Ok(Named {
            path: path.to_string(),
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
            dense: if is_copy { self.dense(id)? } else { None },
        })
    }

    fn dense(&mut self, id: Id) -> Result<Option<(u64, u64)>> {
        let one = self.types.layout(id, Width::Bits32)?;
        let other = self.types.layout(id, Width::Bits64)?;
        let is_dense = (one.size, one.align) == (other.size, other.align) && self.is_dense(id)?;
        Ok(is_dense.then_some((one.size, one.align)))
    }

    /// Whether each byte of a value is a byte of one of its numbers.
    fn is_dense(&mut self, id: Id) -> Result<bool> {
        Ok(match self.types.get(id).clone() {
            Type::Unit | Type::Bool | Type::Int(_) | Type::Float(_) => true,
            Type::Array(element, _) => self.is_dense(element)?,
            Type::Named(path, arguments) => {
                let variants = self.types.variants(&path, &arguments)?;
                let [fields] = &variants[..] else {
                    // Its tag, if it has no more than that.
                    return Ok(variants.iter().all(Vec::is_empty));
                };
                let mut sum = 0;
                for &it in fields {
                    if !self.is_dense(it)? {
                        return Ok(false);
                    }
                    sum += self.types.layout(it, Width::Bits64)?.size;
                }
                sum == self.types.layout(id, Width::Bits64)?.size
            }
            _ => false,
        })
    }
}
