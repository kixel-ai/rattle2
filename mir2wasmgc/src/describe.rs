//! What each export takes and gives, for a test to call it with the values that a line of `mir/calls.txt` has.
//!
//! The garbage collector's structs are closed to JavaScript, so the module of such a test also has a function to make each value
//! from its fields, one to get each field, and a few for each type of memory.

use crate::body::Value;
use crate::emit::Emitter;
use crate::host::{self, Child, Children, Entry};
use crate::ir::{Expr, Function};
use crate::memory::{Code, Lead};
use crate::module::Export;
use crate::shape::{Leaf, Shape, Unit};
use rattle_ir::interface::Interface;
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Format;
use rattle_ir::types::{Id, Result, Type};
use rattle_ir::written::id_of;
use rattle_typed::vars::Var;
use serde::Serialize;
use std::collections::HashMap;
use wasm_encoder::ValType;

/// The exports of a module, and the types and memories in them, each of which has a number.
#[derive(Debug, Default, Serialize)]
pub struct Description {
    pub functions: Vec<Described>,
    pub types: Vec<Is>,
    pub memories: Vec<Memory>,
    /// Indexed like types. Private fields and invariants make a type opaque to the binding.
    pub names: Vec<String>,
    pub opaque: Vec<usize>,
    pub copy: Vec<usize>,
    pub borrowed: Vec<usize>,
    pub writable: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Described {
    /// Its name in `mir/calls.txt`.
    pub call: String,
    pub export: String,
    pub parameters: Vec<Parameter>,
    pub result: usize,
}

#[derive(Debug, Serialize)]
pub struct Parameter {
    pub of: usize,
    /// The memory of a slice whose pointer and length a host gives.
    pub lent: Option<usize>,
    /// Whether it is a `&mut`.
    pub is_changed: bool,
}

/// Where values are, with the names of the functions for it. There are none for those without a size.
#[derive(Debug, Serialize)]
pub struct Memory {
    pub of: usize,
    /// How many values of WebAssembly's a pointer there is.
    pub pointer: usize,
    /// How many bytes one of its values has in linear memory.
    pub linear: Option<u32>,
    pub new: Option<String>,
    pub load: Option<String>,
    pub store: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct List {
    pub memory: usize,
    pub make: String,
    /// Gives the pointer, and then the length.
    pub split: String,
}

#[derive(Debug, Serialize)]
pub struct Variant {
    pub name: String,
    pub make: String,
    pub members: Vec<Member>,
}

#[derive(Debug, Serialize)]
pub struct Member {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub of: usize,
    pub get: String,
}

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
    Text(List),
    String(List),
    Slice(List),
    Vec(List),
    Reference(usize),
    /// A tuple is a struct whose fields have no names.
    Struct(Variant),
    /// The first value of one is the number of its variant.
    Enum(Vec<Variant>),
    /// Its fields are of no type that a signature can have.
    Hidden,
}

pub struct Describer<'i> {
    interface: &'i Interface,
    pub description: Description,
    pub exports: Vec<Export>,
    types: HashMap<(String, Id, String), usize>,
    memories: HashMap<(usize, String), usize>,
}

fn differs(surface: &Surface) -> String {
    format!(
        "`{}` in the source is another type in its MIR",
        surface.rust()
    )
}

/// Keep historical facade paths in metadata for types re-exported by foundation crates.
fn public_name(name: String) -> String {
    name.replace("slab_store::store::", "slab::store::")
        .replace("kuic_varint::coding::", "kuic_base::coding::")
        .replace("kuic_varint::varint::", "kuic_base::varint::")
}

pub fn borrowed(surface: &Surface) -> bool {
    match surface {
        Surface::Named { lifetimes, .. } => !lifetimes.is_empty(),
        Surface::Reference { .. } | Surface::Str { .. } | Surface::Slice { .. } => true,
        _ => surface.parts().into_iter().any(borrowed),
    }
}

impl<'i> Describer<'i> {
    pub fn new(interface: &'i Interface) -> Self {
        Describer {
            interface,
            description: Description::default(),
            exports: Vec::new(),
            types: HashMap::new(),
            memories: HashMap::new(),
        }
    }

    /// The name of a new export.
    fn export(
        &mut self,
        emitter: &mut Emitter,
        parameters: Vec<ValType>,
        results: Vec<ValType>,
        write: impl FnOnce(&mut Emitter, &mut Code, Vec<Expr>) -> Result<Vec<Expr>>,
    ) -> Result<String> {
        let mut code = Code {
            locals: parameters.clone(),
            ..Code::default()
        };
        let given = (0..parameters.len() as u32).map(Expr::Local).collect();
        let gives = write(emitter, &mut code, given)?;
        code.push(crate::ir::Statement::Return(gives));
        let name = format!("${}", self.exports.len());
        self.exports.push(Export {
            name: name.clone(),
            function: emitter.functions.len(),
        });
        emitter.functions.push(Function {
            path: name.clone(),
            parameters,
            results,
            locals: code.locals,
            body: code.statements,
        });
        Ok(name)
    }

    fn memory(
        &mut self,
        emitter: &mut Emitter,
        (surface, ty): (&Surface, Id),
        var: Var,
    ) -> Result<usize> {
        let vars = emitter.cell(var).map(|it| it.2).unwrap_or_default();
        let of = self.number(emitter, surface, ty, &vars)?;
        let lead = emitter.lead(var)?;
        let own = (of, format!("{lead:?}"));
        if let Some(&it) = self.memories.get(&own) {
            return Ok(it);
        }
        let value = emitter.locals_of(ty, &vars)?;
        let form = emitter.form(ty)?;
        let mut memory = Memory {
            of,
            pointer: 1,
            linear: None,
            new: None,
            load: None,
            store: None,
        };
        if form.shape.is_some() && lead != Lead::Unknown {
            let pointer = match lead {
                Lead::Elements(array) => vec![crate::ir::reference(array), ValType::I32],
                Lead::Object(it) => vec![crate::ir::reference(it)],
                _ => vec![ValType::I32],
            };
            memory.pointer = pointer.len();
            match lead {
                Lead::Linear(leaf) => memory.linear = Some(crate::memory::size(leaf)),
                _ => {
                    let int = vec![ValType::I32];
                    let new = self.export(emitter, int, pointer.clone(), |own, code, given| {
                        host::new_memory(own, code, var, given[0].clone())
                    })?;
                    memory.new = Some(new);
                }
            }
            let taken = [pointer.clone(), vec![ValType::I32]].concat();
            let count = pointer.len();
            let shape = form.shape.ok_or("it has no size")?;
            let load = self.export(emitter, taken.clone(), value.clone(), |own, code, given| {
                let (at, index) = (given[..count].to_vec(), given[count].clone());
                let place = host::at(own, (var, ty), (at, index))?;
                let all = own.load(code, &place, shape, &vars)?;
                Ok(all.into_iter().flatten().collect())
            })?;
            memory.load = Some(load);
            let taken = [taken, value].concat();
            let store = self.export(emitter, taken, vec![], |own, code, given| {
                let (at, index) = (given[..count].to_vec(), given[count].clone());
                let place = host::at(own, (var, ty), (at, index))?;
                let value = host::value_of(own, ty, &vars, given[count + 1..].to_vec())?;
                let codes = own.codes(&value, &vars)?;
                own.store(code, &place, shape, &vars, codes)?;
                Ok(vec![])
            })?;
            memory.store = Some(store);
        }
        let number = self.description.memories.len();
        self.description.memories.push(memory);
        self.memories.insert(own, number);
        Ok(number)
    }

    fn list(
        &mut self,
        emitter: &mut Emitter,
        element: (&Surface, Id),
        (ty, vars): (Id, &[Var]),
    ) -> Result<List> {
        let [pointer] = vars else {
            return Err("a list has several pointers".into());
        };
        let memory = self.memory(emitter, element, *pointer)?;
        let types = emitter.locals_of(ty, vars)?;
        let lead = match emitter.lead(*pointer)? {
            Lead::Elements(array) => vec![crate::ir::reference(array), ValType::I32],
            Lead::Object(_) => return Err("a list of one object".into()),
            _ => vec![ValType::I32],
        };
        let whole = [lead, vec![ValType::I64]].concat();
        let make = self.export(emitter, whole.clone(), types.clone(), |own, _, given| {
            let (length, pointer) = given.split_last().ok_or("nothing given")?;
            let value = host::build(own, ty, vars, (pointer, length))?;
            Ok(own.codes(&value, vars)?.into_iter().flatten().collect())
        })?;
        let split = self.export(emitter, types, whole, |own, _, given| {
            let value = host::value_of(own, ty, vars, given)?;
            let (mut pointer, numbers) = host::split(own, &value)?;
            // A `Vec` has its capacity before its length.
            pointer.push(numbers.last().cloned().ok_or("a list has no length")?);
            Ok(pointer)
        })?;
        Ok(List {
            memory,
            make,
            split,
        })
    }

    fn variant(
        &mut self,
        emitter: &mut Emitter,
        (ty, vars): (Id, &[Var]),
        (number, name): (usize, String),
        fields: Vec<Child>,
    ) -> Result<Variant> {
        let whole = emitter.locals_of(ty, vars)?;
        let mut types = Vec::new();
        let mut own = Vec::new();
        for it in &fields {
            let count = emitter.form(it.ty)?.pointers;
            let vars = vars[it.pointer..it.pointer + count].to_vec();
            types.push(emitter.locals_of(it.ty, &vars)?);
            own.push(vars);
        }
        let make = self.export(
            emitter,
            types.concat(),
            whole.clone(),
            |emitter, _, given| {
                let mut given = given.into_iter();
                let mut values: Vec<Value> = Vec::new();
                for ((it, vars), types) in fields.iter().zip(&own).zip(&types) {
                    let given = given.by_ref().take(types.len()).collect();
                    values.push(host::value_of(emitter, it.ty, vars, given)?);
                }
                let value = emitter.construct(ty, number, values, vars.to_vec())?;
                Ok(emitter.codes(&value, vars)?.into_iter().flatten().collect())
            },
        )?;
        let mut members = Vec::new();
        for (at, ((it, own), types)) in fields.into_iter().zip(&own).zip(types).enumerate() {
            let get = self.export(emitter, whole.clone(), types, |emitter, _, given| {
                let value = host::value_of(emitter, ty, vars, given)?;
                let it = emitter.extract(&value, number, at)?;
                Ok(emitter.codes(&it, own)?.into_iter().flatten().collect())
            })?;
            members.push(Member {
                name: it.name,
                of: self.number(emitter, &it.surface, it.ty, own)?,
                get,
            });
        }
        Ok(Variant {
            name,
            make,
            members,
        })
    }

    /// The number of a type whose pointers lead to these, which it describes if nothing did.
    fn number(
        &mut self,
        emitter: &mut Emitter,
        surface: &Surface,
        ty: Id,
        vars: &[Var],
    ) -> Result<usize> {
        let own = (host::key(surface), ty, emitter.vars.key(vars));
        if let Some(&it) = self.types.get(&own) {
            return Ok(it);
        }
        let number = self.description.types.len();
        self.types.insert(own, number);
        self.description.types.push(Is::Hidden);
        self.description.names.push(public_name(host::key(surface)));
        if let Surface::Named { path, .. } = surface {
            let shape = self.interface.types.get(path);
            if emitter.host_memory && shape.is_some_and(|it| it.is_linear()) {
                return Err(format!("no web binding for linear type `{path}`"));
            }
            if shape.is_none_or(|it| {
                it.has_owns
                    || !it.ghosts.is_empty()
                    || it.fields.iter().any(|field| !field.is_public)
                    || it.variants.iter().flatten().any(|v| !v.ghosts.is_empty())
            }) {
                self.description.opaque.push(number);
            }
            if shape.is_some_and(|it| it.derives.iter().any(|d| d == "Copy")) {
                self.description.copy.push(number);
            }
        }
        if matches!(surface, Surface::Slice { element, is_mut: true, .. } if matches!(&**element, Surface::Scalar(name) if name == "u8"))
        {
            self.description.writable.push(number);
        }
        if borrowed(surface) {
            self.description.borrowed.push(number);
        }
        let is = self.is(emitter, surface, ty, vars)?;
        self.description.types[number] = is;
        Ok(number)
    }

    fn is(&mut self, emitter: &mut Emitter, surface: &Surface, ty: Id, vars: &[Var]) -> Result<Is> {
        let own = emitter.types.get(ty).clone();
        let argument = |at: usize| match &own {
            Type::Named(_, all) => all.get(at).copied().ok_or_else(|| differs(surface)),
            _ => Err(differs(surface)),
        };
        Ok(match surface {
            Surface::Unit => Is::Unit,
            Surface::Scalar(name) if name == "char" => Is::Character,
            Surface::Scalar(_) | Surface::Float(_) | Surface::MaybeNan(_) => {
                match (Leaf::of(&own), &own) {
                    (Some(Leaf::Bool), _) => Is::Boolean,
                    (Some(Leaf::Int(int)), _) => Is::Integer(int.bits(), int.is_signed()),
                    (Some(Leaf::Float(Format::F32)), _) => Is::Single,
                    (Some(Leaf::Float(Format::F64)), _) => Is::Double,
                    (_, Type::Int(int)) => Is::Integer(int.bits(), int.is_signed()),
                    _ => return Err(differs(surface)),
                }
            }
            Surface::Str { .. } | Surface::String => {
                let byte = Surface::Scalar("u8".into());
                let id = id_of(emitter.types, &byte)?;
                let list = self.list(emitter, (&byte, id), (ty, vars))?;
                match surface {
                    Surface::String => Is::String(list),
                    _ => Is::Text(list),
                }
            }
            Surface::Slice { element, .. } => {
                let of = argument(0)?;
                Is::Slice(self.list(emitter, (element, of), (ty, vars))?)
            }
            Surface::Vec(element) => {
                let of = argument(0)?;
                Is::Vec(self.list(emitter, (element, of), (ty, vars))?)
            }
            Surface::Reference { target, .. } => {
                let of = id_of(emitter.types, target)?;
                Is::Reference(self.memory(emitter, (target, of), vars[0])?)
            }
            Surface::Array { .. } | Surface::Callback(_) => {
                return Err(format!("no rule for `{}`", surface.rust()));
            }
            _ => match host::children(emitter, self.interface, surface, ty)? {
                // Such as one that is no NaN, which is of another crate.
                Children::None => match emitter.info(ty)?.map(|it| it.1.shape.clone()) {
                    Some(Shape::Leaf(Leaf::Float(Format::F32))) if !emitter.host_memory => {
                        Is::Single
                    }
                    _ => Is::Hidden,
                },
                Children::Struct(fields) => {
                    let own = (0, String::new());
                    Is::Struct(self.variant(emitter, (ty, vars), own, fields)?)
                }
                Children::Enum(variants) => {
                    let mut all = Vec::new();
                    for (at, (name, fields)) in variants.into_iter().enumerate() {
                        all.push(self.variant(emitter, (ty, vars), (at, name), fields)?);
                    }
                    Is::Enum(all)
                }
            },
        })
    }

    pub fn function(&mut self, emitter: &mut Emitter, entry: &Entry, call: String) -> Result<()> {
        let mut all = Vec::new();
        let given = entry.parameters.iter().zip(&entry.vars);
        for ((&ty, vars), surface) in given.zip(&entry.surfaces) {
            let of = self.number(emitter, surface, ty, vars)?;
            let mut lent = None;
            if let (Some((element, _)), Surface::Slice { .. } | Surface::Str { .. }) =
                (host::lent(emitter, ty)?, surface)
                && let Some((_, _, inner)) = emitter.cell(vars[0])
            {
                let mut var = vars[0];
                if emitter.is_hybrid && !emitter.is_linear(var) {
                    // The shell copies it from there.
                    var = emitter.fresh()?;
                    emitter.leads_to(var, element, &inner)?;
                    emitter.is_on(var, Unit::Linear)?;
                }
                let of = match surface {
                    Surface::Slice { element, .. } => (**element).clone(),
                    _ => Surface::Scalar("u8".into()),
                };
                lent = Some(self.memory(emitter, (&of, element), var)?);
            }
            all.push(Parameter {
                of,
                lent,
                is_changed: matches!(
                    surface,
                    Surface::Reference { is_mut: true, .. } | Surface::Slice { is_mut: true, .. }
                ),
            });
        }
        let at = entry.parameters.len();
        let surface = entry.surfaces.get(at).ok_or("an export has no interface")?;
        let result = self.number(emitter, surface, entry.result, &entry.vars[at])?;
        self.description.functions.push(Described {
            call,
            export: entry.name.clone(),
            parameters: all,
            result,
        });
        Ok(())
    }
}
