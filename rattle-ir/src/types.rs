//! Types and witnesses with nothing generic left. `logic/semantics/language/src/Types.antt` in Rattle has the rules.

use crate::layout::{Abi, Layout};
use crate::syntax::{
    Callee, Format, Function, Generics, ImplConstant, Int, Operand, Program, Rvalue, Statement,
    Term, Ty,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Rattle's own heap, whose place Rust's allocator takes. A program's `global::extern-allocate` and the like call it,
/// unless the program has another `#[global_allocator]`, which can call it too.
pub const HEAP: &str = "heap::alloc::impl-Allocator-for-Heap::";

pub type Result<T> = std::result::Result<T, String>;

/// Rattle's default `--max-type-depth`.
const MAX_DEPTH: usize = 128;

/// How long a name can get before the rest is left out. A type that has another twice has its name twice too, so one of a
/// few levels can have a name that is too long to write.
const MAX_NAME: usize = 2000;

/// How deeply a function's generic arguments can nest. Rattle shares one body between all of them, so a function can call
/// itself with a larger type each time. We write one for each, and would never end.
const MAX_NESTING: usize = 2 * MAX_DEPTH;

/// A type, a number or a witness. Two are equal only if they are the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(usize);

impl Id {
    /// They count from 0, in the order in which something first asked for each.
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    Unit,
    Bool,
    Usize,
    Isize,
    RawPointer,
    NonNull,
    Int(Int),
    Float(Format),
    MaybeNan(Format),
    Array(Id, u64),
    /// Any bytes, with that type's size and alignment.
    MaybeUninit(Id),
    /// A vector of scalars.
    Simd(Id, u64),
    Named(String, Vec<Id>),
    Const(u64),
    Witness(String, Vec<Id>),
}

impl Type {
    /// The low half of a widening product has the unsigned type of the factors' width.
    pub fn is_unsigned_of(&self, factor: &Type) -> bool {
        match (self, factor) {
            (Type::Usize, Type::Usize | Type::Isize) => true,
            (Type::Int(low), Type::Int(high)) => !low.is_signed() && low.bits() == high.bits(),
            _ => false,
        }
    }
}

impl Program {
    /// The function at a path, with that.
    pub fn function(&self, path: &str) -> Result<(&str, &Function)> {
        let own = self.functions.get_key_value(path);
        let own = own.map(|(path, it)| (path.as_str(), it));
        own.ok_or_else(|| match path.starts_with('#') {
            // No crate has it, so it has only a number.
            true => "no translation for a call of foreign code".into(),
            false => format!("the function {path} isn't in the input"),
        })
    }
}

impl Ty {
    /// The type, or the number of the term that says which it is.
    pub fn known(self) -> std::result::Result<Type, usize> {
        Ok(match self {
            Ty::Unit => Type::Unit,
            Ty::Bool => Type::Bool,
            Ty::Usize => Type::Usize,
            Ty::Isize => Type::Isize,
            Ty::RawPointer => Type::RawPointer,
            Ty::NonNull => Type::NonNull,
            Ty::Int(int) => Type::Int(int),
            Ty::Float(format) => Type::Float(format),
            Ty::MaybeNan(format) => Type::MaybeNan(format),
            Ty::Term(index) => return Err(index),
        })
    }
}

/// Whether all the function does is to call this method of a static with its own arguments, and give its result.
fn passes_on(function: &Function, method: &str) -> bool {
    let Ok(
        [
            Statement::Assign(pointer, Rvalue::StaticPointer(_)),
            Statement::Assign(address, Rvalue::AddressOf(place)),
            Statement::Call(given, Callee::Function(path, _, _), arguments),
            Statement::Return(result),
        ],
    ) = function.body.as_deref()
    else {
        return false;
    };
    let gives_it = match result {
        Operand::Copy(local) => local == given,
        Operand::Constant(_, ty) => *ty == Ty::Unit,
    };
    let mut own = arguments.iter().skip(1).enumerate();
    let address_of_pointer = place.pointer == Operand::Copy(*pointer)
        && pointer != address
        && place.projections.is_empty();
    let first_argument = arguments.first() == Some(&Operand::Copy(*address));
    path == method
        && gives_it
        && address_of_pointer
        && first_argument
        && arguments.len() == function.parameters + 1
        && own.all(|(index, it)| matches!(it, Operand::Copy(local) if *local == index))
}

/// The values of an item's parameters and terms. One with no value only matters if something uses it.
pub type Environment = Vec<Result<Id>>;

/// A path with `u64` for each `usize` in it and `i64` for each `isize`, but not for a part of a longer name.
fn path_in_rattle(path: &str) -> String {
    path.replace("impl-usize", "impl-u64")
        .replace("impl-isize", "impl-i64")
        .replace("-for-usize", "-for-u64")
        .replace("-for-isize", "-for-i64")
}

/// Where a witness's constant is.
pub enum Held {
    Static(String),
    Number(u64),
}

pub struct Types<'p> {
    pub program: &'p Program,
    types: Vec<Type>,
    /// How deeply each of these nests.
    nesting: Vec<usize>,
    ids: HashMap<Type, Id>,
    environments: HashMap<Id, Rc<Environment>>,
    /// What `in_rattle` found.
    same: HashMap<Id, Id>,
    pub(crate) layouts: HashMap<(Id, Abi), Rc<Layout>>,
    /// The types that have no layout here.
    pub(crate) hidden: HashSet<String>,
}

pub fn lookup(environment: &Environment, index: usize) -> Result<Id> {
    environment
        .get(index)
        .ok_or(format!("there is no term t{index}"))?
        .clone()
}

pub fn pick(environment: &Environment, indices: &[usize]) -> Result<Vec<Id>> {
    indices.iter().map(|&it| lookup(environment, it)).collect()
}

/// Adds the name of a type, whose parts are among these.
pub fn write_name(types: &[Type], ty: &Type, text: &mut String) {
    if text.len() > MAX_NAME {
        if !text.ends_with("..") {
            *text += "..";
        }
        return;
    }
    let part = |it: &Id| &types[it.0];
    match ty {
        Type::Unit => *text += "()",
        Type::Bool => *text += "bool",
        Type::Usize => *text += "usize",
        Type::Isize => *text += "isize",
        Type::RawPointer => *text += "raw_pointer",
        Type::NonNull => *text += "non_null",
        Type::Int(int) => *text += int.rust(),
        Type::Float(Format::F32) => *text += "f32",
        Type::Float(Format::F64) => *text += "f64",
        Type::MaybeNan(Format::F32) => *text += "maybe_nan_f32",
        Type::MaybeNan(Format::F64) => *text += "maybe_nan_f64",
        Type::Array(element, len) => {
            *text += "[";
            write_name(types, part(element), text);
            *text += &format!("; {len}]");
        }
        Type::Simd(lane, count) => {
            *text += "simd [";
            write_name(types, part(lane), text);
            *text += &format!("; {count}]");
        }
        Type::MaybeUninit(inner) => {
            *text += "maybe_uninit ";
            write_name(types, part(inner), text);
        }
        Type::Named(name, arguments) => {
            *text += name;
            write_names(types, arguments, text);
        }
        Type::Const(number) => *text += &number.to_string(),
        Type::Witness(name, arguments) => {
            *text += "impl ";
            *text += name;
            write_names(types, arguments, text);
        }
    }
}

pub fn write_names(types: &[Type], arguments: &[Id], text: &mut String) {
    for (index, &it) in arguments.iter().enumerate() {
        *text += if index == 0 { "<" } else { ", " };
        write_name(types, &types[it.0], text);
        // All of the others would end here too.
        if text.len() > MAX_NAME {
            break;
        }
    }
    if !arguments.is_empty() {
        *text += ">";
    }
}

impl<'p> Types<'p> {
    pub fn new(program: &'p Program) -> Self {
        Types {
            program,
            types: Vec::new(),
            nesting: Vec::new(),
            ids: HashMap::new(),
            environments: HashMap::new(),
            same: HashMap::new(),
            layouts: HashMap::new(),
            hidden: HashSet::new(),
        }
    }

    /// Refuses to lay out this type from now on, and so all code that reads, copies, measures or drops one. An address of one is as
    /// any other.
    pub fn hide(&mut self, path: &str) {
        if self.hidden.insert(path.into()) {
            // A cached layout may contain this type inside another aggregate.
            self.layouts.clear();
        }
    }

    /// Whether this type is opaque to a foreign binding.
    pub fn is_hidden(&self, id: Id) -> bool {
        matches!(self.get(id), Type::Named(path, _) if self.hidden.contains(path))
    }

    pub fn intern(&mut self, ty: Type) -> Id {
        if let Some(&id) = self.ids.get(&ty) {
            return id;
        }
        let id = Id(self.types.len());
        let parts = match &ty {
            Type::Array(inner, _) | Type::Simd(inner, _) | Type::MaybeUninit(inner) => {
                std::slice::from_ref(inner)
            }
            Type::Named(_, arguments) | Type::Witness(_, arguments) => arguments,
            _ => &[],
        };
        let deepest = parts.iter().map(|it| self.nesting[it.0]).max();
        self.nesting.push(deepest.map_or(0, |it| it + 1));
        self.types.push(ty.clone());
        self.ids.insert(ty, id);
        id
    }

    /// The one with this number, if there are so many.
    pub fn nth(&self, index: usize) -> Option<Id> {
        (index < self.types.len()).then_some(Id(index))
    }

    /// All types by their numbers, and the number of each.
    pub fn into_parts(self) -> (Vec<Type>, HashMap<Type, Id>) {
        (self.types, self.ids)
    }

    pub fn nests_too_deeply(&self, id: Id) -> bool {
        self.nesting[id.0] > MAX_NESTING
    }

    pub fn get(&self, id: Id) -> &Type {
        &self.types[id.0]
    }

    /// As MIR would write it, for people. Two types can share one, since it ends early if it gets too long.
    pub fn name(&self, id: Id) -> String {
        let mut text = String::new();
        write_name(&self.types, self.get(id), &mut text);
        text
    }

    pub fn names(&self, arguments: &[Id]) -> String {
        let mut text = String::new();
        write_names(&self.types, arguments, &mut text);
        text
    }

    /// The same for each two that Rattle takes for one, as it does `usize` and `u64`.
    pub fn in_rattle(&mut self, id: Id) -> Id {
        if let Some(&it) = self.same.get(&id) {
            return it;
        }
        let ty = match self.get(id).clone() {
            Type::Usize => Type::Int(Int::U64),
            Type::Isize => Type::Int(Int::I64),
            Type::Array(element, len) => Type::Array(self.in_rattle(element), len),
            Type::Simd(lane, count) => Type::Simd(self.in_rattle(lane), count),
            Type::MaybeUninit(inner) => Type::MaybeUninit(self.in_rattle(inner)),
            Type::Named(name, arguments) => Type::Named(
                path_in_rattle(&name),
                arguments.iter().map(|&it| self.in_rattle(it)).collect(),
            ),
            Type::Witness(name, arguments) => Type::Witness(
                path_in_rattle(&name),
                arguments.iter().map(|&it| self.in_rattle(it)).collect(),
            ),
            ty => ty,
        };
        let same = self.intern(ty);
        self.same.insert(id, same);
        same
    }

    /// Whether the program's allocator is Rattle's own heap, for which Rust's allocator stands in. One that does anything
    /// but pass its arguments on to the heap isn't, as it could have put a header before each block.
    pub fn has_own_heap(&self) -> bool {
        ["allocate", "allocate_zeroed", "reallocate", "deallocate"]
            .iter()
            .all(|name| {
                let function = self
                    .program
                    .functions
                    .get(&format!("global::extern-{name}"));
                // A program without it has no use for it.
                function.is_none_or(|it| passes_on(it, &format!("{HEAP}{name}")))
            })
    }

    pub fn resolve(&mut self, ty: Ty, environment: &Environment) -> Result<Id> {
        match ty.known() {
            Ok(it) => Ok(self.intern(it)),
            Err(term) => lookup(environment, term),
        }
    }

    /// An item's parameters, and then its terms.
    pub fn instantiate(
        &mut self,
        generics: &Generics,
        arguments: &[Id],
        depth: usize,
    ) -> Result<Environment> {
        if generics.parameters != arguments.len() {
            return Err("another number of generic arguments".into());
        }
        let mut environment = arguments.iter().map(|&it| Ok(it)).collect();
        self.add_terms(&generics.terms, &mut environment, depth);
        Ok(environment)
    }

    pub fn add_terms(&mut self, terms: &[Term], environment: &mut Environment, depth: usize) {
        self.add_after(terms, environment, depth, 0);
    }

    /// The terms an item resolves on its own, without allocating slots for
    /// its (possibly unknown) number of parameters.
    pub(crate) fn own_terms(&mut self, generics: &Generics) -> Environment {
        let mut environment = Vec::new();
        self.add_after(&generics.terms, &mut environment, 0, generics.parameters);
        environment
    }

    fn add_after(
        &mut self,
        terms: &[Term],
        environment: &mut Environment,
        depth: usize,
        offset: usize,
    ) {
        for term in terms {
            let value = self.term(term, environment, depth, offset);
            environment.push(value);
        }
    }

    /// The types of a function's parameters, and of its result.
    pub fn signature(&mut self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let (_, function) = self.program.function(path)?;
        let environment = self.instantiate(&function.generics, arguments, 0)?;
        let mut parameters = Vec::new();
        for &it in &function.locals[..function.parameters] {
            parameters.push(self.resolve(it, &environment)?);
        }
        Ok((parameters, self.resolve(function.result, &environment)?))
    }

    pub fn number(&self, id: Id) -> Result<u64> {
        match self.get(id) {
            Type::Const(number) => Ok(*number),
            _ => Err(format!("{} isn't a number", self.name(id))),
        }
    }

    fn simd(&self, lane: Id, count: u64) -> Result<Type> {
        let is_scalar = matches!(
            self.get(lane),
            Type::Bool | Type::Usize | Type::Isize | Type::Int(_) | Type::Float(_)
        );
        if is_scalar && count.is_power_of_two() {
            Ok(Type::Simd(lane, count))
        } else {
            let lane = self.name(lane);
            Err(format!("no translation for a vector of {count} {lane}"))
        }
    }

    fn term(
        &mut self,
        term: &Term,
        known: &Environment,
        depth: usize,
        offset: usize,
    ) -> Result<Id> {
        let at = |index: usize| {
            lookup(
                known,
                index
                    .checked_sub(offset)
                    .ok_or("unknown generic parameter")?,
            )
        };
        let ids = |indices: &[usize]| indices.iter().copied().map(at).collect::<Result<Vec<_>>>();
        let resolve = |types: &mut Self, ty: Ty| match ty.known() {
            Ok(it) => Ok(types.intern(it)),
            Err(index) => at(index),
        };
        let ty = match term {
            Term::Type(ty) => return resolve(self, *ty),
            Term::Const(number) => Type::Const(*number),
            Term::FixedArray(element, len) => Type::Array(resolve(self, *element)?, *len),
            Term::Array(element, len) => {
                let len = self.number(at(*len)?)?;
                Type::Array(at(*element)?, len)
            }
            Term::MaybeUninit(ty) => Type::MaybeUninit(resolve(self, *ty)?),
            Term::FixedSimd(lane, count) => {
                let lane = resolve(self, *lane)?;
                self.simd(lane, *count)?
            }
            Term::Simd(lane, count) => {
                let count = self.number(at(*count)?)?;
                self.simd(at(*lane)?, count)?
            }
            Term::Named(name, arguments) => Type::Named(name.clone(), ids(arguments)?),
            Term::Impl(name, arguments) => Type::Witness(name.clone(), ids(arguments)?),
            Term::Apply(witness, arguments) => {
                let witness = at(*witness)?;
                let Type::Witness(name, first) = self.get(witness).clone() else {
                    return Err(format!("{} isn't a witness", self.name(witness)));
                };
                Type::Witness(name, [first, ids(arguments)?].concat())
            }
            Term::Part(witness, index) => {
                return self.part(at(*witness)?, *index, depth + 1);
            }
        };
        Ok(self.intern(ty))
    }

    /// An impl with its arguments, and what its terms then are.
    fn implementation(
        &mut self,
        witness: Id,
        depth: usize,
    ) -> Result<(&'p crate::syntax::Impl, Rc<Environment>)> {
        let program = self.program;
        let Type::Witness(name, arguments) = self.get(witness).clone() else {
            return Err(format!("{} isn't a witness", self.name(witness)));
        };
        if depth > MAX_DEPTH {
            return Err(format!("the impl {name} nests too deeply"));
        }
        let it = program
            .impls
            .get(&name)
            .ok_or(format!("the impl {name} isn't in the input"))?;
        if let Some(environment) = self.environments.get(&witness) {
            return Ok((it, environment.clone()));
        }
        let environment = self
            .instantiate(&it.generics, &arguments, depth)
            .map_err(|error| format!("the impl {name}: {error}"))?;
        let transient = environment
            .iter()
            .any(|it| matches!(it, Err(error) if error.contains("nests too deeply")));
        let environment = Rc::new(environment);
        if !transient {
            self.environments.insert(witness, environment.clone());
        }
        Ok((it, environment))
    }

    /// A witness's `Self`, associated type or supertrait.
    pub fn part(&mut self, witness: Id, index: usize, depth: usize) -> Result<Id> {
        let (it, environment) = self.implementation(witness, depth)?;
        let part = it.parts.get(index);
        lookup(
            &environment,
            *part.ok_or(format!("{} has no part {index}", self.name(witness)))?,
        )
    }

    pub fn trait_of(&mut self, witness: Id) -> Result<&'p str> {
        Ok(&self.implementation(witness, 0)?.0.trait_name)
    }

    /// The function that a method is, with its arguments.
    pub fn method(
        &mut self,
        witness: Id,
        trait_name: &str,
        index: usize,
        more: &[Id],
    ) -> Result<(String, Vec<Id>)> {
        let (it, environment) = self.implementation(witness, 0)?;
        if it.trait_name != trait_name {
            return Err(format!("{} is of another trait", self.name(witness)));
        }
        let (name, own) = it
            .methods
            .get(index)
            .ok_or(format!("{} has no method {index}", self.name(witness)))?;
        Ok((name.clone(), [&pick(&environment, own)?[..], more].concat()))
    }

    pub fn constant(&mut self, witness: Id, trait_name: &str, index: usize) -> Result<Held> {
        let (it, _) = self.implementation(witness, 0)?;
        let Type::Witness(_, arguments) = self.get(witness).clone() else {
            unreachable!("only a witness has an impl");
        };
        if it.trait_name != trait_name {
            return Err(format!("{} is of another trait", self.name(witness)));
        }
        let argument = |parameter: usize| {
            arguments
                .get(parameter)
                .copied()
                .ok_or(format!("there is no parameter t{parameter}"))
        };
        match it.constants.get(index) {
            None => Err(format!("{} has no constant {index}", self.name(witness))),
            Some(ImplConstant::Static(name)) => Ok(Held::Static(name.clone())),
            Some(ImplConstant::Forwarded(parameter, trait_name, index)) => {
                self.constant(argument(*parameter)?, trait_name, *index)
            }
            Some(ImplConstant::Parameter(parameter)) => match self.get(argument(*parameter)?) {
                Type::Const(number) => Ok(Held::Number(*number)),
                _ => Err(format!("t{parameter} isn't a number")),
            },
        }
    }

    /// The field types of each variant of a struct or an enum.
    pub fn variants(&mut self, name: &str, arguments: &[Id]) -> Result<Vec<Vec<Id>>> {
        let definition = self
            .program
            .definitions
            .get(name)
            .ok_or(format!("the type {name} isn't in the input"))?;
        let environment = self
            .instantiate(&definition.generics, arguments, 0)
            .map_err(|error| format!("the type {name}: {error}"))?;
        let mut variants = Vec::new();
        for fields in &definition.variants {
            let fields: Result<Vec<Id>> = fields
                .iter()
                .map(|&it| self.resolve(it, &environment))
                .collect();
            variants.push(fields?);
        }
        Ok(variants)
    }
}
