//! The C ABI that an [`Api`] becomes: every C name, and every function's C signature, decided once so that the header and
//! the glue agree. It is rust2's, for what Rattle has.
//!
//! Names follow one rule: the library's name, then the item's path from its crate's root, each segment as Rattle spells it,
//! joined by `_`. A method's path goes through its type's. Two items that would share a name are refused.
//!
//! A function may cross in two forms:
//!
//! - In the plain one, an object is a handle and a borrow that the function returns is a copy.
//! - In its `_ref` twin, a borrow of an object, text or bytes crosses as a `snek_ref`: it names what lent it, and each use
//!   checks that Rust would still allow it. A function whose borrow can't be copied has only this form.

use crate::ir::{
    Access, Api, Arg, Closure, Collection, Enum, Function, Int, Mutability, Param, Receiver, Type,
    each,
};
use crate::name::{escape, join, member, parameter, single, snake};
use std::collections::BTreeMap;

/// The C name that `snek/std.h` gives the runtime type `name`, which every header shares: `buf` is `snek_buf`.
pub fn std_c(name: &str) -> String {
    format!("snek_{name}")
}

/// A C type, as a parameter, field or return value takes it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ty {
    Void,
    Bool,
    Int(Int),
    F32,
    F64,
    /// `snek_buf`: a view of bytes passed in, an owned buffer returned.
    Buf,
    /// `snek_u128`
    U128,
    /// A struct: a record, a data enum, an option, a list, a tuple or a result.
    Struct(String),
    /// A plain enum, passed as its C enum, which is an `int`.
    Enum(String),
    /// A handle: `const` when only borrowed.
    Handle {
        name: String,
        constant: bool,
    },
    /// `<stem>_slot *`: where a closure sets its output.
    Slot(String),
    /// `snek_status`: why a call failed a check of a handle, which it writes through its last parameter.
    Status,
    /// A pointer that the callee writes a result through.
    Out(Box<Ty>),
    /// A pointer that the callee only reads through: a value's receiver.
    In(Box<Ty>),
    /// A pointer that the callee reads and writes back through: a value's `&mut self`.
    InOut(Box<Ty>),
    /// A function lent for the call, taking its data first: what it takes and returns.
    Fn(Vec<Ty>, Box<Ty>),
    /// The data that a lent function takes, which Rust only passes back to it.
    Data,
    /// An object's shared or mutable borrow, by its struct's name.
    Ref(String),
    /// `snek_bytes_ref`, `snek_bytes_mut` or `snek_str_ref`: a borrow of bytes or of text.
    BytesRef,
    BytesMut,
    StrRef,
    /// `snek_bytes_arg` or `snek_str_arg`: a borrow of bytes or text for the call, or a view of the caller's own.
    BytesArg,
    StrArg,
}

/// A C function: its name, parameters and return type.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sig {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
}

impl Sig {
    /// Whether it takes a `status` last, as it does if it takes a handle, whose check may fail.
    pub fn has_status(&self) -> bool {
        self.params
            .last()
            .is_some_and(|(_, ty)| *ty == status_out())
    }

    /// Its twin that runs it on a home: `<name>_homed`, of the same signature.
    pub fn homed(&self) -> Self {
        Self {
            name: join(&self.name, "homed"),
            ..self.clone()
        }
    }
}

pub fn status_out() -> Ty {
    Ty::Out(Box::new(Ty::Status))
}

/// What a `snek_ref` leads to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lent {
    Object(usize),
    Str,
    Bytes,
}

/// A borrow that a `_ref` twin returns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Back {
    pub m: Mutability,
    pub lent: Lent,
    /// Whether it is an `Option` of the borrow, of which a null `ptr` is `None`.
    pub optional: bool,
}

/// One C form of an exported function.
#[derive(Clone, Debug)]
pub struct Export {
    pub call: Sig,
    /// Whether it makes a value that isn't `Send` from none: it then has a twin, [`Sig::homed`], that runs it on a home, a
    /// thread that Rust owns, on which the value then stays. A language with no thread that stays put calls that one.
    pub homed: bool,
}

/// The C form that takes and returns checked borrows.
#[derive(Clone, Debug)]
pub struct Twin {
    pub export: Export,
    pub receiver: Option<Lent>,
    pub params: Vec<Option<Lent>>,
    pub returns: Vec<Option<Back>>,
}

impl Twin {
    /// Whether a borrow that this returns, of `function`, may borrow from the argument `from`.
    pub fn lends(&self, function: &Function, from: Arg) -> bool {
        (function.slots().zip(&self.returns))
            .any(|((_, loan), back)| back.is_some() && loan.lenders.contains(&from))
    }
}

/// What a closure sets in a slot: its value, and its error if it returns a `Result`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Output {
    pub ok: Type,
    pub err: Option<Type>,
}

/// What each `snek_status` means, numbered from 1, as the runtime's `Status` names them.
pub const STATUSES: [(&str, &str); 7] = [
    ("moved", "the handle's value was moved out"),
    (
        "exclusive",
        "another call or a returned value borrows the value exclusively",
    ),
    (
        "borrowed",
        "another call or a returned value borrows the value",
    ),
    (
        "thread",
        "a value that is not Sync is borrowed on another thread",
    ),
    (
        "lent",
        "a value that borrows can't outlive this call, or a shared borrow is used as a &mut one",
    ),
    (
        "outlived",
        "what lent a borrow was borrowed exclusively, moved out or freed since",
    ),
    (
        "not_send",
        "a value that is not Send is used on another thread than the one that made it",
    ),
];

pub struct Abi<'a> {
    pub api: &'a Api,
    /// The library's name, the first segment of every C name.
    pub prefix: String,
    /// Each `Option<T>` struct by C name, with `T`.
    pub options: BTreeMap<String, Type>,
    /// Each list's struct by C name, with its item.
    pub lists: BTreeMap<String, Type>,
    /// Each tuple struct by C name, with its elements.
    pub tuples: BTreeMap<String, Vec<Type>>,
    /// Each `Result<T, E>` struct by C name, with `T` and `E`.
    pub results: BTreeMap<String, (Type, Type)>,
    /// Each `[u8; N]` struct by C name, with `N`.
    pub arrays: BTreeMap<String, usize>,
    /// Each closure's output that crosses through a slot, by the stem of its C names.
    pub outputs: BTreeMap<String, Output>,
    /// Whether a check of each object's handle can fail. Every other object's handles are only ever borrowed shared, so a
    /// call borrows them uncounted.
    pub checked: Vec<bool>,
    /// Whether a value of each object may hold a borrow of another handle.
    pub held: Vec<bool>,
    /// What every C name names.
    names: BTreeMap<String, String>,
}

impl<'a> Abi<'a> {
    /// The C ABI of `api`, which the library `lib` exports. It refuses an `api` whose names clash in C.
    pub fn new(api: &'a Api, lib: &str) -> Result<Self, String> {
        let prefix = single(lib.trim_matches('_'));
        if !prefix.starts_with(|it: char| it.is_ascii_alphabetic()) {
            return Err(format!("no C name can start with `{lib}`"));
        }
        let mut abi = Self {
            api,
            prefix,
            options: BTreeMap::new(),
            lists: BTreeMap::new(),
            tuples: BTreeMap::new(),
            results: BTreeMap::new(),
            arrays: BTreeMap::new(),
            outputs: BTreeMap::new(),
            checked: checked(api),
            held: held(api),
            names: BTreeMap::new(),
        };
        abi.claim_all()?;
        Ok(abi)
    }

    // ---- Names

    /// The C name of a runtime item of this library: `buf_free` is `slab_buf_free`.
    pub fn rt(&self, name: &str) -> String {
        join(&self.prefix, name)
    }

    /// The C name of the item at a Rust path.
    fn name(&self, path: &[String]) -> String {
        single(&format!("{}_{}", self.prefix, path[1..].join("_")))
    }

    pub fn record(&self, i: usize) -> String {
        self.name(&self.api.records[i].path)
    }

    pub fn enumeration(&self, i: usize) -> String {
        self.name(&self.api.enums[i].path)
    }

    pub fn object(&self, i: usize) -> String {
        self.name(&self.api.objects[i].path)
    }

    /// The C name of a plain enum's constant, or a data enum's tag, for a variant.
    pub fn constant(&self, i: usize, variant: &str) -> String {
        join(&self.enumeration(i), &snake(variant)).to_uppercase()
    }

    /// A type's name within the library, for the structs made of it.
    pub fn key(&self, ty: &Type) -> String {
        let strip = |name: String| name[self.prefix.len() + 1..].to_string();
        match ty {
            Type::Unit => "unit".into(),
            Type::Bool => "bool".into(),
            Type::Str | Type::String => "string".into(),
            Type::Slice | Type::Vec => "bytes".into(),
            Type::Int(int) => int.rust().into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::Array(n) => format!("array_u8_{n}"),
            Type::Option(inner) => format!("option_{}", self.key(inner)),
            Type::Result(ok, err) => format!("result_{}_{}", self.key(ok), self.key(err)),
            Type::List(_, inner) => format!("vec_{}", self.key(inner)),
            Type::Tuple(elements) => strip(self.tuple(elements)),
            Type::Record(i) => strip(self.record(*i)),
            Type::Enum(i) => strip(self.enumeration(*i)),
            Type::Object(i) => strip(self.object(*i)),
            Type::Ref(_, inner) => self.key(inner),
            Type::Closure(_) => "closure".into(),
        }
    }

    /// The key of a type, as [`Self::key`], but another for each Rust type that one C type holds, as `Vec<T>` and `[T; 2]`.
    fn exact(&self, ty: &Type) -> String {
        match ty {
            Type::Vec => "vec_u8".into(),
            Type::Option(inner) => format!("option_{}", self.exact(inner)),
            Type::Result(ok, err) => format!("result_{}_{}", self.exact(ok), self.exact(err)),
            Type::List(collection, inner) => match collection {
                Collection::Array(n) => format!("array_{n}_{}", self.exact(inner)),
                Collection::Slice => format!("slice_{}", self.exact(inner)),
                Collection::Vec => format!("vec_{}", self.exact(inner)),
            },
            Type::Tuple(elements) => {
                let keys: Vec<String> = elements.iter().map(|it| self.exact(it)).collect();
                format!("tuple_{}", keys.join("_"))
            }
            ty => self.key(ty),
        }
    }

    /// The C name of `Option<inner>`'s struct.
    pub fn option(&self, inner: &Type) -> String {
        self.rt(&format!("option_{}", self.key(inner)))
    }

    /// The C name of the struct of a list of `item`.
    pub fn list(&self, item: &Type) -> String {
        self.rt(&format!("vec_{}", self.key(item)))
    }

    /// The C name of `Result<ok, err>`'s struct.
    pub fn result(&self, ok: &Type, err: &Type) -> String {
        self.rt(&format!("result_{}_{}", self.key(ok), self.key(err)))
    }

    /// The C name of a tuple's struct.
    pub fn tuple(&self, elements: &[Type]) -> String {
        let keys: Vec<String> = elements.iter().map(|it| self.key(it)).collect();
        self.rt(&format!("tuple_{}", keys.join("_")))
    }

    /// The C name of `[u8; n]`'s struct.
    pub fn array(&self, n: usize) -> String {
        self.rt(&format!("array_u8_{n}"))
    }

    /// The stem of the C names of a slot for `output`.
    pub fn output(&self, output: &Output) -> String {
        let ok = self.exact(&output.ok);
        self.rt(&match &output.err {
            None => ok,
            Some(err) => format!("result_{ok}_{}", self.exact(err)),
        })
    }

    /// The setter that a closure calls with its value: the slot, then the value unless it is `()`.
    pub fn slot_set(&self, output: &Output) -> Sig {
        self.setter(output, "set", "value", &output.ok)
    }

    /// For a `Result`, the setter of its error.
    pub fn slot_fail(&self, output: &Output) -> Option<Sig> {
        (output.err.as_ref()).map(|err| self.setter(output, "fail", "error", err))
    }

    fn setter(&self, output: &Output, verb: &str, param: &str, value: &Type) -> Sig {
        let slot = join(&self.output(output), "slot");
        let mut params = vec![("slot".to_string(), Ty::Slot(slot.clone()))];
        if *value != Type::Unit {
            params.push((param.to_string(), self.ty(value)));
        }
        Sig {
            name: join(&slot, verb),
            params,
            ret: Ty::Void,
        }
    }

    // ---- Types

    /// Whether `ty` crosses as a `snek_buf`.
    pub fn is_buf(ty: &Type) -> bool {
        matches!(
            ty.base(),
            Type::Str | Type::String | Type::Slice | Type::Vec
        )
    }

    /// Whether `Option<ty>` crosses as `ty`, with a null pointer for `None`: a handle, a buffer or a list.
    pub fn nullable(ty: &Type) -> bool {
        matches!(ty.base(), Type::Object(_) | Type::List(..)) || Self::is_buf(ty)
    }

    /// The C type of `ty` as a value: a parameter, a field or what a function returns.
    pub fn ty(&self, ty: &Type) -> Ty {
        match ty {
            Type::Unit => Ty::Void,
            Type::Bool => Ty::Bool,
            Type::Int(int) => Ty::Int(*int),
            Type::F32 => Ty::F32,
            Type::F64 => Ty::F64,
            Type::Str | Type::String | Type::Slice | Type::Vec => Ty::Buf,
            // An `i128` crosses as its bits, which a caller reads as signed.
            Type::U128 | Type::I128 => Ty::U128,
            Type::Array(n) => Ty::Struct(self.array(*n)),
            Type::List(_, inner) => Ty::Struct(self.list(inner)),
            Type::Option(inner) => match Self::nullable(inner) {
                true => self.ty(inner),
                false => Ty::Struct(self.option(inner)),
            },
            Type::Result(ok, err) => Ty::Struct(self.result(ok, err)),
            Type::Ref(m, inner) => match &**inner {
                Type::Object(i) => self.handle(*i, *m == Mutability::Not),
                inner => self.ty(inner),
            },
            Type::Record(i) => Ty::Struct(self.record(*i)),
            Type::Enum(i) => match self.api.enums[*i].plain() {
                true => Ty::Enum(self.enumeration(*i)),
                false => Ty::Struct(self.enumeration(*i)),
            },
            Type::Object(i) => self.handle(*i, false),
            Type::Closure(closure) => self.closure(closure),
            Type::Tuple(elements) => Ty::Struct(self.tuple(elements)),
        }
    }

    fn handle(&self, i: usize, constant: bool) -> Ty {
        Ty::Handle {
            name: self.object(i),
            constant,
        }
    }

    /// The C type of a parameter of `ty`: a `Copy` object's handle is only borrowed, as its value is copied out of it.
    fn taken(&self, ty: &Type) -> Ty {
        let object = match ty {
            Type::Option(inner) => inner,
            ty => ty,
        };
        match object {
            Type::Object(i) if self.api.objects[*i].copy => self.handle(*i, true),
            _ => self.ty(ty),
        }
    }

    /// The C type of `ty` returned: a borrow crosses as a copy, so a handle in it is the caller's own.
    fn returned(&self, ty: &Type) -> Ty {
        self.ty(&owned(ty))
    }

    /// The output of a closure that crosses through a slot: whatever holds a record, whose fields C may have to fill in with
    /// what Rust then owns.
    pub fn closure_output(&self, closure: &Closure) -> Option<Output> {
        let record = match &closure.ok {
            Type::Option(inner) => &**inner,
            ok => ok,
        };
        let is_record = matches!(record, Type::Record(i) if self.api.records[*i].opaque.is_none());
        is_record.then(|| Output {
            ok: closure.ok.clone(),
            err: closure.err.clone(),
        })
    }

    /// The C function that a closure is: after its data, each value it takes, then a slot for a record. Otherwise for a
    /// `Result`, outs for its value and error, returning whether it succeeded, or else its value. A buffer that it returns
    /// is Rust's, one that `<library>_buf_copy` made.
    pub fn closure(&self, closure: &Closure) -> Ty {
        let mut params: Vec<Ty> = closure.params.iter().map(|ty| self.ty(ty)).collect();
        if let Some(output) = self.closure_output(closure) {
            params.push(Ty::Slot(join(&self.output(&output), "slot")));
            return Ty::Fn(params, Box::new(Ty::Void));
        }
        let ok = self.ty(&closure.ok);
        let Some(err) = &closure.err else {
            return Ty::Fn(params, Box::new(ok));
        };
        for ty in [ok, self.ty(err)] {
            if ty != Ty::Void {
                params.push(Ty::Out(Box::new(ty)));
            }
        }
        Ty::Fn(params, Box::new(Ty::Bool))
    }

    /// Whether C's copy of a returned `ty` holds memory that Rust allocated.
    pub fn owns(&self, ty: &Type) -> bool {
        let mut owns = false;
        self.inside(ty, &mut |ty| {
            owns |= Self::is_buf(ty) || matches!(ty, Type::Object(_) | Type::List(..));
        });
        owns
    }

    /// Whether a value of `ty` holds a handle, so that lifting it may fail.
    pub fn has_handles(&self, ty: &Type) -> bool {
        !self.handles(ty).is_empty()
    }

    fn handles(&self, ty: &Type) -> Vec<usize> {
        let mut handles = Vec::new();
        self.api.handles(ty, &mut handles, &mut Vec::new());
        handles
    }

    /// Calls `f` on `ty` and all in it, also in its records and enums.
    pub fn inside(&self, ty: &Type, f: &mut dyn FnMut(&Type)) {
        self.walk(ty, f, &mut Vec::new());
    }

    fn walk(&self, ty: &Type, f: &mut dyn FnMut(&Type), seen: &mut Vec<Type>) {
        let mut named = Vec::new();
        each(ty, &mut |it| {
            f(it);
            if matches!(it, Type::Record(_) | Type::Enum(_)) && !seen.contains(it) {
                seen.push(it.clone());
                named.push(it.clone());
            }
        });
        for it in named {
            let fields: Vec<&Type> = match it {
                Type::Record(i) => self.api.records[i].fields.iter().map(|f| &f.ty).collect(),
                Type::Enum(i) => (self.api.enums[i].variants.iter())
                    .flat_map(|v| v.fields.iter().map(|f| &f.ty))
                    .collect(),
                _ => Vec::new(),
            };
            for ty in fields {
                self.walk(ty, f, seen);
            }
        }
    }

    // ---- Functions

    /// The C name of a function, a method of `owner` if it has one.
    fn function(&self, function: &Function) -> String {
        self.name(&function.path)
    }

    /// The name of the out pointer through which Rust writes back the value that C passed for `&mut` as parameter `param`.
    pub fn written(param: &Param) -> String {
        join(&parameter(&param.name), "out")
    }

    /// The name of a closure's data, which follows it.
    pub fn data(param: &Param) -> String {
        join(&parameter(&param.name), "data")
    }

    /// The plain C form of `function`, a method of `owner` if it has one, unless only its twin can cross.
    pub fn export(&self, function: &Function, owner: Option<&Type>) -> Option<Export> {
        (!function.strict()).then(|| self.plain(function, owner))
    }

    fn plain(&self, function: &Function, owner: Option<&Type>) -> Export {
        let mut params = Vec::new();
        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            let ty = match (owner, receiver) {
                (Type::Object(i), Receiver::Ref) => self.handle(*i, true),
                (Type::Object(i), Receiver::Mut) => self.handle(*i, false),
                (Type::Object(i), Receiver::Owned) => self.handle(*i, self.api.objects[*i].copy),
                (value, Receiver::Mut) => Ty::InOut(Box::new(self.ty(value))),
                (value, _) => Ty::In(Box::new(self.ty(value))),
            };
            params.push(("self".to_string(), ty));
        }
        // What Rust writes back for each value that C passes for `&mut`, after every parameter.
        let mut outs = Vec::new();
        for param in &function.params {
            let ty = self.taken(&param.ty);
            if param.ty.written() {
                outs.push((Self::written(param), Ty::Out(Box::new(ty.clone()))));
            }
            params.push((parameter(&param.name), ty));
            if matches!(param.ty.base(), Type::Closure(_)) {
                params.push((Self::data(param), Ty::Data));
            }
        }
        params.append(&mut outs);
        let out = |ty: &Type| Ty::Out(Box::new(self.returned(ty)));
        let ret = match (&function.err, &function.ok) {
            (_, Type::Tuple(elements)) => {
                let outs = elements.iter().enumerate();
                params.extend(outs.map(|(n, ty)| (format!("out{n}"), out(ty))));
                Ty::Void
            }
            (Some(_), Type::Unit) => Ty::Void,
            (Some(_), ok) => {
                params.push(("out".to_string(), out(ok)));
                Ty::Void
            }
            (None, ok) => self.returned(ok),
        };
        let ret = match &function.err {
            None => ret,
            Some(err) => {
                // A `()` error is no value, so only the return says it.
                if *err != Type::Unit {
                    params.push(("err".to_string(), out(err)));
                }
                Ty::Bool
            }
        };
        if self.has_status(function, owner) {
            params.push(("status".to_string(), status_out()));
        }
        Export {
            call: Sig {
                name: self.function(function),
                params,
                ret,
            },
            homed: self.is_homed(function, owner),
        }
    }

    /// Whether a call takes a `status`: whenever it takes a handle. That depends on its signature alone, so another export
    /// changes no other call's.
    fn has_status(&self, function: &Function, owner: Option<&Type>) -> bool {
        (function.receiver.is_some() && owner.is_some_and(|it| self.has_handles(it)))
            || function.params.iter().any(|it| self.has_handles(&it.ty))
    }

    /// Whether a call makes a value that isn't `Send` without taking one, on whose thread it would have to run.
    fn is_homed(&self, function: &Function, owner: Option<&Type>) -> bool {
        let is_unsent = |ty: &Type| self.is_unsent(ty);
        let stays = |ty: &Type| matches!(ty.base(), Type::Object(i) if !self.api.objects[*i].send);
        let makes = is_unsent(&function.ok) || function.err.as_ref().is_some_and(is_unsent);
        makes
            && !(function.receiver.is_some() && owner.is_some_and(stays))
            && !function.params.iter().any(|it| stays(&it.ty))
    }

    /// Whether a value of `ty` holds a handle of a value that isn't `Send`.
    pub fn is_unsent(&self, ty: &Type) -> bool {
        (self.handles(ty).iter()).any(|it| !self.api.objects[*it].send)
    }

    /// Whether a borrow of object `i` crosses as a `snek_ref`: not if its borrow crosses as its copy, or if a value of it may
    /// itself hold a borrow, which its handle alone gives back.
    pub fn refable(&self, i: usize) -> bool {
        !self.api.auto_copy(&Type::Object(i)) && !self.held[i]
    }

    /// The C type of a borrow of `lent`.
    pub fn ref_ty(&self, m: Mutability, lent: Lent) -> Ty {
        match (lent, m) {
            (Lent::Object(i), Mutability::Not) => Ty::Ref(join(&self.object(i), "ref")),
            (Lent::Object(i), Mutability::Mut) => Ty::Ref(join(&self.object(i), "mut")),
            (Lent::Str, _) => Ty::StrRef,
            (Lent::Bytes, Mutability::Not) => Ty::BytesRef,
            (Lent::Bytes, Mutability::Mut) => Ty::BytesMut,
        }
    }

    /// What can carry a borrow of `ty`.
    fn referent(&self, ty: &Type, m: Mutability) -> Option<Lent> {
        match ty {
            Type::Object(i) if self.refable(*i) => Some(Lent::Object(*i)),
            Type::Str if m == Mutability::Not => Some(Lent::Str),
            Type::Slice => Some(Lent::Bytes),
            _ => None,
        }
    }

    /// The `_ref` twin of `function`, a method of `owner` if it has one, if it takes or returns a borrow that a `snek_ref`
    /// carries.
    pub fn twin(&self, function: &Function, owner: Option<&Type>) -> Option<Twin> {
        if function.holds {
            return None;
        }
        let receiver = match (function.receiver, owner) {
            (Some(Receiver::Ref | Receiver::Mut), Some(Type::Object(i))) if self.refable(*i) => {
                Some(Lent::Object(*i))
            }
            _ => None,
        };
        let params: Vec<Option<Lent>> = (function.params.iter())
            .map(|param| match &param.ty {
                // Rust gets a `&mut [u8]` of its own, and gives it back.
                Type::Ref(Mutability::Mut, inner) if matches!(**inner, Type::Slice) => None,
                Type::Ref(m, inner) => self.referent(inner, *m),
                _ => None,
            })
            .collect();
        let returns: Vec<Option<Back>> = (function.slots())
            .map(|(ty, loan)| {
                let is_lent = !loan.lenders.is_empty()
                    && loan.lenders.iter().all(|arg| match arg {
                        Arg::Receiver => receiver.is_some(),
                        Arg::Param(n) => params[*n].is_some(),
                        Arg::Static => true,
                    });
                let (borrow, optional) = match ty {
                    Type::Option(inner) => (&**inner, true),
                    ty => (ty, false),
                };
                match borrow {
                    Type::Ref(m, inner) if is_lent => self.referent(inner, *m).map(|lent| Back {
                        m: *m,
                        lent,
                        optional,
                    }),
                    _ => None,
                }
            })
            .collect();
        if receiver.is_none()
            && params.iter().all(Option::is_none)
            && returns.iter().all(Option::is_none)
        {
            return None;
        }
        let mut export = self.plain(function, owner);
        let is_local = (receiver.iter())
            .chain(params.iter().flatten())
            .chain(returns.iter().flatten().map(|back| &back.lent))
            .any(|lent| matches!(lent, Lent::Object(i) if !self.api.objects[*i].send));
        export.homed |= is_local;
        let call = &mut export.call;
        call.name = join(&call.name, "ref");
        if let Some(lent) = receiver {
            let m = match function.receiver {
                Some(Receiver::Mut) => Mutability::Mut,
                _ => Mutability::Not,
            };
            call.params[0].1 = self.ref_ty(m, lent);
        }
        for (n, (param, lent)) in function.params.iter().zip(&params).enumerate() {
            let (Type::Ref(m, _), Some(lent)) = (&param.ty, lent) else {
                continue;
            };
            let ty = match (self.api.call_view(function, n), lent) {
                (true, Lent::Str) => Ty::StrArg,
                (true, Lent::Bytes) => Ty::BytesArg,
                _ => self.ref_ty(*m, *lent),
            };
            let name = parameter(&param.name);
            set(&mut call.params, &name, ty);
        }
        for (n, back) in returns.iter().enumerate() {
            let Some(back) = back else { continue };
            let ty = self.ref_ty(back.m, back.lent);
            let name = match (&function.ok, &function.err) {
                (_, Some(_)) if n + 1 == returns.len() => "err".to_string(),
                (Type::Tuple(_), _) => format!("out{n}"),
                (_, Some(_)) => "out".to_string(),
                _ => {
                    call.ret = ty;
                    continue;
                }
            };
            set(&mut call.params, &name, Ty::Out(Box::new(ty)));
        }
        // A use of a borrow fails once what lent it moved on.
        if !call.has_status() {
            call.params.push(("status".to_string(), status_out()));
        }
        Some(Twin {
            export,
            receiver,
            params,
            returns,
        })
    }

    /// The C functions of a type's std traits and of its handle, each with its signature.
    pub fn type_functions(&self, ty: &Type) -> Vec<Sig> {
        let (name, traits) = match ty {
            Type::Record(i) => (self.record(*i), self.api.records[*i].traits),
            Type::Enum(i) => (self.enumeration(*i), self.api.enums[*i].traits),
            Type::Object(i) => (self.object(*i), self.api.objects[*i].traits),
            _ => return Vec::new(),
        };
        let sig = |part: &str, params: Vec<(&str, Ty)>, ret: Ty, has_status: bool| {
            let mut params: Vec<(String, Ty)> =
                (params.into_iter().map(|(name, ty)| (name.into(), ty))).collect();
            if has_status {
                params.push(("status".into(), status_out()));
            }
            Sig {
                name: join(&name, part),
                params,
                ret,
            }
        };
        let mut all = Vec::new();
        let (is_object, value) = match ty {
            Type::Object(i) => {
                all.push(sig("free", vec![("self", self.ty(ty))], Ty::Void, false));
                if self.checked[*i] {
                    all.push(sig("drop", vec![("self", self.ty(ty))], Ty::Void, true));
                }
                if traits.clone {
                    all.push(sig(
                        "clone",
                        vec![("self", self.handle(*i, true))],
                        self.ty(ty),
                        true,
                    ));
                }
                (true, self.handle(*i, true))
            }
            _ => {
                if self.owns(ty) {
                    let value = Ty::InOut(Box::new(self.ty(ty)));
                    all.push(sig("free", vec![("self", value)], Ty::Void, false));
                }
                (false, Ty::In(Box::new(self.ty(ty))))
            }
        };
        if traits.eq {
            let params = vec![("a", value.clone()), ("b", value.clone())];
            all.push(sig("eq", params, Ty::Bool, is_object));
        }
        if traits.debug {
            all.push(sig("debug", vec![("self", value)], Ty::Buf, is_object));
        }
        all
    }

    // ---- What there is

    fn claim(&mut self, name: String, what: String) -> Result<(), String> {
        match self.names.get(&name) {
            Some(other) => Err(format!("{other} and {what} would both be `{name}` in C")),
            None => {
                self.names.insert(name, what);
                Ok(())
            }
        }
    }

    /// Every C name of the crate's, and what it names.
    pub fn names(&self) -> &BTreeMap<String, String> {
        &self.names
    }

    fn claim_all(&mut self) -> Result<(), String> {
        let api = self.api;
        for name in RUNTIME {
            self.claim(self.rt(name), "the runtime".into())?;
        }
        let mut types = Vec::new();
        for (i, it) in api.records.iter().enumerate() {
            let what = format!("the struct {}", it.path.join("::"));
            self.claim(self.record(i), what.clone())?;
            self.claim_functions(&Type::Record(i), &what)?;
            apart(it.fields.iter().map(|it| escape(&it.name)), &what)?;
            types.extend(it.fields.iter().map(|it| it.ty.clone()));
        }
        for (i, it) in api.enums.iter().enumerate() {
            let what = format!("the enum {}", it.path.join("::"));
            self.claim(self.enumeration(i), what.clone())?;
            for variant in &it.variants {
                let about = format!("{what}'s variant {}", variant.name);
                self.claim(self.constant(i, &variant.name), about.clone())?;
                if !variant.fields.is_empty() {
                    self.claim(self.payload(i, &variant.name), about.clone())?;
                }
                apart(variant.fields.iter().map(|it| escape(&it.name)), &about)?;
                types.extend(variant.fields.iter().map(|it| it.ty.clone()));
            }
            self.claim_enum(i, it, &what)?;
        }
        for (i, it) in api.objects.iter().enumerate() {
            let what = format!("the type {}", it.path.join("::"));
            self.claim(self.object(i), what.clone())?;
            self.claim_functions(&Type::Object(i), &what)?;
            if self.refable(i) {
                for part in ["ref", "mut", "as_ref", "as_mut"] {
                    self.claim(join(&self.object(i), part), what.clone())?;
                }
            }
        }
        for (owner, it) in api.all() {
            let what = format!("the function {}", it.path.join("::"));
            let plain = self.export(it, owner.as_ref());
            let twin = self.twin(it, owner.as_ref()).map(|it| it.export);
            if plain.is_none() && twin.is_none() {
                return Err(format!("no C form can carry what {what} returns"));
            }
            for export in plain.into_iter().chain(twin) {
                if export.homed {
                    self.claim(export.call.homed().name, what.clone())?;
                }
                apart(export.call.params.into_iter().map(|it| it.0), &what)?;
                self.claim(export.call.name, what.clone())?;
            }
            types.extend(it.params.iter().map(|it| it.ty.clone()));
            // A tuple that is returned whole is written element by element, with no struct of its own.
            match &it.ok {
                Type::Tuple(elements) => types.extend(elements.iter().map(owned)),
                ok => types.push(owned(ok)),
            }
            types.extend(it.err.iter().map(owned));
        }
        for ty in types {
            self.claim_type(&ty)?;
        }
        Ok(())
    }

    fn claim_functions(&mut self, ty: &Type, what: &str) -> Result<(), String> {
        for sig in self.type_functions(ty) {
            self.claim(sig.name, what.to_string())?;
        }
        Ok(())
    }

    fn claim_enum(&mut self, i: usize, it: &Enum, what: &str) -> Result<(), String> {
        if !it.plain() {
            self.claim(join(&self.enumeration(i), "tag"), what.to_string())?;
            let members = it.variants.iter().filter(|it| !it.fields.is_empty());
            let members = members.map(|it| member(&it.name));
            apart(members.chain(["tag".to_string()]), what)?;
        }
        self.claim_functions(&Type::Enum(i), what)
    }

    /// The C name of the struct of a variant's fields.
    pub fn payload(&self, i: usize, variant: &str) -> String {
        join(&self.enumeration(i), variant)
    }

    /// Notes the structs that a type needs.
    fn claim_type(&mut self, ty: &Type) -> Result<(), String> {
        let mut all = Vec::new();
        each(ty, &mut |it| all.push(owned(it)));
        for ty in all {
            let what = format!("a `{}`", self.exact(&ty));
            let name = match &ty {
                Type::Option(inner) if !Self::nullable(inner) => {
                    let name = self.option(inner);
                    match self.options.insert(name.clone(), (**inner).clone()) {
                        Some(old) if self.ty(&old) != self.ty(inner) => name,
                        Some(_) => continue,
                        None => name,
                    }
                }
                Type::List(_, inner) => {
                    let name = self.list(inner);
                    match self.lists.insert(name.clone(), (**inner).clone()) {
                        Some(old) if self.ty(&old) != self.ty(inner) => name,
                        Some(_) => continue,
                        None => {
                            self.claim(join(&name, "free"), what.clone())?;
                            name
                        }
                    }
                }
                Type::Tuple(elements) => {
                    let name = self.tuple(elements);
                    match self.tuples.insert(name.clone(), elements.clone()) {
                        Some(old)
                            if !old
                                .iter()
                                .map(|it| self.ty(it))
                                .eq(elements.iter().map(|it| self.ty(it))) =>
                        {
                            name
                        }
                        Some(_) => continue,
                        None => name,
                    }
                }
                Type::Result(ok, err) => {
                    let name = self.result(ok, err);
                    let both = ((**ok).clone(), (**err).clone());
                    match self.results.insert(name.clone(), both) {
                        Some(old)
                            if self.ty(&old.0) != self.ty(ok)
                                || self.ty(&old.1) != self.ty(err) =>
                        {
                            name
                        }
                        Some(_) => continue,
                        None => name,
                    }
                }
                Type::Array(n) => match self.arrays.insert(self.array(*n), *n) {
                    Some(_) => continue,
                    None => self.array(*n),
                },
                Type::Closure(closure) => {
                    let Some(output) = self.closure_output(closure) else {
                        continue;
                    };
                    let stem = self.output(&output);
                    let setters = [Some(self.slot_set(&output)), self.slot_fail(&output)];
                    match self.outputs.insert(stem.clone(), output.clone()) {
                        Some(old) if old == output => continue,
                        _ => {}
                    }
                    for sig in setters.into_iter().flatten() {
                        self.claim(sig.name, what.clone())?;
                    }
                    join(&stem, "slot")
                }
                _ => continue,
            };
            // Two that share a name but not a layout, as two nestings may, clash here.
            self.claim(name, what)?;
        }
        Ok(())
    }
}

/// What each library has of its own.
pub const RUNTIME: [&str; 13] = [
    "contract",
    "std_abi",
    "status_message",
    "status_holder",
    "buf_free",
    "buf_copy",
    "buf_clone",
    "ref_bytes",
    "buf_as_ref",
    "str_as_ref",
    "thread_wake",
    "thread_drain",
    "must_use",
];

fn set(params: &mut [(String, Ty)], name: &str, ty: Ty) {
    if let Some(it) = params.iter_mut().find(|it| it.0 == name) {
        it.1 = ty;
    }
}

/// Refuses two names of one scope that are the same in C.
fn apart(names: impl Iterator<Item = String>, what: &str) -> Result<(), String> {
    let mut all: Vec<String> = Vec::new();
    for name in names {
        if all.contains(&name) {
            return Err(format!("{what} would have two names `{name}` in C"));
        }
        all.push(name);
    }
    Ok(())
}

/// `ty` as C owns it, with each borrow in it a copy.
pub fn owned(ty: &Type) -> Type {
    match ty {
        Type::Ref(_, inner) => owned(inner),
        Type::Option(inner) => Type::Option(Box::new(owned(inner))),
        Type::List(c, inner) => Type::List(*c, Box::new(owned(inner))),
        Type::Result(ok, err) => Type::Result(Box::new(owned(ok)), Box::new(owned(err))),
        Type::Tuple(elements) => Type::Tuple(elements.iter().map(owned).collect()),
        ty => ty.clone(),
    }
}

/// Whether a check of each object's handle can fail, by Rust's rules alone: its value isn't `Sync`, so a borrow on another
/// thread fails, or an export borrows it exclusively, or moves it out, so a borrow beside that one may fail.
fn checked(api: &Api) -> Vec<bool> {
    let mut checked: Vec<bool> = api.objects.iter().map(|it| !it.sync).collect();
    for (owner, function) in api.all() {
        let mut mark = |ty: &Type| {
            if let Type::Object(i) = ty {
                checked[*i] = true;
            }
        };
        let is_copy = |ty: &Type| matches!(ty, Type::Object(i) if api.objects[*i].copy);
        if let Some(owner) = &owner {
            match function.receiver {
                Some(Receiver::Mut) => mark(owner),
                Some(Receiver::Owned) if !is_copy(owner) => mark(owner),
                _ => {}
            }
        }
        for param in &function.params {
            each(&param.ty, &mut |ty| match ty {
                Type::Ref(Mutability::Mut, inner) => mark(inner),
                // What a `&` leads to is met again below, and only moves out of a value.
                Type::Object(i) if !api.objects[*i].copy && *param.ty.base() != *ty => mark(ty),
                _ => {}
            });
            match &param.ty {
                ty @ Type::Object(_) if !is_copy(ty) => mark(ty),
                _ => {}
            }
        }
        if function.holds {
            mark(holder(function));
        }
    }
    checked
}

/// What holds the borrow that `function` returns: its result, or what an `Option` of one has.
fn holder(function: &Function) -> &Type {
    match &function.ok {
        Type::Option(it) => it,
        ty => ty,
    }
}

/// Whether a value of each object may hold a borrow of another handle.
fn held(api: &Api) -> Vec<bool> {
    let mut held = vec![false; api.objects.len()];
    for (_, function) in api.all().filter(|(_, it)| it.holds) {
        if let Type::Object(i) = holder(function) {
            held[*i] = true;
        }
    }
    held
}

/// What a function does to its type's value, beyond its receiver.
impl Access {
    /// Whether the glue writes the call itself, as the crate has no function of this name.
    pub fn is_made(&self) -> bool {
        *self != Self::Call
    }
}
