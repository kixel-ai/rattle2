//! The API of a proven crate, as each generator reads it: what safe Rust can call of the crate that `mir2rs` makes, with
//! no language's names or calling convention decided yet.
//!
//! Every item keeps its Rust path, so a generator names it by its own rule and refuses it by that name.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// What one library exports.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Api {
    pub records: Vec<Record>,
    pub enums: Vec<Enum>,
    pub objects: Vec<Object>,
    pub functions: Vec<Function>,
    /// The crates that items belong to, each after every crate it depends on.
    pub crates: Vec<String>,
}

impl Api {
    /// The path of an exported record, enum or object, which its names come from.
    pub fn path(&self, ty: &Type) -> Option<&Path> {
        match ty {
            Type::Record(i) => Some(&self.records[*i].path),
            Type::Enum(i) => Some(&self.enums[*i].path),
            Type::Object(i) => Some(&self.objects[*i].path),
            _ => None,
        }
    }

    /// The same, but for every doc comment.
    pub fn without_docs(&self) -> Self {
        let mut api = self.clone();
        let plain = |variants: &mut Vec<Variant>| {
            for it in variants {
                it.docs.clear();
                it.fields.iter_mut().for_each(|it| it.docs.clear());
            }
        };
        let quiet = |functions: &mut Vec<Function>| {
            functions.iter_mut().for_each(|it| it.docs.clear());
        };
        for it in &mut api.records {
            it.docs.clear();
            it.fields.iter_mut().for_each(|it| it.docs.clear());
            quiet(&mut it.methods);
        }
        for it in &mut api.enums {
            it.docs.clear();
            plain(&mut it.variants);
            quiet(&mut it.methods);
        }
        for it in &mut api.objects {
            it.docs.clear();
            plain(&mut it.variants);
            quiet(&mut it.methods);
        }
        quiet(&mut api.functions);
        api
    }

    /// Every function, with the type that it is a method of.
    pub fn all(&self) -> impl Iterator<Item = (Option<Type>, &Function)> {
        let records = (self.records.iter().enumerate())
            .flat_map(|(i, r)| r.methods.iter().map(move |f| (Some(Type::Record(i)), f)));
        let enums = (self.enums.iter().enumerate())
            .flat_map(|(i, e)| e.methods.iter().map(move |f| (Some(Type::Enum(i)), f)));
        let objects = (self.objects.iter().enumerate())
            .flat_map(|(i, o)| o.methods.iter().map(move |f| (Some(Type::Object(i)), f)));
        records
            .chain(enums)
            .chain(objects)
            .chain(self.functions.iter().map(|f| (None, f)))
    }

    /// Each object whose handle a call borrows or moves as it lifts a value of `ty`, into `out`: its own, and those that its
    /// records and enums hold. `seen` holds the records and enums already walked, as `(is_enum, index)`.
    pub fn handles(&self, ty: &Type, out: &mut Vec<usize>, seen: &mut Vec<(bool, usize)>) {
        match ty {
            Type::Object(i) => out.push(*i),
            Type::Option(inner) | Type::Ref(_, inner) | Type::List(_, inner) => {
                self.handles(inner, out, seen)
            }
            Type::Result(ok, err) => {
                self.handles(ok, out, seen);
                self.handles(err, out, seen);
            }
            Type::Tuple(elements) => elements.iter().for_each(|ty| self.handles(ty, out, seen)),
            Type::Record(i) if !seen.contains(&(false, *i)) => {
                seen.push((false, *i));
                (self.records[*i].fields.iter()).for_each(|f| self.handles(&f.ty, out, seen));
            }
            Type::Enum(i) if !seen.contains(&(true, *i)) => {
                seen.push((true, *i));
                (self.enums[*i].variants.iter().flat_map(|v| &v.fields))
                    .for_each(|f| self.handles(&f.ty, out, seen));
            }
            _ => {}
        }
    }

    /// Whether a shared borrow may cross as a copy of what it leads to, if no longer loan needs its place.
    pub fn auto_copy(&self, ty: &Type) -> bool {
        match ty {
            Type::Record(i) => self.records[*i].traits.auto_copy(),
            Type::Enum(i) => self.enums[*i].traits.auto_copy(),
            Type::Object(i) => self.objects[*i].copy && !self.objects[*i].traits.borrows,
            Type::List(Collection::Array(_), inner) | Type::Option(inner) => self.auto_copy(inner),
            Type::Tuple(fields) => fields.iter().all(|ty| self.auto_copy(ty)),
            Type::Result(ok, err) => self.auto_copy(ok) && self.auto_copy(err),
            Type::Unit
            | Type::Bool
            | Type::Int(_)
            | Type::U128
            | Type::I128
            | Type::F32
            | Type::F64
            | Type::Array(_) => true,
            _ => false,
        }
    }

    /// Whether a shared parameter can borrow a caller's value just for this call.
    pub fn call_view(&self, function: &Function, n: usize) -> bool {
        let Type::Ref(Mutability::Not, inner) = &function.params[n].ty else {
            return false;
        };
        if function
            .slots()
            .any(|(_, loan)| loan.lenders.contains(&Arg::Param(n)))
        {
            return false;
        }
        match &**inner {
            Type::Str | Type::Slice => true,
            Type::Record(_) | Type::List(Collection::Slice, _) => {
                !self.auto_copy(inner) && self.view_value(inner, &mut HashSet::new())
            }
            _ => false,
        }
    }

    /// Whether all of a value can be read without moving a handle, borrowing hidden storage or running foreign code.
    fn view_value(&self, ty: &Type, seen: &mut HashSet<(bool, usize)>) -> bool {
        match ty {
            Type::Record(i) => {
                let record = &self.records[*i];
                !record.traits.borrows
                    && (!seen.insert((false, *i))
                        || record.fields.iter().all(|f| self.view_value(&f.ty, seen)))
            }
            Type::Enum(i) => {
                let e = &self.enums[*i];
                !e.traits.borrows
                    && (!seen.insert((true, *i))
                        || (e.variants.iter().flat_map(|v| &v.fields))
                            .all(|f| self.view_value(&f.ty, seen)))
            }
            Type::List(_, t) | Type::Option(t) => self.view_value(t, seen),
            Type::Result(ok, err) => self.view_value(ok, seen) && self.view_value(err, seen),
            Type::Tuple(parts) => parts.iter().all(|t| self.view_value(t, seen)),
            Type::String | Type::Vec => true,
            Type::Object(_) => false,
            _ => self.auto_copy(ty),
        }
    }

    /// Whether a value of `ty` holds a float anywhere. A language that compares it itself must then use IEEE `==`, as Rust
    /// does: NaN isn't equal to itself, and -0.0 is equal to 0.0.
    pub fn holds_float(&self, ty: &Type) -> bool {
        self.floats(ty, &mut HashSet::new())
    }

    fn floats(&self, ty: &Type, seen: &mut HashSet<(bool, usize)>) -> bool {
        match ty {
            Type::F32 | Type::F64 => true,
            Type::Option(inner) | Type::Ref(_, inner) | Type::List(_, inner) => {
                self.floats(inner, seen)
            }
            Type::Result(ok, err) => self.floats(ok, seen) || self.floats(err, seen),
            Type::Tuple(elements) => elements.iter().any(|e| self.floats(e, seen)),
            // A type already seen is being looked through, so it adds nothing new.
            Type::Record(i) => {
                seen.insert((false, *i))
                    && (self.records[*i].fields.iter()).any(|f| self.floats(&f.ty, seen))
            }
            Type::Enum(i) => {
                seen.insert((true, *i))
                    && (self.enums[*i].variants.iter())
                        .flat_map(|v| &v.fields)
                        .any(|f| self.floats(&f.ty, seen))
            }
            _ => false,
        }
    }

    /// Whether a call may make a value that isn't `Send`. A binding with a loop then wakes that value's thread to free it.
    pub fn unsent(&self) -> bool {
        self.objects.iter().any(|o| !o.send)
    }
}

/// A Rust path from its crate on, such as `["slab", "Cache", "push"]`.
pub type Path = Vec<String>;

/// A struct whose fields are all `pub`, or a `Copy` type that C can't see inside: a value, copied across.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Record {
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub fields: Vec<Field>,
    /// Whether its fields are positional, named `0`, `1`, ...
    pub tuple: bool,
    pub methods: Vec<Function>,
    pub traits: Traits,
    /// For a `Copy` type with private fields, which has no `fields`: its bytes, which only Rust reads or writes.
    pub opaque: Option<Opaque>,
}

/// A `Copy` type held as its bytes, which every language copies and none reads. It has no padding.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opaque {
    /// The size and alignment that Rattle's layout gives it, which the glue asserts of Rust's.
    pub size: u64,
    pub align: u64,
}

impl Opaque {
    /// Whether it fits a 64-bit word, in which a language may hold it with no allocation.
    pub fn word(&self) -> bool {
        self.size <= 8
    }

    /// The bytes of each unit its C struct holds it in, by its alignment, at most 8.
    pub fn unit(&self) -> u64 {
        self.align.clamp(1, 8)
    }

    /// How many units its C struct holds: at least one, as C has no empty struct.
    pub fn units(&self) -> u64 {
        self.size.div_ceil(self.unit()).max(1)
    }

    /// How many 64-bit words hold its C struct.
    pub fn words(&self) -> u64 {
        (self.units() * self.unit()).div_ceil(8)
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Field {
    /// Its Rust name: a number for a positional field.
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub ty: Type,
}

/// An enum: a value, copied across. Without fields in any variant, it is a plain enumeration.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Enum {
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub variants: Vec<Variant>,
    pub methods: Vec<Function>,
    pub traits: Traits,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Variant {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    /// Its discriminant, for an enum without fields.
    pub discriminant: i128,
    pub fields: Vec<Field>,
    pub tuple: bool,
}

impl Enum {
    /// Whether no variant has fields.
    pub fn plain(&self) -> bool {
        self.variants.iter().all(|v| v.fields.is_empty())
    }
}

/// Any other type: a handle to a value that the foreign side never sees inside, shared behind an `Arc`, whose receivers
/// borrow it as Rust's do, checked at run time.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Object {
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    /// Whether it is `Sync`: if not, `&self` borrows it on one thread at a time. One that isn't `Send` isn't `Sync` here
    /// either, as only its thread borrows it.
    pub sync: bool,
    /// Whether it is `Send`: if not, its value stays on the thread that made it, which alone borrows, moves or drops it.
    pub send: bool,
    /// Whether it is `Copy`, but has padding: taken by value, it is copied out of its handle rather than moved out.
    pub copy: bool,
    /// How many lifetime parameters it has, each `'static` in the glue.
    pub lifetimes: usize,
    /// For an enum its variants, or for a struct of `pub` fields one variant of the struct's name: what an
    /// [`Access::Make`], [`Access::Which`] or [`Access::Take`] of it works on. Of any other type, none.
    pub variants: Vec<Variant>,
    pub methods: Vec<Function>,
    pub traits: Traits,
}

/// The std traits that a type's impls export.
#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Traits {
    pub copy: bool,
    /// Whether it has a lifetime.
    pub borrows: bool,
    pub clone: bool,
    pub eq: bool,
    pub debug: bool,
}

impl Traits {
    fn auto_copy(self) -> bool {
        self.copy && !self.borrows
    }
}

/// The borrow in one slot of what a call returns.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Loan {
    /// The arguments that it borrows from: each whose lifetime the slot's type names.
    pub lenders: Vec<Arg>,
    /// Whether it is of an object that isn't `Clone`, so that no copy of it can cross.
    pub strict: bool,
}

/// A function or method.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Function {
    /// Its path, ending in its own name: a method's goes through its type's.
    pub path: Path,
    /// Its doc comment, as Markdown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub receiver: Option<Receiver>,
    pub params: Vec<Param>,
    pub ok: Type,
    /// The error of a `Result` it returns.
    pub err: Option<Type>,
    /// Whether what it returns is an object that borrows from its arguments: C owns a handle that keeps a shared borrow of
    /// each lender, or a copy of it, until its value drops.
    pub holds: bool,
    /// Whether Rattle proved that it ends, and that it never panics.
    pub total: bool,
    /// Whether no code that it can reach is foreign, a callback or a Rust stand-in, nor may the glue drop another value around
    /// it. See [`crate::leaf`]. A `_homed` twin waits for another thread, whatever this and `no_block` say.
    /// A `_ref` twin may drop what other threads left to this one, unless the runtime's `Ref::is_direct` holds for each borrow.
    pub no_foreign_callback: bool,
    /// Whether no code that it can reach waits, loops, allocates or frees. See [`crate::leaf`].
    ///
    /// As `no_foreign_callback`, it is about the crate's own code and what that drops, and not about what a binding does to
    /// pass values: C's copies what crosses, allocates handles, and takes the locks of the allocator and of the runtime's
    /// pools. No thread holds one of those while it runs anything but an allocation, and a check of a borrow fails rather than
    /// waits, so a caller that keeps a lock of its own can wait for them. Each binding has to see to that for its own glue.
    pub no_block: bool,
    /// One entry per slot of what it returns: of a tuple each element, or else the value, and then the error, if any.
    pub loans: Vec<Loan>,
    /// What the glue calls.
    pub access: Access,
}

/// What an exported function does in Rust.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Access {
    /// It calls the function at its path.
    Call,
    /// It is `From` or `TryFrom` of its type, whose one parameter is the source.
    From { fallible: bool },
    /// It is `From` of its receiver for the type that it returns.
    Into,
    /// It makes its type of the fields of this variant, or of a struct's.
    Make(Option<String>),
    /// It says which variant its receiver is, counted from 0.
    Which,
    /// It takes its receiver apart into the fields of this variant, if it is that, or into a struct's.
    Take(Option<String>),
}

impl Function {
    /// What it returns: the success slots in order, followed by the error, each with its loan.
    pub fn slots(&self) -> impl Iterator<Item = (&Type, &Loan)> {
        let ok = match &self.ok {
            Type::Tuple(fields) => fields.as_slice(),
            ty => std::slice::from_ref(ty),
        };
        ok.iter().chain(&self.err).zip(&self.loans)
    }

    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// Whether only its `_ref` twin can cross: it returns a borrow that no copy stands for.
    pub fn strict(&self) -> bool {
        self.loans.iter().any(|it| it.strict)
    }
}

/// An argument of a call, which what it returns may borrow from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Arg {
    /// Its `self`.
    Receiver,
    /// Its parameter at this place among [`Function::params`].
    Param(usize),
    /// `'static`, which no argument lends.
    Static,
}

/// How a method takes `self`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Receiver {
    /// `&self`
    Ref,
    /// `&mut self`
    Mut,
    /// `self`
    Owned,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

/// A type as the API uses it, in the exact form that the Rust side takes or returns.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Type {
    Unit,
    Bool,
    Int(Int),
    /// `u128`, which C passes as its two `u64` halves.
    U128,
    /// `i128`, which C passes as the two `u64` halves of its two's-complement bits.
    I128,
    F32,
    F64,
    /// `str`, only behind a reference.
    Str,
    String,
    /// `[u8]`, only behind a reference.
    Slice,
    /// `Vec<u8>`
    Vec,
    /// `[u8; N]`, which C passes by value in a struct of its `N` bytes.
    Array(usize),
    /// Items of any type but `u8`, which C passes and returns as an array.
    List(Collection, Box<Type>),
    Option(Box<Type>),
    /// A `Result` inside another type or as a parameter: a struct of whether it is `Ok`, its value and its error. A function's
    /// or a closure's own `Result` is its [`Function::ok`] and [`Function::err`] instead.
    Result(Box<Type>, Box<Type>),
    Ref(Mutability, Box<Type>),
    Record(usize),
    Enum(usize),
    Object(usize),
    /// `&dyn Fn` or `&mut dyn FnMut`, only as a parameter: a C function and its data, lent for the call.
    Closure(Box<Closure>),
    /// A tuple of one element or more.
    Tuple(Vec<Type>),
}

/// A [`Type::Closure`]: what it takes and returns.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Closure {
    pub is_mut: bool,
    /// Each value it takes. C may only read it, until the closure returns.
    pub params: Vec<Type>,
    pub ok: Type,
    /// The error of a `Result` it returns.
    pub err: Option<Type>,
}

/// The Rust collection that a [`Type::List`] is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Collection {
    /// `Vec<T>`
    Vec,
    /// `[T]`, only behind a reference.
    Slice,
    /// `[T; N]`, whose count the glue checks.
    Array(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Mutability {
    Not,
    Mut,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Int {
    U8,
    U16,
    U32,
    U64,
    Usize,
    I8,
    I16,
    I32,
    I64,
    Isize,
}

impl Int {
    /// Every one, by its Rust name.
    const ALL: [(Self, &'static str); 10] = [
        (Self::U8, "u8"),
        (Self::U16, "u16"),
        (Self::U32, "u32"),
        (Self::U64, "u64"),
        (Self::Usize, "usize"),
        (Self::I8, "i8"),
        (Self::I16, "i16"),
        (Self::I32, "i32"),
        (Self::I64, "i64"),
        (Self::Isize, "isize"),
    ];

    /// Its Rust name.
    pub fn rust(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    /// The integer of a Rust name.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|it| it.1 == name).map(|it| it.0)
    }
}

/// Call `f` on `ty` and on every type within it.
pub fn each(ty: &Type, f: &mut dyn FnMut(&Type)) {
    f(ty);
    match ty {
        Type::List(_, inner) | Type::Option(inner) | Type::Ref(_, inner) => each(inner, f),
        Type::Result(ok, err) => {
            each(ok, f);
            each(err, f);
        }
        Type::Closure(closure) => {
            for ty in closure
                .params
                .iter()
                .chain([&closure.ok])
                .chain(&closure.err)
            {
                each(ty, f);
            }
        }
        Type::Tuple(elements) => elements.iter().for_each(|it| each(it, f)),
        _ => {}
    }
}

impl Type {
    /// Whether it crosses as one C scalar, which no code but the glue's lifts or lowers.
    pub fn scalar(&self) -> bool {
        matches!(self, Type::Bool | Type::Int(_) | Type::F32 | Type::F64)
    }

    /// Whether a parameter of this type is a value C passes in that Rust writes back through an out pointer: `&mut` of
    /// anything but an object, whose handle it borrows, or a callback.
    pub fn written(&self) -> bool {
        matches!(self, Type::Ref(Mutability::Mut, inner) if !matches!(**inner, Type::Object(_) | Type::Closure(_)))
    }

    /// The type behind any reference.
    pub fn base(&self) -> &Type {
        match self {
            Type::Ref(_, inner) => inner.base(),
            ty => ty,
        }
    }

    /// The element of a list that crosses as one block of its C values, which a binding holds as the language's primitive
    /// array: a fixed-width integer or a float. `usize` and `isize` differ in width by target, so no one array type holds
    /// them on every target.
    pub fn block(&self) -> Option<&Type> {
        match self {
            Type::List(_, inner) => match &**inner {
                Type::Int(Int::Usize | Int::Isize) => None,
                Type::Int(_) | Type::F32 | Type::F64 => Some(inner),
                _ => None,
            },
            _ => None,
        }
    }

    /// What the buffer C passes for this type holds, in whatever form Rust takes it: a string or bytes, or an `Option` of one,
    /// which C passes as a null buffer.
    pub fn buffer(&self) -> Option<Type> {
        match self.base() {
            Type::Str | Type::String => Some(Type::String),
            Type::Slice | Type::Vec => Some(Type::Vec),
            // An `Option` of an `Option` is a struct of whether it is `Some`, not a buffer.
            Type::Option(inner) if matches!(inner.base(), Type::Option(_)) => None,
            Type::Option(inner) => inner.buffer().map(|it| Type::Option(Box::new(it))),
            _ => None,
        }
    }
}
