//! Types and witnesses with nothing generic left. `logic/semantics/language/src/Types.antt` in Rattle has the rules.

use crate::layout::{Layout, Width};
use crate::syntax::{Format, Generics, ImplConstant, Int, Program, Term, Ty};
use std::collections::HashMap;
use std::rc::Rc;

pub type Result<T> = std::result::Result<T, String>;

/// Rattle's default `--max-type-depth`.
const MAX_DEPTH: usize = 128;

/// A type, a number or a witness. Two are equal only if they are the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(usize);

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

/// The values of an item's parameters and terms. One with no value only matters if something uses it.
pub type Environment = Vec<Result<Id>>;

/// Where a witness's constant is.
pub enum Held {
    Static(String),
    Number(u64),
}

pub struct Types<'p> {
    pub program: &'p Program,
    types: Vec<Type>,
    ids: HashMap<Type, Id>,
    environments: HashMap<Id, Rc<Environment>>,
    pub(crate) layouts: HashMap<(Id, Width), Rc<Layout>>,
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

impl<'p> Types<'p> {
    pub fn new(program: &'p Program) -> Self {
        Types {
            program,
            types: Vec::new(),
            ids: HashMap::new(),
            environments: HashMap::new(),
            layouts: HashMap::new(),
        }
    }

    pub fn intern(&mut self, ty: Type) -> Id {
        if let Some(&id) = self.ids.get(&ty) {
            return id;
        }
        let id = Id(self.types.len());
        self.types.push(ty.clone());
        self.ids.insert(ty, id);
        id
    }

    pub fn get(&self, id: Id) -> &Type {
        &self.types[id.0]
    }

    /// As MIR would write it.
    pub fn name(&self, id: Id) -> String {
        match self.get(id) {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Usize => "usize".into(),
            Type::Isize => "isize".into(),
            Type::RawPointer => "raw_pointer".into(),
            Type::NonNull => "non_null".into(),
            Type::Int(int) => int.rust().into(),
            Type::Float(Format::F32) => "f32".into(),
            Type::Float(Format::F64) => "f64".into(),
            Type::MaybeNan(Format::F32) => "maybe_nan_f32".into(),
            Type::MaybeNan(Format::F64) => "maybe_nan_f64".into(),
            Type::Array(element, len) => format!("[{}; {len}]", self.name(*element)),
            Type::Simd(lane, count) => format!("simd [{}; {count}]", self.name(*lane)),
            Type::MaybeUninit(inner) => format!("maybe_uninit {}", self.name(*inner)),
            Type::Named(name, arguments) => format!("{name}{}", self.names(arguments)),
            Type::Const(number) => number.to_string(),
            Type::Witness(name, arguments) => format!("impl {name}{}", self.names(arguments)),
        }
    }

    pub fn names(&self, arguments: &[Id]) -> String {
        if arguments.is_empty() {
            return String::new();
        }
        let names: Vec<String> = arguments.iter().map(|&it| self.name(it)).collect();
        format!("<{}>", names.join(", "))
    }

    pub fn resolve(&mut self, ty: Ty, environment: &Environment) -> Result<Id> {
        let ty = match ty {
            Ty::Unit => Type::Unit,
            Ty::Bool => Type::Bool,
            Ty::Usize => Type::Usize,
            Ty::Isize => Type::Isize,
            Ty::RawPointer => Type::RawPointer,
            Ty::NonNull => Type::NonNull,
            Ty::Int(int) => Type::Int(int),
            Ty::Float(format) => Type::Float(format),
            Ty::MaybeNan(format) => Type::MaybeNan(format),
            Ty::Term(index) => return lookup(environment, index),
        };
        Ok(self.intern(ty))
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
        for term in terms {
            let value = self.term(term, environment, depth);
            environment.push(value);
        }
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

    fn term(&mut self, term: &Term, known: &Environment, depth: usize) -> Result<Id> {
        let ty = match term {
            Term::Type(ty) => return self.resolve(*ty, known),
            Term::Const(number) => Type::Const(*number),
            Term::FixedArray(element, len) => Type::Array(self.resolve(*element, known)?, *len),
            Term::Array(element, len) => {
                let len = self.number(lookup(known, *len)?)?;
                Type::Array(lookup(known, *element)?, len)
            }
            Term::MaybeUninit(ty) => Type::MaybeUninit(self.resolve(*ty, known)?),
            Term::FixedSimd(lane, count) => {
                let lane = self.resolve(*lane, known)?;
                self.simd(lane, *count)?
            },
            Term::Simd(lane, count) => {
                let count = self.number(lookup(known, *count)?)?;
                self.simd(lookup(known, *lane)?, count)?
            }
            Term::Named(name, arguments) => Type::Named(name.clone(), pick(known, arguments)?),
            Term::Impl(name, arguments) => Type::Witness(name.clone(), pick(known, arguments)?),
            Term::Apply(witness, arguments) => {
                let witness = lookup(known, *witness)?;
                let Type::Witness(name, first) = self.get(witness).clone() else {
                    return Err(format!("{} isn't a witness", self.name(witness)));
                };
                Type::Witness(name, [first, pick(known, arguments)?].concat())
            }
            Term::Part(witness, index) => {
                return self.part(lookup(known, *witness)?, *index, depth + 1);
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
        let environment = Rc::new(environment);
        self.environments.insert(witness, environment.clone());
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
        Ok((
            name.clone(),
            [&pick(&environment, own)?[..], more].concat(),
        ))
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
