//! What each export takes and gives, for a test to call it with the values that a line of `mir/calls.txt` has.
//!
//! The output doesn't have this. It says where each field is, by the source's names, among the variables and the slots of a
//! value.

use crate::emit::Emitter;
use crate::form::{Form, Leaf, Part};
use crate::shell::Piece;
use rattle_ir::syntax::Format;
use rattle_ir::types::Result;
use rattle_lower::export::{ExportedField, ExportedTypeId, Structure};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// The exports of a module, and the types in them.
#[derive(Debug, Default, Serialize)]
pub struct Description {
    pub functions: Vec<Function>,
    pub types: Vec<Described>,
    /// The exports that drop a value at an address, by the numbers of the types.
    pub drops: BTreeMap<usize, String>,
}

#[derive(Debug, Serialize)]
pub struct Function {
    /// Its name in `mir/calls.txt`.
    pub call: String,
    pub export: String,
    /// The numbers of its parameters' types.
    pub parameters: Vec<usize>,
    /// What a caller has for the parts of each.
    pub takes: Vec<Vec<Piece>>,
    pub result: usize,
    pub gives: Vec<Piece>,
    /// Which parameters are a `&mut`.
    pub changes: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Described {
    pub is: Is,
    pub parts: Vec<Place>,
    pub slots: u64,
    /// The first part is the number of an enum's variant.
    pub has_tag: bool,
}

/// One of the variables that hold a value.
#[derive(Debug, Serialize)]
pub struct Place {
    /// Its first slot.
    pub slot: u64,
    pub holds: Holds,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Holds {
    Boolean,
    Number,
    Block,
    /// A block with a copy of this many slots.
    Copy(u64),
}

/// Numbers are those of other types.
#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Is {
    Unit,
    Boolean,
    Character,
    /// How many bits it has, and whether it has a sign.
    Integer(u32, bool),
    Single,
    Double,
    Text,
    String,
    Slice(usize),
    Vec(usize),
    Array(usize, u64),
    Reference(usize),
    /// A tuple is a struct whose fields have no names.
    Struct(Vec<Member>),
    /// `Option` and `Result` too.
    Enum(Vec<(String, Vec<Member>)>),
    /// Its fields are of no type that a signature can have.
    Hidden,
}

#[derive(Debug, Serialize)]
pub struct Member {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub of: usize,
    pub part: usize,
}

#[derive(Default)]
pub struct Describer<'t> {
    pub description: Description,
    known: HashMap<ExportedTypeId, usize>,
    /// The path of each destructor, and the numbers of its type, which is there again for each way to write it.
    pub drops: BTreeMap<&'t str, Vec<usize>>,
}

impl<'t> Describer<'t> {
    /// The number of a type, which it describes if nothing did.
    pub fn number(&mut self, emitter: &mut Emitter<'t>, of: ExportedTypeId) -> Result<usize> {
        if let Some(&it) = self.known.get(&of) {
            return Ok(it);
        }
        let number = self.description.types.len();
        self.known.insert(of, number);
        let own = emitter.unit.exports.ty(of);
        let form = emitter.form(own.ty)?;
        self.description.types.push(Described {
            is: Is::Hidden,
            parts: places(emitter, &form)?,
            slots: form.slots,
            has_tag: form.has_tag,
        });
        if let Some(it) = own.shape.and_then(|it| it.drop.as_deref()) {
            self.drops.entry(it).or_default().push(number);
        }
        let structure = own.structure.as_ref().map_err(Clone::clone)?;
        self.description.types[number].is = match structure {
            Structure::Unit => Is::Unit,
            Structure::Boolean => Is::Boolean,
            Structure::Character => Is::Character,
            &Structure::Integer { bits, is_signed } => Is::Integer(bits, is_signed),
            Structure::Float(Format::F32) | Structure::MaybeNan(Format::F32) => Is::Single,
            Structure::Float(Format::F64) | Structure::MaybeNan(Format::F64) => Is::Double,
            Structure::Text => Is::Text,
            Structure::String => Is::String,
            Structure::Slice(it) => Is::Slice(self.number(emitter, *it)?),
            Structure::Vec(it) => Is::Vec(self.number(emitter, *it)?),
            Structure::Array(it, count) => Is::Array(self.number(emitter, *it)?, *count),
            Structure::Reference(it) => Is::Reference(self.number(emitter, *it)?),
            Structure::Struct(fields) => Is::Struct(self.members(emitter, &form, 0, fields)?),
            Structure::Enum(variants) => {
                let mut all = Vec::new();
                for (at, it) in variants.iter().enumerate() {
                    let members = self.members(emitter, &form, at, &it.fields)?;
                    all.push((it.name.clone(), members));
                }
                Is::Enum(all)
            }
            Structure::Hidden => Is::Hidden,
        };
        Ok(number)
    }

    fn members(
        &mut self,
        emitter: &mut Emitter<'t>,
        form: &Form,
        variant: usize,
        fields: &[ExportedField],
    ) -> Result<Vec<Member>> {
        let own = form.fields.get(variant);
        let own = own.filter(|it| it.len() == fields.len());
        let own = own.ok_or("its MIR has other fields")?;
        let mut members = Vec::new();
        for (place, field) in own.iter().zip(fields) {
            members.push(Member {
                name: field.name.clone(),
                of: self.number(emitter, field.of)?,
                part: place.part,
            });
        }
        Ok(members)
    }
}

fn places(emitter: &mut Emitter, form: &Form) -> Result<Vec<Place>> {
    let mut places = Vec::new();
    for (part, &slot) in form.parts.iter().zip(&form.starts) {
        let holds = match *part {
            Part::Leaf(Leaf::Bool) => Holds::Boolean,
            Part::Leaf(_) | Part::Index => Holds::Number,
            Part::Block(_) => Holds::Block,
            Part::Array(element, count, _) => Holds::Copy(emitter.form(element)?.slots * count),
        };
        places.push(Place { slot, holds });
    }
    Ok(places)
}
