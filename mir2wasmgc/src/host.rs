//! What a host calls: a function for each export, whose slices of numbers are what a host can lend.
//!
//! In a hybrid module, one is an address and a length. A function that keeps such a slice with memory of its own, or that may
//! give back either, wants it in the garbage collector's heap, so the shell copies it there and back. In a pure module, it is
//! an array and a length.

use crate::body::Value;
use crate::emit::{Emitter, part_of};
use crate::ir::{Expr, Function, Statement, Val, reference};
use crate::memory::{Code, Lead, Place};
use crate::module::Export;
use crate::shape::{At, Leaf, Shape, ShapeId, Unit};
use rattle_ir::interface::Interface;
use rattle_ir::surface::Surface;
use rattle_ir::types::{Id, Result, Type};
use rattle_ir::written::id_of;
use rattle_typed::vars::Var;
use std::collections::{BTreeMap, HashMap};
use wasm_encoder::{Instruction as I, ValType};

/// A field of a value that a signature has.
pub struct Child {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub surface: Surface,
    pub ty: Id,
    /// Its first pointer.
    pub pointer: usize,
}

/// How a host can take a value apart.
pub enum Children {
    /// It can't, or there is nothing in it.
    None,
    Struct(Vec<Child>),
    Enum(Vec<(String, Vec<Child>)>),
}

/// What two signatures have the same of, whatever they call its lifetimes.
pub fn key(surface: &Surface) -> String {
    match surface {
        Surface::Named { path, .. } => path.clone(),
        Surface::Reference { target, .. } => format!("&{}", key(target)),
        Surface::Slice { element, .. } => format!("[{}]", key(element)),
        Surface::Str { .. } => "str".into(),
        Surface::Array { element, len } => format!("[{}; {len}]", key(element)),
        Surface::Vec(it) => format!("Vec<{}>", key(it)),
        Surface::Option(it) => format!("Option<{}>", key(it)),
        Surface::Result(ok, err) => format!("Result<{}, {}>", key(ok), key(err)),
        Surface::Tuple(all) => {
            let all: Vec<String> = all.iter().map(key).collect();
            format!("({})", all.join(", "))
        }
        it => it.rust(),
    }
}

/// The fields of a variant, of which some have a name.
type Named = Vec<(Option<String>, Surface)>;

/// The parts of a value as a signature has them.
pub fn children(
    emitter: &mut Emitter,
    interface: &Interface,
    surface: &Surface,
    ty: Id,
) -> Result<Children> {
    let one = |it: &Surface| vec![(None, it.clone())];
    let variants: Vec<(String, Named)> = match surface {
        Surface::Tuple(all) => {
            let all = all.iter().map(|it| (None, it.clone())).collect();
            return Ok(Children::Struct(matched(emitter, ty, 0, all)?));
        }
        Surface::Option(it) => vec![("None".into(), vec![]), ("Some".into(), one(it))],
        Surface::Result(ok, err) => vec![("Ok".into(), one(ok)), ("Err".into(), one(err))],
        Surface::Named { .. } => {
            // An interface doesn't say in which crate a field's type is.
            let shape = match emitter.types.get(ty) {
                Type::Named(path, _) => interface.types.get(path),
                _ => None,
            };
            let Some(shape) = shape else {
                return Ok(Children::None);
            };
            let read = |fields: &[rattle_ir::interface::Field]| {
                let one = |it: &rattle_ir::interface::Field| {
                    let is_number = it.name.bytes().all(|it| it.is_ascii_digit());
                    let name = (!is_number).then(|| it.name.clone());
                    Ok((name, Surface::read(&it.ty, None)?))
                };
                fields.iter().map(one).collect::<Result<Vec<_>>>()
            };
            match &shape.variants {
                None => {
                    let all = read(&shape.fields).and_then(|it| matched(emitter, ty, 0, it));
                    // Without a rule for a field, only its crate makes one and looks into it.
                    return Ok(all.map_or(Children::None, Children::Struct));
                }
                Some(all) => {
                    let mut variants = Vec::new();
                    for it in all {
                        variants.push((it.name.clone(), read(&it.fields)?));
                    }
                    variants
                }
            }
        }
        _ => return Ok(Children::None),
    };
    let mut all = Vec::new();
    for (at, (name, fields)) in variants.into_iter().enumerate() {
        all.push((name, matched(emitter, ty, at, fields)?));
    }
    Ok(Children::Enum(all))
}

fn matched(
    emitter: &mut Emitter,
    ty: Id,
    variant: usize,
    fields: Vec<(Option<String>, Surface)>,
) -> Result<Vec<Child>> {
    let form = emitter.form(ty)?;
    let own = form.fields.get(variant);
    let own = own.filter(|it| it.len() == fields.len());
    let own = own.ok_or_else(|| format!("{} has other fields", emitter.types.name(ty)))?;
    let all = own.iter().zip(fields);
    Ok(all
        .map(|(own, (name, surface))| Child {
            name,
            surface,
            ty: own.ty,
            pointer: own.pointer,
        })
        .collect())
}

/// An export, while what its pointers lead to is still to be found.
pub struct Entry {
    pub path: String,
    pub name: String,
    pub parameters: Vec<Id>,
    pub result: Id,
    /// Of the parameters, and then of the result.
    pub vars: Vec<Vec<Var>>,
    /// What the source says of each, for those that have an interface.
    pub surfaces: Vec<Surface>,
}

/// A host passes a value from one export to another one, so both have its pointers lead to the same.
#[derive(Default)]
pub struct Shared {
    known: HashMap<(String, Id), Vec<Var>>,
}

impl Shared {
    pub fn bind(
        &mut self,
        emitter: &mut Emitter,
        interface: &Interface,
        surface: &Surface,
        ty: Id,
        vars: &[Var],
    ) -> Result<()> {
        if vars.is_empty() {
            return Ok(());
        }
        let own = (key(surface), ty);
        if let Some(known) = self.known.get(&own) {
            let known = known.clone();
            return emitter.unify(&known, vars);
        }
        self.known.insert(own, vars.to_vec());
        if let Surface::Reference { target, .. }
        | Surface::Vec(target)
        | Surface::Slice {
            element: target, ..
        } = surface
        {
            // A vector may be the only place a shared type (e.g. String) appears in this crate.
            let ty = match emitter.types.get(ty) {
                Type::Named(_, args) if !args.is_empty() => args[0],
                _ => id_of(emitter.types, target)?,
            };
            let own = (key(target), ty);
            let inner = match self.known.get(&own) {
                Some(it) => it.clone(),
                None => {
                    let it = emitter.fresh_of(ty)?;
                    self.bind(emitter, interface, target, ty, &it)?;
                    it
                }
            };
            return emitter.leads_to(vars[0], ty, &inner);
        }
        let fields = match children(emitter, interface, surface, ty)? {
            Children::None => return Ok(()),
            Children::Struct(all) => all,
            Children::Enum(all) => all.into_iter().flat_map(|it| it.1).collect(),
        };
        for it in fields {
            let count = emitter.form(it.ty)?.pointers;
            let vars = part_of(vars, it.pointer, count)?;
            self.bind(emitter, interface, &it.surface, it.ty, vars)?;
        }
        Ok(())
    }
}

/// The numbers that a parameter lends, if it is just a slice of some, and whether the function can change them.
pub fn lent(emitter: &mut Emitter, ty: Id) -> Result<Option<(Id, bool)>> {
    if let Type::Named(path, arguments) = emitter.types.get(ty)
        && let ("core::slice::RefSlice" | "core::slice::MutSlice", Some(&element)) =
            (path.as_str(), arguments.first())
    {
        let is_changed = path == "core::slice::MutSlice";
        let is_number = Leaf::of(emitter.types.get(element)).is_some();
        return Ok(is_number.then_some((element, is_changed)));
    }
    let form = emitter.form(ty)?;
    let [fields] = &form.fields[..] else {
        return Ok(None);
    };
    match fields.iter().find(|it| matches!(it.at, At::Whole)) {
        Some(it) if !form.is_enum => lent(emitter, it.ty),
        _ => Ok(None),
    }
}

/// A value of a type that is made of one pointer and its numbers of elements, which all are this one.
pub fn build(
    emitter: &mut Emitter,
    ty: Id,
    vars: &[Var],
    (pointer, length): (&[Expr], &Expr),
) -> Result<Value> {
    let shape = emitter.info(ty)?.map(|it| it.1.shape.clone());
    let part = |code: Vec<Expr>| Ok(Value::new(ty, vars.to_vec(), vec![Val::code(code)]));
    match shape {
        None => emitter.nothing(ty),
        Some(Shape::Pointer) => part(pointer.to_vec()),
        Some(Shape::Leaf(_)) => part(vec![length.clone()]),
        Some(Shape::Fields { is_enum: false, .. }) => {
            let form = emitter.form(ty)?;
            let mut values = Vec::new();
            for it in &form.fields[0] {
                let count = emitter.form(it.ty)?.pointers;
                let own = part_of(vars, it.pointer, count)?;
                values.push(build(emitter, it.ty, own, (pointer, length))?);
            }
            emitter.construct(ty, 0, values, vars.to_vec())
        }
        _ => Err(format!("{} isn't a list", emitter.types.name(ty))),
    }
}

/// The pointer and all numbers in such a value.
pub fn split(emitter: &mut Emitter, value: &Value) -> Result<(Vec<Expr>, Vec<Expr>)> {
    let codes = || value.parts.iter().flat_map(|it| it.code.clone()).collect();
    Ok(match emitter.info(value.ty)?.map(|it| it.1.shape.clone()) {
        None => Default::default(),
        Some(Shape::Pointer) => (codes(), Vec::new()),
        Some(Shape::Leaf(_)) => (Vec::new(), codes()),
        Some(Shape::Fields { is_enum: false, .. }) => {
            let count = emitter.form(value.ty)?.fields[0].len();
            let (mut pointer, mut numbers) = (Vec::new(), Vec::new());
            for index in 0..count {
                let it = emitter.extract(value, 0, index)?;
                let (a, b) = split(emitter, &it)?;
                pointer.extend(a);
                numbers.extend(b);
            }
            (pointer, numbers)
        }
        _ => return Err(format!("{} isn't a list", emitter.types.name(value.ty))),
    })
}

/// The one shape of the elements that a pointer leads to.
fn element(emitter: &Emitter, var: Var) -> Result<ShapeId> {
    let cell = emitter.cell(var);
    cell.map(|it| it.0).ok_or("a slice of nothing known".into())
}

impl Entry {
    /// The function that a host calls for this one.
    pub fn shell(&self, emitter: &mut Emitter, inner: usize) -> Result<usize> {
        let mut code = Code::default();
        let (mut given, mut after) = (Vec::new(), Vec::new());
        let (mut checks, mut kinds) = (Vec::new(), Vec::new());
        for (&ty, vars) in self.parameters.iter().zip(&self.vars) {
            kinds.push(match lent(emitter, ty)? {
                // Nothing says what a pointer leads to that nothing uses.
                Some((_, is_changed)) if vars.len() == 1 && emitter.cell(vars[0]).is_some() => {
                    Some(is_changed)
                }
                _ => None,
            });
        }
        if kinds.iter().all(Option::is_none) {
            return Ok(inner);
        }
        // The parameters are the first locals.
        let mut own = Vec::new();
        for ((&ty, vars), kind) in self.parameters.iter().zip(&self.vars).zip(&kinds) {
            let types = match (kind, emitter.is_hybrid) {
                (None, _) => emitter.locals_of(ty, vars)?,
                (_, true) => vec![ValType::I32; 2],
                (_, false) => match emitter.lead(vars[0])? {
                    Lead::Elements(array) => vec![reference(array), ValType::I32],
                    _ => return Err("a slice isn't in an array".into()),
                },
            };
            let locals: Vec<Expr> = types
                .iter()
                .map(|it| Expr::Local(code.local(*it)))
                .collect();
            own.push(locals);
        }
        let parameters = code.locals.clone();
        for (((&ty, vars), kind), own) in self.parameters.iter().zip(&self.vars).zip(kinds).zip(own)
        {
            let Some(is_changed) = kind else {
                given.extend(own);
                continue;
            };
            let (start, length) = (own[0].clone(), own[1].clone());
            let is_long = match emitter.is_hybrid {
                true => Expr::op(I::I32LtS, [length.clone(), Expr::I32(0)]),
                false => {
                    let most = Expr::op(I::ArrayLen, [start.clone()]);
                    Expr::op(I::I32GtU, [length.clone(), most])
                }
            };
            checks.push(Statement::If(is_long, vec![Statement::Unreachable], vec![]));
            let pointer = match (emitter.lead(vars[0])?, emitter.is_hybrid) {
                (Lead::Linear(_), _) => vec![start],
                (Lead::Elements(_), false) => vec![start, Expr::I32(0)],
                (Lead::Elements(array), true) => {
                    let new = Expr::op(I::ArrayNewDefault(array), [length.clone()]);
                    let block = code.hold(reference(array), new);
                    let here = Place::Elements {
                        array,
                        block: block.clone(),
                        index: Expr::I32(0),
                    };
                    let there = Place::Linear(start);
                    let element = element(emitter, vars[0])?;
                    let places = (here.clone(), there.clone());
                    emitter.copy_linear(&mut code, element, places, length.clone())?;
                    if is_changed {
                        after.push((element, (there, here), length.clone()));
                    }
                    vec![block, Expr::I32(0)]
                }
                _ => return Err("a slice isn't one".into()),
            };
            let length = Expr::op(I::I64ExtendI32U, [length]);
            let value = build(emitter, ty, vars, (&pointer, &length))?;
            given.extend(emitter.codes(&value, vars)?.into_iter().flatten());
        }
        code.statements.splice(0..0, checks);
        let results = emitter.locals_of(self.result, &self.vars[self.parameters.len()])?;
        let gives = emitter.call(&mut code, inner, &results, given);
        for (element, places, length) in after {
            emitter.copy_linear(&mut code, element, places, length)?;
        }
        code.push(Statement::Return(gives));
        let number = emitter.functions.len();
        emitter.functions.push(Function {
            path: format!("the shell of {}", self.path),
            parameters,
            results,
            locals: code.locals,
            body: code.statements,
        });
        Ok(number)
    }

    /// Has the slices of numbers that nothing else wants on the other heap be in linear memory.
    pub fn lend(&self, emitter: &mut Emitter) -> Result<()> {
        for (&ty, vars) in self.parameters.iter().chain([&self.result]).zip(&self.vars) {
            for (&var, _) in vars.iter().zip(emitter.lent(ty)?).filter(|it| it.1) {
                if !emitter.has_heap(var) {
                    emitter.is_on(var, Unit::Linear)?;
                }
            }
        }
        Ok(())
    }
}

/// A memory's values one by one, which a test of this crate reads and writes.
pub fn at(
    emitter: &mut Emitter,
    (var, ty): (Var, Id),
    (pointer, index): (Vec<Expr>, Expr),
) -> Result<Place> {
    let Some(shape) = emitter.form(ty)?.shape else {
        return Ok(Place::Nothing);
    };
    let (count, _) = emitter.shapes.element(shape);
    let index = match count {
        1 => index,
        _ => Expr::op(I::I32Mul, [index, Expr::I32(count as i32)]),
    };
    let lead = emitter.lead(var)?;
    Ok(match (emitter.place_at(pointer, var)?, lead) {
        (
            Place::Elements {
                array,
                block,
                index: start,
            },
            _,
        ) => Place::Elements {
            array,
            block,
            index: Expr::op(I::I32Add, [start, index]),
        },
        (Place::Linear(it), Lead::Linear(leaf)) => {
            Place::Linear(crate::memory::element_of(leaf, it, index))
        }
        (it, _) => it,
    })
}

/// New memory for as many values.
pub fn new_memory(
    emitter: &mut Emitter,
    code: &mut Code,
    var: Var,
    count: Expr,
) -> Result<Vec<Expr>> {
    let (shape, _, inner) = emitter.cell(var).ok_or("memory of nothing known")?;
    match emitter.lead(var)? {
        Lead::Elements(array) => {
            let new = Expr::op(I::ArrayNewDefault(array), [count]);
            Ok(vec![new, Expr::I32(0)])
        }
        Lead::Object(_) => {
            let zeros = emitter.zeros(shape, &inner)?;
            Ok(vec![emitter.new_object(code, shape, &inner, zeros)?])
        }
        _ => Err("new memory in no heap".into()),
    }
}

/// The value that these locals have.
pub fn value_of(emitter: &mut Emitter, ty: Id, vars: &[Var], given: Vec<Expr>) -> Result<Value> {
    let mut given = given.into_iter();
    let mut parts = Vec::new();
    for rep in emitter.reps_of(ty, vars)? {
        let count = rep.types().len();
        parts.push(Val::code(given.by_ref().take(count).collect()));
    }
    Ok(Value::new(ty, vars.to_vec(), parts))
}

/// Functions for a host to make an array that it lends to a pure module, and to read one, for each type of numbers in those: such as
/// `$new_u8`, `$set_u8` and `$get_u8`. JavaScript has no other way into one.
pub fn arrays(emitter: &mut Emitter, entries: &[Entry]) -> Result<Vec<Export>> {
    let mut all: BTreeMap<String, (Id, Var)> = BTreeMap::new();
    for it in entries {
        for (&ty, vars) in it.parameters.iter().zip(&it.vars) {
            if let (Some((element, _)), [var]) = (lent(emitter, ty)?, &vars[..]) {
                all.insert(emitter.types.name(element), (element, *var));
            }
        }
    }
    let mut exports = Vec::new();
    for (name, (element, var)) in all {
        let (Lead::Elements(array), Some(shape)) =
            (emitter.lead(var)?, emitter.form(element)?.shape)
        else {
            continue;
        };
        let own = emitter.locals_of(element, &[])?;
        let int = ValType::I32;
        let place = |given: &[Expr]| Place::Elements {
            array,
            block: given[0].clone(),
            index: given[1].clone(),
        };
        let new = emitter.support(
            &format!("$new_{name}"),
            &[int],
            &[reference(array)],
            |_, _, given| Ok(vec![Expr::op(I::ArrayNewDefault(array), given)]),
        )?;
        let set = emitter.support(
            &format!("$set_{name}"),
            &[&[reference(array), int], &own[..]].concat(),
            &[],
            |emitter, code, given| {
                emitter.store(code, &place(&given), shape, &[], vec![given[2..].to_vec()])?;
                Ok(vec![])
            },
        )?;
        let get = emitter.support(
            &format!("$get_{name}"),
            &[reference(array), int],
            &own,
            |emitter, code, given| Ok(emitter.load(code, &place(&given), shape, &[])?.concat()),
        )?;
        for (what, function) in [("new", new), ("set", set), ("get", get)] {
            exports.push(Export {
                name: format!("${what}_{name}"),
                function,
            });
        }
    }
    Ok(exports)
}
