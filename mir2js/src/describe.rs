//! What each export takes and gives, for a test to call it with the values that a line of `mir/calls.txt` has.
//!
//! The output doesn't have this. It says where each field is, by the source's names, among the variables and the slots of a
//! value.

use crate::emit::Emitter;
use crate::form::{Form, Leaf, Part};
use crate::shell::Piece;
use rattle_ir::interface::{Field, Interface};
use rattle_ir::surface::{STRING, Surface, VEC};
use rattle_ir::syntax::{Format, Int, Ty};
use rattle_ir::types::{Id, Result, Type};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";
const OPTION: &str = "core::option::Option";
const RESULT: &str = "core::result::Result";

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

pub struct Describer<'i> {
    pub interface: &'i Interface,
    pub description: Description,
    known: HashMap<(String, Id), usize>,
    /// The path of each destructor, and the numbers of its type, which is there again for each way to write it.
    pub drops: BTreeMap<String, Vec<usize>>,
}

pub fn differs(surface: &Surface) -> String {
    format!(
        "`{}` in the source is another type in its MIR",
        surface.rust()
    )
}

impl<'i> Describer<'i> {
    pub fn new(interface: &'i Interface) -> Self {
        Describer {
            interface,
            description: Description::default(),
            known: HashMap::new(),
            drops: BTreeMap::new(),
        }
    }

    /// The number of a type, which it describes if nothing did.
    pub fn number(&mut self, emitter: &mut Emitter, surface: &Surface, id: Id) -> Result<usize> {
        // `Self` is another type in each `impl`, and a reference doesn't say in MIR what it leads to.
        let key = (format!("{surface:?}"), id);
        if let Some(&it) = self.known.get(&key) {
            return Ok(it);
        }
        let number = self.description.types.len();
        self.known.insert(key, number);
        let form = emitter.form(id)?;
        self.description.types.push(Described {
            is: Is::Hidden,
            parts: places(emitter, &form)?,
            slots: form.slots,
            has_tag: form.has_tag,
        });
        let is = self.is(emitter, surface, id, number)?;
        self.description.types[number].is = is;
        Ok(number)
    }

    fn is(
        &mut self,
        emitter: &mut Emitter,
        surface: &Surface,
        id: Id,
        number: usize,
    ) -> Result<Is> {
        let own = emitter.types.get(id).clone();
        let arguments = match &own {
            Type::Named(_, arguments) => arguments.clone(),
            _ => Vec::new(),
        };
        let argument = |at: usize| arguments.get(at).copied().ok_or_else(|| differs(surface));
        Ok(match (surface, &own) {
            (Surface::Unit, _) => Is::Unit,
            (Surface::Scalar(name), _) if name == "char" => Is::Character,
            (Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_), _) => {
                match Leaf::of(&own).ok_or_else(|| differs(surface))? {
                    Leaf::Bool => Is::Boolean,
                    Leaf::Small(int) | Leaf::Wide(int) => Is::Integer(int.bits(), int.is_signed()),
                    Leaf::Float(Format::F32) => Is::Single,
                    Leaf::Float(Format::F64) => Is::Double,
                    Leaf::Tag(_) => return Err(differs(surface)),
                }
            }
            (Surface::Str { .. }, _) => Is::Text,
            (Surface::String, _) => Is::String,
            (Surface::Slice { element, .. }, _) => {
                Is::Slice(self.number(emitter, element, argument(0)?)?)
            }
            (Surface::Vec(element), _) => Is::Vec(self.number(emitter, element, argument(0)?)?),
            (Surface::Array { element, len }, &Type::Array(own, _)) => {
                Is::Array(self.number(emitter, element, own)?, *len)
            }
            (Surface::Reference { target, .. }, _) => {
                let own = id_of(emitter, target)?;
                Is::Reference(self.number(emitter, target, own)?)
            }
            (Surface::Tuple(surfaces), _) => {
                let fields = surfaces.iter().map(|it| (None, it.clone())).collect();
                Is::Struct(self.members(emitter, id, 0, fields)?)
            }
            (Surface::Option(inner), _) => Is::Enum(vec![
                ("None".into(), Vec::new()),
                (
                    "Some".into(),
                    self.members(emitter, id, 1, vec![(None, (**inner).clone())])?,
                ),
            ]),
            (Surface::Result(ok, err), _) => Is::Enum(vec![
                (
                    "Ok".into(),
                    self.members(emitter, id, 0, vec![(None, (**ok).clone())])?,
                ),
                (
                    "Err".into(),
                    self.members(emitter, id, 1, vec![(None, (**err).clone())])?,
                ),
            ]),
            (Surface::Named { .. }, Type::Named(path, _)) => {
                let shape = self.interface.types.get(path);
                let Some(shape) = shape else {
                    return Ok(Is::Hidden);
                };
                if let Some(it) = &shape.drop {
                    self.drops.entry(it.clone()).or_default().push(number);
                }
                match &shape.variants {
                    None => match self.source(emitter, id, 0, &shape.fields) {
                        Ok(it) => Is::Struct(it),
                        // Only its crate makes one and looks into it.
                        Err(_) => Is::Hidden,
                    },
                    Some(variants) => {
                        let mut all = Vec::new();
                        for (at, it) in variants.iter().enumerate() {
                            all.push((it.name.clone(), self.source(emitter, id, at, &it.fields)?));
                        }
                        Is::Enum(all)
                    }
                }
            }
            _ => return Err(differs(surface)),
        })
    }

    /// The fields of a variant as the source writes them.
    fn source(
        &mut self,
        emitter: &mut Emitter,
        id: Id,
        variant: usize,
        fields: &[Field],
    ) -> Result<Vec<Member>> {
        let mut all = Vec::new();
        for it in fields {
            let is_number = it.name.bytes().all(|it| it.is_ascii_digit());
            let name = (!is_number).then(|| it.name.clone());
            all.push((name, Surface::parse(&it.ty)?));
        }
        self.members(emitter, id, variant, all)
    }

    fn members(
        &mut self,
        emitter: &mut Emitter,
        id: Id,
        variant: usize,
        fields: Vec<(Option<String>, Surface)>,
    ) -> Result<Vec<Member>> {
        let form = emitter.form(id)?;
        let own = form
            .fields
            .get(variant)
            .filter(|it| it.len() == fields.len());
        let own = own.ok_or("its MIR has other fields")?;
        let mut members = Vec::new();
        for (field, (name, surface)) in own.iter().zip(fields) {
            let of = self.number(emitter, &surface, field.ty)?;
            members.push(Member {
                name,
                of,
                part: field.part,
            });
        }
        Ok(members)
    }
}

/// The type that a signature names. MIR doesn't say which one a reference leads to.
pub fn id_of(emitter: &mut Emitter, surface: &Surface) -> Result<Id> {
    const NUMBERS: [Int; 10] = [
        Int::U8,
        Int::U16,
        Int::U32,
        Int::U64,
        Int::U128,
        Int::I8,
        Int::I16,
        Int::I32,
        Int::I64,
        Int::I128,
    ];
    let named = |path: &str, arguments| Type::Named(path.into(), arguments);
    let refused = || format!("no rule for a reference to `{}`", surface.rust());
    let ty = match surface {
        Surface::Scalar(name) => match name.as_str() {
            "bool" => Type::Bool,
            "usize" => Type::Usize,
            "isize" => Type::Isize,
            name => {
                let own = NUMBERS.into_iter().find(|it| it.rust() == name);
                Type::Int(own.ok_or_else(refused)?)
            }
        },
        Surface::Float(format) => Type::Float(*format),
        Surface::MaybeNan(format) => Type::MaybeNan(*format),
        Surface::Named {
            path: Some(path), ..
        } => named(path, Vec::new()),
        Surface::String => named(STRING, Vec::new()),
        Surface::Vec(element) => {
            let element = id_of(emitter, element)?;
            let global = emitter.types.intern(named(GLOBAL, Vec::new()));
            let witness = Type::Witness(GLOBAL_ALLOCATOR.into(), Vec::new());
            let witness = emitter.types.intern(witness);
            named(VEC, vec![element, global, witness])
        }
        Surface::Option(it) => named(OPTION, vec![id_of(emitter, it)?]),
        Surface::Result(ok, err) => named(RESULT, vec![id_of(emitter, ok)?, id_of(emitter, err)?]),
        Surface::Tuple(fields) => {
            let path = tuple(emitter, fields.len()).ok_or_else(refused)?;
            let fields = fields.iter().map(|it| id_of(emitter, it));
            Type::Named(path, fields.collect::<Result<_>>()?)
        }
        Surface::Array { element, len } => Type::Array(id_of(emitter, element)?, *len),
        _ => return Err(refused()),
    };
    Ok(emitter.types.intern(ty))
}

/// The path of a tuple with this many fields, if the program has one: the one type that the compiler made and that just has its
/// generic arguments.
fn tuple(emitter: &Emitter, count: usize) -> Option<String> {
    let fields: Vec<Ty> = (0..count).map(Ty::Term).collect();
    let all = emitter.types.program.definitions.iter();
    let mut all = all.filter(|(path, it)| {
        path.starts_with("generated_")
            && it.generics.parameters == count
            && it.variants == [fields.clone()]
    });
    match (all.next(), all.next()) {
        (Some((path, _)), None) => Some(path.clone()),
        _ => None,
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
