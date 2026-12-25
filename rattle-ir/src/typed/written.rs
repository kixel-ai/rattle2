//! The types that signatures name, among those of the MIR.

use crate::interface::{self, Access, Signature};
use crate::surface::{STRING, Surface, VEC};
use crate::syntax::{Int, Program, Ty};
use crate::types::{Id, Result, Type, Types};

const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";
const OPTION: &str = "core::option::Option";
const RESULT: &str = "core::result::Result";

/// All types of a program, which may take a new one or not.
pub trait Known {
    fn program(&self) -> &Program;
    /// The number of a type. It fails if the program has none and nothing can add it.
    fn number_of(&mut self, ty: Type) -> Result<Id>;
}

impl Known for Types<'_> {
    fn program(&self) -> &Program {
        self.program
    }

    fn number_of(&mut self, ty: Type) -> Result<Id> {
        Ok(self.intern(ty))
    }
}

/// The type that a signature names. MIR doesn't say which one a reference leads to.
pub fn id_of(types: &mut impl Known, surface: &Surface) -> Result<Id> {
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
        Surface::Named { path, .. } => named(path, Vec::new()),
        Surface::String => named(STRING, Vec::new()),
        Surface::Vec(element) => {
            let element = id_of(types, element)?;
            let global = types.number_of(named(GLOBAL, Vec::new()))?;
            let witness = Type::Witness(GLOBAL_ALLOCATOR.into(), Vec::new());
            let witness = types.number_of(witness)?;
            named(VEC, vec![element, global, witness])
        }
        Surface::Option(it) => named(OPTION, vec![id_of(types, it)?]),
        Surface::Result(ok, err) => named(RESULT, vec![id_of(types, ok)?, id_of(types, err)?]),
        Surface::Tuple(fields) => {
            let path = tuple(types.program(), fields.len()).ok_or_else(refused)?;
            let fields = fields.iter().map(|it| id_of(types, it));
            Type::Named(path, fields.collect::<Result<_>>()?)
        }
        Surface::Array { element, len } => Type::Array(id_of(types, element)?, *len),
        _ => return Err(refused()),
    };
    types.number_of(ty)
}

/// The path of a tuple with this many fields, if the program has one: the one type that the compiler made and that just has its
/// generic arguments.
fn tuple(program: &Program, count: usize) -> Option<String> {
    let fields: Vec<Ty> = (0..count).map(Ty::Term).collect();
    let all = program.definitions.iter();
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

/// A type in a signature, as `read` gives it. That has no rule for a `&Vec` or a `&String`, since Rust has a slice for either, but
/// JavaScript has the whole value.
pub fn whole(
    ty: &interface::Type,
    read: impl Fn(&interface::Type) -> Result<Surface>,
) -> Result<Surface> {
    match ty {
        interface::Type::Reference {
            access: Access::Shared,
            target,
            ..
        } if [Some(VEC), Some(STRING)].contains(&target.path()) => Ok(Surface::Reference {
            lifetime: None,
            is_mut: false,
            target: Box::new(read(target)?),
        }),
        _ => read(ty),
    }
}

/// Refuses what a caller would have to prove.
pub fn check(signature: &Signature, is_of_vec: bool) -> Result<()> {
    if signature.is_unsafe {
        return Err("it is `unsafe`".into());
    }
    match (&signature.generics[..], is_of_vec) {
        ([], false) => {}
        ([it], true) if it == "T" => {}
        ([], true) => return Err("it isn't generic, and so not for a `Vec` of anything".into()),
        ([it, ..], _) => {
            return Err(format!(
                "no translation for its generic parameter or bound `{it}`"
            ));
        }
    }
    for clause in &signature.clauses {
        match clause.as_str() {
            // Rattle proved that the function keeps to these.
            "ensures" | "total_if" | "panics_only_if" => {}
            _ => return Err(format!("it has a `{clause}`, which nothing here checks")),
        }
    }
    Ok(())
}
