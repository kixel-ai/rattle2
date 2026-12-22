//! Types with nothing generic left, and how C sees them.

use crate::syntax::{Length, Program, Term, Ty};
use std::collections::HashMap;
use std::rc::Rc;

/// Rattle lays types out for x86-64, whose pointers have 8 bytes. The C refuses to compile for another size.
const POINTER_BYTES: u64 = 8;

/// The most that one type may have, so that no sum of offsets can wrap.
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
    Array(Rc<Array>),
    /// An argument that is a number, which has no values.
    Const(u64),
}

#[derive(Debug, PartialEq)]
pub struct Struct {
    pub c_name: String,
    /// Each with its offset in memory.
    pub fields: Vec<(Type, u64)>,
    size: u64,
    align: u64,
}

/// C can't assign an array, so this is a struct with one in it.
#[derive(Debug, PartialEq)]
pub struct Array {
    pub c_name: String,
    pub element: Type,
    pub len: u64,
}

impl Type {
    /// A number is always unsigned here, and `()` and a `bool` are a byte.
    pub fn c(&self) -> Result<String, String> {
        Ok(match self {
            Type::Unit | Type::Bool => "uint8_t".into(),
            Type::Usize => "uint64_t".into(),
            Type::Pointer => "unsigned char *".into(),
            Type::Int(bits) => format!("uint{bits}_t"),
            Type::Struct(it) => format!("struct {}", it.c_name),
            Type::Array(it) => format!("struct {}", it.c_name),
            Type::Const(number) => return Err(format!("the number {number} isn't a type")),
        })
    }

    pub fn is_integer(&self) -> bool {
        matches!(self, Type::Usize | Type::Int(_))
    }

    /// Its size and alignment in memory.
    pub fn layout(&self) -> (u64, u64) {
        match self {
            Type::Unit | Type::Const(_) => (0, 1),
            Type::Bool => (1, 1),
            Type::Usize | Type::Pointer => (POINTER_BYTES, POINTER_BYTES),
            Type::Int(bits) => (*bits as u64 / 8, *bits as u64 / 8),
            Type::Struct(it) => (it.size, it.align),
            Type::Array(it) => (it.element.layout().0 * it.len, it.element.layout().1),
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
            Type::Array(it) => it.c_name.clone(),
            Type::Const(number) => number.to_string(),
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
        let spellings: Vec<String> = arguments.iter().map(Type::spelling).collect();
        // No name has a tab, so `T<u8>` is never taken for an item called `T__u8`.
        let identity = [&[item.to_string()], &spellings[..]].concat().join("\t");
        let c_name = identity
            .replace('\t', "__")
            .replace("::", "_")
            .replace(|c: char| !c.is_ascii_alphanumeric(), "_");
        let owner = self
            .owners
            .entry(c_name.clone())
            .or_insert(identity.clone());
        if *owner == identity {
            Ok(c_name)
        } else {
            Err(format!("two items are both {c_name} in C"))
        }
    }

    /// Works out an item's terms, after its arguments.
    pub fn terms(
        &mut self,
        program: &Program,
        arguments: Vec<Type>,
        terms: &[Term],
        depth: usize,
    ) -> Result<Vec<Type>, String> {
        let mut known = arguments;
        for term in terms {
            let ty = match term {
                Term::Type(ty) => resolve(*ty, &known)?,
                Term::Const(number) => Type::Const(*number),
                Term::Array(element, length) => {
                    self.array(resolve(*element, &known)?, *length, &known)?
                }
                Term::Named(name, arguments) => {
                    let arguments = pick(arguments, &known)?;
                    self.instance(program, name, arguments, depth + 1)?
                }
            };
            if ty.layout().0 > MAX_BYTES {
                return Err(format!("no translation for a type as large as {ty:?}"));
            }
            known.push(ty);
        }
        Ok(known)
    }

    fn array(&mut self, element: Type, length: Length, known: &[Type]) -> Result<Type, String> {
        let len = match length {
            Length::Known(len) => len,
            Length::Term(index) => match resolve(Ty::Term(index), known)? {
                Type::Const(len) => len,
                other => return Err(format!("the length {other:?} isn't a number")),
            },
        };
        let is_small = element
            .layout()
            .0
            .checked_mul(len)
            .is_some_and(|it| it <= MAX_BYTES);
        // C has no empty arrays.
        if len == 0 || !is_small {
            return Err(format!("no translation for an array of {len}"));
        }
        let c_name = self.claim("array", &[Type::Const(len), element.clone()])?;
        Ok(Type::Array(Rc::new(Array {
            c_name,
            element,
            len,
        })))
    }

    fn instance(
        &mut self,
        program: &Program,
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
        let c_name = self.claim(name, &arguments)?;
        let known = self.terms(program, arguments, &definition.generics.terms, depth)?;

        // As in `Layout/Rules.antt`: each field goes to the next offset that it can have.
        let mut fields = Vec::new();
        for ty in &definition.fields {
            fields.push((resolve(*ty, &known)?, 0));
        }
        let (mut end, mut align) = (0u64, 1);
        for &index in &definition.order {
            let (field, offset) = &mut fields[index];
            let (field_size, field_align) = field.layout();
            *offset = end.next_multiple_of(field_align);
            end = *offset + field_size;
            align = align.max(field_align);
        }
        Ok(Type::Struct(Rc::new(Struct {
            c_name,
            fields,
            size: end.next_multiple_of(align),
            align,
        })))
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
