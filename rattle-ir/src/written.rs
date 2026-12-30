//! The types that signatures name, among those of the MIR.

use crate::interface::{self, Access, NON_ZERO, OPTION, RANGE, RESULT, Signature};
use crate::surface::{STRING, Surface, VEC};
use crate::syntax::{Int, Ty};
use crate::types::{Id, Result, Type, Types};

const GLOBAL: &str = "alloc::alloc::Global";
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::impl-Allocator-for-Global";
const MAYBE_UNINIT: &str = "core::mem::maybe_uninit::MaybeUninit";
const NON_NULL: &str = "core::ptr::NonNull";
/// How the `impl` of an integer that a `NonZero` can have starts.
const INTEGER_FOR: &str = "core::num::nonzero::impl-Integer-for-";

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

/// The type that a signature names. MIR doesn't say which one a reference leads to.
pub fn id_of(types: &mut Types, surface: &Surface) -> Result<Id> {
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
        Surface::NonZero(name) => {
            let number = id_of(types, &Surface::Scalar(name.clone()))?;
            let witness = Type::Witness(format!("{INTEGER_FOR}{name}"), Vec::new());
            let witness = types.intern(witness);
            named(NON_ZERO, vec![number, witness])
        }
        Surface::Range(it) => named(RANGE, vec![id_of(types, it)?]),
        Surface::Named { path, .. } => named(path, Vec::new()),
        Surface::Unit => Type::Unit,
        Surface::Str { .. } => named(interface::STR, vec![]),
        Surface::Slice {
            is_mut, element, ..
        } => {
            let path = if *is_mut {
                interface::MUT_SLICE
            } else {
                interface::SLICE
            };
            named(path, vec![id_of(types, element)?])
        }
        Surface::String => named(STRING, Vec::new()),
        Surface::Vec(element) => {
            let element = id_of(types, element)?;
            let global = types.intern(named(GLOBAL, Vec::new()));
            let witness = Type::Witness(GLOBAL_ALLOCATOR.into(), Vec::new());
            let witness = types.intern(witness);
            named(VEC, vec![element, global, witness])
        }
        Surface::Option(it) => named(OPTION, vec![id_of(types, it)?]),
        Surface::Result(ok, err) => named(RESULT, vec![id_of(types, ok)?, id_of(types, err)?]),
        Surface::Tuple(fields) => {
            let path = tuple(types, fields.len()).ok_or_else(refused)?;
            let fields = fields.iter().map(|it| id_of(types, it));
            Type::Named(path, fields.collect::<Result<_>>()?)
        }
        Surface::Array { element, len } => Type::Array(id_of(types, element)?, *len),
        _ => return Err(refused()),
    };
    Ok(types.intern(ty))
}

/// Whether the compiler made this type, such as a tuple. The path of any crate's own starts with that crate, also if its name is alike.
pub fn is_generated(path: &str) -> bool {
    path.starts_with("generated_") && !path.contains("::")
}

/// Has the type table name what a signature writes, and each part of it. MIR has just an address for a reference, and may never name
/// what a function only passes on.
pub fn intern(types: &mut Types, written: &interface::Type) -> Option<Id> {
    resolve(written, &mut |ty| {
        // MIR's instance has a witness too, for each bound, and the program lacks what it never uses.
        let is_whole = match &ty {
            Type::Named(path, all) if !all.is_empty() => (types.program.definitions.get(path))
                .is_some_and(|it| it.generics.parameters == all.len()),
            _ => true,
        };
        is_whole.then(|| types.intern(ty))
    })
}

/// The type that a signature writes, from what `id` gives for it and for each part. There is none for what has no layout by itself, as a
/// parameter or a `dyn`.
pub fn resolve(written: &interface::Type, id: &mut dyn FnMut(Type) -> Option<Id>) -> Option<Id> {
    use interface::Type as Of;
    let ty = match written {
        Of::Scalar(name) => match name.as_str() {
            "bool" => Type::Bool,
            "usize" => Type::Usize,
            "isize" => Type::Isize,
            name => Type::Int(NUMBERS.into_iter().find(|it| it.rust() == name)?),
        },
        Of::Float(format) => Type::Float(*format),
        Of::MaybeNan(format) => Type::MaybeNan(*format),
        Of::Unit => Type::Unit,
        Of::Pointer { .. } => Type::RawPointer,
        Of::Reference { .. } => Type::NonNull,
        Of::MaybeUninit(inner) => Type::MaybeUninit(resolve(inner, id)?),
        Of::Array(inner, len) => match **len {
            Of::Number(len) => Type::Array(resolve(inner, id)?, len),
            _ => return None,
        },
        Of::Named { path, .. } if path == NON_NULL => Type::NonNull,
        Of::Named {
            path, arguments, ..
        } if path == MAYBE_UNINIT => Type::MaybeUninit(resolve(arguments.first()?, id)?),
        Of::Named {
            path, arguments, ..
        } => {
            // Each part gets its name, even where the program lacks the whole.
            let all: Vec<_> = (arguments.iter()).map(|it| resolve(it, id)).collect();
            let all: Vec<Id> = all.into_iter().collect::<Option<_>>()?;
            Type::Named(path.clone(), all)
        }
        _ => return None,
    };
    id(ty)
}

/// The path of a tuple with this many fields, if the program has one: the one type that the compiler made and that just has its
/// generic arguments.
fn tuple(types: &Types, count: usize) -> Option<String> {
    let fields: Vec<Ty> = (0..count).map(Ty::Term).collect();
    let all = types.program.definitions.iter();
    let mut all = all.filter(|(path, it)| {
        is_generated(path) && it.generics.parameters == count && it.variants == [fields.clone()]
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
            "requires" | "requires*" => {
                return Err(format!("it has a `{clause}`, which nothing here checks"));
            }
            _ => {
                return Err(format!(
                    "it has a `{clause}`, and there is no translation for its `{clause}`"
                ));
            }
        }
    }
    Ok(())
}
