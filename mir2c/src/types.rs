//! Types with nothing generic left, and how C sees them.

use crate::syntax::{Program, Term, Ty};
use std::collections::HashMap;
use std::rc::Rc;

/// Rattle lays types out for x86-64, whose pointers have 8 bytes. The C refuses to compile for another size.
const POINTER_BYTES: u64 = 8;

const MAX_BYTES: u64 = 1 << 46;

/// Rattle's default `--max-type-depth`.
const MAX_DEPTH: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Unit,
    Bool,
    Usize,
    Pointer,
    Int(u32),
    Struct(Rc<Struct>),
    /// Only in memory. No local is one.
    Array(Rc<Type>, u64),
}

#[derive(Debug, PartialEq)]
pub struct Struct {
    pub c_name: String,
    /// Each with its offset in memory.
    pub fields: Vec<(Type, u64)>,
    size: u64,
    align: u64,
}

impl Type {
    /// A number is always unsigned here, and `()` and a `bool` are a byte.
    pub fn c(&self) -> Result<String, String> {
        Ok(match self {
            Type::Unit | Type::Bool => "uint8_t".into(),
            Type::Usize => "uint64_t".into(),
            Type::Pointer => "unsigned char *".into(),
            Type::Int(bits) => format!("uint{bits}_t"),
            Type::Struct(it) => {
                for (field, _) in &it.fields {
                    field.c()?;
                }
                format!("struct {}", it.c_name)
            }
            Type::Array(..) => return Err("no translation for an array outside memory".into()),
        })
    }

    pub fn is_integer(&self) -> bool {
        matches!(self, Type::Usize | Type::Int(_))
    }

    /// Its size and alignment in memory.
    pub fn layout(&self) -> (u64, u64) {
        match self {
            Type::Unit => (0, 1),
            Type::Bool => (1, 1),
            Type::Usize | Type::Pointer => (POINTER_BYTES, POINTER_BYTES),
            Type::Int(bits) => (*bits as u64 / 8, *bits as u64 / 8),
            Type::Struct(it) => (it.size, it.align),
            Type::Array(element, len) => (element.layout().0 * len, element.layout().1),
        }
    }

    /// For the name of an instance.
    pub fn spelling(&self) -> String {
        match self {
            Type::Unit => "unit".into(),
            Type::Bool => "bool".into(),
            Type::Usize => "usize".into(),
            Type::Pointer => "pointer".into(),
            Type::Int(bits) => format!("u{bits}"),
            Type::Struct(it) => it.c_name.clone(),
            Type::Array(element, len) => format!("{}x{len}", element.spelling()),
        }
    }
}

/// The C name of each item, which no other item may share.
#[derive(Default)]
pub struct Names {
    owners: HashMap<String, String>,
}

impl Names {
    pub fn claim(&mut self, item: &str, arguments: &[Type]) -> Result<String, String> {
        let mut identity = item.to_string();
        for argument in arguments {
            identity += &format!("__{}", argument.spelling());
        }
        let c_name = identity
            .replace("::", "_")
            .replace(|c: char| !c.is_ascii_alphanumeric(), "_");
        let owner = self
            .owners
            .entry(c_name.clone())
            .or_insert(identity.clone());
        if *owner == identity {
            Ok(c_name)
        } else {
            Err(format!("{owner} and {identity} are both {c_name} in C"))
        }
    }
}

/// The struct types in use, each after those that it holds.
#[derive(Default)]
pub struct Types {
    pub structs: Vec<Rc<Struct>>,
}

impl Types {
    /// Works out an item's terms, after its arguments.
    pub fn terms(
        &mut self,
        program: &Program,
        names: &mut Names,
        arguments: Vec<Type>,
        terms: &[Term],
        depth: usize,
    ) -> Result<Vec<Type>, String> {
        let mut known = arguments;
        for term in terms {
            let ty = match term {
                Term::Array(element, len) => {
                    let element = resolve(*element, &known)?;
                    // Less than half of the address space, so no sum of offsets can wrap.
                    match element.layout().0.checked_mul(*len) {
                        Some(0..MAX_BYTES) => Type::Array(Rc::new(element), *len),
                        _ => {
                            return Err(format!(
                                "no translation for an array of {len}, which is too large"
                            ));
                        }
                    }
                }
                Term::Type(ty) => resolve(*ty, &known)?,
                Term::Named(name, arguments) => {
                    let arguments = pick(arguments, &known)?;
                    self.instance(program, names, name, arguments, depth + 1)?
                }
            };
            known.push(ty);
        }
        Ok(known)
    }

    fn instance(
        &mut self,
        program: &Program,
        names: &mut Names,
        name: &str,
        arguments: Vec<Type>,
        depth: usize,
    ) -> Result<Type, String> {
        let definition = program
            .structs
            .get(name)
            .ok_or(format!("the type {name} isn't in the input"))?;
        if arguments.len() != definition.generics.parameters {
            return Err(format!("the type {name} has another number of arguments"));
        }
        if depth > MAX_DEPTH {
            return Err(format!("the type {name} nests too deeply"));
        }
        let c_name = names.claim(name, &arguments)?;
        let known = self.terms(program, names, arguments, &definition.generics.terms, depth)?;

        // Without a `repr`, which the parser refuses, fields lie in order, as in `Layout/Rules.antt`.
        let (mut fields, mut end, mut align) = (Vec::new(), 0u64, 1);
        for ty in &definition.fields {
            let field = resolve(*ty, &known)?;
            let (field_size, field_align) = field.layout();
            let offset = end.next_multiple_of(field_align);
            fields.push((field, offset));
            end = offset + field_size;
            align = align.max(field_align);
        }
        let it = Rc::new(Struct {
            c_name,
            fields,
            size: end.next_multiple_of(align),
            align,
        });
        if !self.structs.contains(&it) {
            self.structs.push(it.clone());
        }
        Ok(Type::Struct(it))
    }
}

pub fn resolve(ty: Ty, known: &[Type]) -> Result<Type, String> {
    Ok(match ty {
        Ty::Unit => Type::Unit,
        Ty::Bool => Type::Bool,
        Ty::Usize => Type::Usize,
        Ty::Pointer => Type::Pointer,
        Ty::Int(bits) => Type::Int(bits),
        Ty::Term(index) => known
            .get(index)
            .ok_or(format!("there is no term t{index}"))?
            .clone(),
    })
}

pub fn pick(indices: &[usize], known: &[Type]) -> Result<Vec<Type>, String> {
    indices
        .iter()
        .map(|&index| resolve(Ty::Term(index), known))
        .collect()
}
