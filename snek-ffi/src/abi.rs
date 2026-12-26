//! The C ABI that an [`Api`] becomes: every C name, and every function's C signature, decided once so that the header and
//! the Rattle under it agree.
//!
//! Names follow one rule: the library's name, then the item's path from its crate's root, each segment as Rattle spells it,
//! joined by `_`. A method's path goes through its type's. Two items that would share a name are refused.
//!
//! A plain value crosses by value. What owns an object takes its handle, `T *`, and what borrows one a `T_ref`, which names what
//! lent it, so that each use checks that Rust would still allow it.

use crate::collect::key;
use crate::ir::{Api, Arg, Closure, Enum, Form, Function, Int, Mutability, Param, Type, each};
use crate::name::{escape, join, member, parameter, single, snake};
use std::collections::BTreeMap;

/// A C type, as a parameter, field or return value takes it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ty {
    Void,
    Bool,
    Int(Int),
    F32,
    F64,
    /// `snek_u128`
    U128,
    /// The struct of a plain value.
    Struct(String),
    /// An enumeration, passed as its C enum, which is an `int`.
    Enum(String),
    /// A handle of this object: `const` when only borrowed.
    Handle {
        object: usize,
        constant: bool,
    },
    /// A checked borrow of this object, or of its text or items.
    Ref(usize),
    /// A checked `&mut [u8]` of this object, which is the library's `Bytes`.
    Mut(usize),
    /// `snek_status`: why a call failed a check of a handle, which it writes through its last parameter.
    Status,
    /// A pointer that the callee writes a result through.
    Out(Box<Ty>),
    /// A pointer that the callee reads and writes back through: a plain value's `&mut`.
    InOut(Box<Ty>),
    /// A pointer to items that the callee only reads.
    In(Box<Ty>),
    /// `const char *`, with a length beside it.
    Text,
    /// A function lent for the call, taking its data first: what it takes and returns.
    Fn(Vec<Ty>, Box<Ty>),
    /// The data that a lent function takes, which Rust only passes back to it.
    Data,
}

/// A C function: its name, parameters and return type.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sig {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Ty,
}

impl Sig {
    /// Whether it takes a `status` last, as it does if it takes a handle or a borrow, whose check may fail.
    pub fn has_status(&self) -> bool {
        (self.params.last()).is_some_and(|it| it.1 == status_out())
    }
}

pub fn status_out() -> Ty {
    Ty::Out(Box::new(Ty::Status))
}

/// A function that each object has for its handle, or for a borrow of what it has. None is of the crate's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Own {
    Free,
    /// A borrow of the handle's value. Of a handle itself, C makes it with no call.
    AsRef,
    /// A `&mut [u8]` of `Bytes`.
    AsMut,
    /// A borrow of memory that the caller has, where the item is a number. C makes it with no call.
    View,
    /// As a `&mut [u8]`.
    ViewMut,
    /// A borrow of the caller's text, which Rust checks to be UTF-8.
    ViewText,
}

pub struct Abi<'a> {
    pub api: &'a Api,
    /// The library's name, the first segment of every C name.
    pub prefix: String,
    /// Each struct of a plain value that the crate has no name for, by its C name: an option, a result, a tuple or an array.
    pub structs: BTreeMap<String, Type>,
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
            structs: BTreeMap::new(),
            names: BTreeMap::new(),
        };
        abi.claim_all()?;
        Ok(abi)
    }

    // ---- Names

    /// The C name of a runtime item of this library: `contract` is `slab_contract`.
    pub fn rt(&self, name: &str) -> String {
        join(&self.prefix, name)
    }

    /// The C name of the item at a Rust path.
    pub fn name(&self, path: &[String]) -> String {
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

    /// The C name of an enumeration's constant, or a data enum's tag, for a variant.
    pub fn constant(&self, i: usize, variant: &str) -> String {
        join(&self.enumeration(i), &snake(variant)).to_uppercase()
    }

    /// The C name of the struct of a variant's fields.
    pub fn payload(&self, i: usize, variant: &str) -> String {
        join(&self.enumeration(i), variant)
    }

    // ---- Types

    /// The C type of `ty`, as a parameter, a field or what a function returns.
    pub fn ty(&self, ty: &Type) -> Ty {
        match ty {
            Type::Unit => Ty::Void,
            Type::Bool => Ty::Bool,
            Type::Int(int) => Ty::Int(*int),
            Type::F32 => Ty::F32,
            Type::F64 => Ty::F64,
            // An `i128` crosses as its bits, which a caller reads as signed.
            Type::U128 | Type::I128 => Ty::U128,
            Type::Record(i) => Ty::Struct(self.record(*i)),
            Type::Enum(i) => match self.api.enums[*i].is_bare() {
                true => Ty::Enum(self.enumeration(*i)),
                false => Ty::Struct(self.enumeration(*i)),
            },
            Type::Object(i) | Type::Slice(i) => Ty::Handle {
                object: *i,
                constant: false,
            },
            // Null is none.
            Type::Option(it) if !ty.is_plain() => self.ty(it),
            Type::Ref(m, it) => match (&**it, m) {
                (it, Mutability::Not) if it.is_plain() => self.ty(it),
                (it, Mutability::Mut) if it.is_plain() => Ty::InOut(Box::new(self.ty(it))),
                (Type::Object(i) | Type::Slice(i), Mutability::Not) => Ty::Ref(*i),
                (Type::Slice(i), Mutability::Mut) if self.api.objects[*i].form.is_bytes() => {
                    Ty::Mut(*i)
                }
                (it, _) => self.ty(it),
            },
            Type::Closure(closure) => self.closure(closure),
            Type::Option(_) | Type::Result(..) | Type::Tuple(_) | Type::Array(..) => {
                Ty::Struct(self.rt(&key(self.api, ty)))
            }
        }
    }

    /// The C function that a closure is: after its data, each value it takes, then for a `Result` outs for its value and error,
    /// returning whether it succeeded, or else its value. What owns an object is its handle, which the other side frees.
    fn closure(&self, closure: &Closure) -> Ty {
        let mut params: Vec<Ty> = closure.params.iter().map(|ty| self.ty(ty)).collect();
        let ok = self.ty(&closure.ok);
        let Some(err) = &closure.err else {
            return Ty::Fn(params, Box::new(ok));
        };
        let outs = [ok, self.ty(err)].into_iter().filter(|it| *it != Ty::Void);
        params.extend(outs.map(|it| Ty::Out(Box::new(it))));
        Ty::Fn(params, Box::new(Ty::Bool))
    }

    // ---- Functions

    /// The name of a closure's data, which follows it.
    pub fn data(param: &Param) -> String {
        join(&parameter(&param.name), "data")
    }

    /// The C type of the argument `arg` of `function`, whose type is `ty`. A lender whose borrow the result keeps is a handle, so
    /// that the result can keep the handle's value alive.
    fn argument(&self, function: &Function, arg: Arg, ty: &Type) -> Ty {
        match (ty.base(), function.keeps() == Some(arg)) {
            (Type::Object(i) | Type::Slice(i), true) => Ty::Handle {
                object: *i,
                constant: true,
            },
            _ => self.ty(ty),
        }
    }

    /// The C form of `function`, a method of `owner` if it has one.
    pub fn sig(&self, function: &Function, owner: Option<&Type>) -> Sig {
        let mut params = Vec::new();
        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            let ty = self.argument(function, Arg::Receiver, &receiver.of(self.api, owner));
            params.push(("self".to_string(), ty));
        }
        for (n, param) in function.params.iter().enumerate() {
            let ty = self.argument(function, Arg::Param(n), &param.ty);
            params.push((parameter(&param.name), ty));
            if matches!(param.ty.base(), Type::Closure(_)) {
                params.push((Self::data(param), Ty::Data));
            }
        }
        let is_checked =
            |it: &(String, Ty)| matches!(it.1, Ty::Handle { .. } | Ty::Ref(_) | Ty::Mut(_));
        let is_checked = params.iter().any(is_checked);
        let oks = function.oks();
        let ret = if oks.len() == 1 && function.err.is_none() && !function.is_group() {
            self.ty(&oks[0])
        } else {
            let names = (0..oks.len()).map(|n| Self::out(function, n));
            let slots = names
                .zip(oks)
                .chain(function.err.iter().map(|it| ("err".into(), it)));
            for (name, ty) in slots.filter(|it| *it.1 != Type::Unit) {
                params.push((name, Ty::Out(Box::new(self.ty(ty)))));
            }
            match function.err.is_some() || function.is_group() {
                true => Ty::Bool,
                false => Ty::Void,
            }
        };
        if is_checked {
            params.push(("status".to_string(), status_out()));
        }
        Sig {
            name: self.name(&function.path),
            params,
            ret,
        }
    }

    /// The name of the parameter that part `n` of a result goes through.
    pub fn out(function: &Function, n: usize) -> String {
        match function.oks().len() {
            1 => "out".into(),
            _ => format!("out{n}"),
        }
    }

    /// The functions that object `i` has for its handle, each with its signature.
    pub fn own(&self, i: usize) -> Vec<(Own, Sig)> {
        let object = &self.api.objects[i];
        let handle = |constant| Ty::Handle {
            object: i,
            constant,
        };
        let sig = |part: &str, params: Vec<(&str, Ty)>, ret: Ty| Sig {
            name: join(&self.object(i), part),
            params: params.into_iter().map(|(it, ty)| (it.into(), ty)).collect(),
            ret,
        };
        let len = ("len", Ty::Int(Int::Usize));
        let mut all = vec![(
            Own::Free,
            sig("free", vec![("self", handle(false))], Ty::Void),
        )];
        let mut own = vec![("self", handle(true))];
        if object.form.is_sliced() {
            own.push(("status", status_out()));
        }
        all.push((Own::AsRef, sig("as_ref", own, Ty::Ref(i))));
        if let Some(item) = object.form.block() {
            let ptr = ("ptr", Ty::In(Box::new(self.ty(item))));
            let params = vec![ptr, len.clone()];
            all.push((Own::View, sig("view", params, Ty::Ref(i))));
        }
        if object.form.is_bytes() {
            let params = vec![("self", handle(false)), ("status", status_out())];
            all.push((Own::AsMut, sig("as_mut", params, Ty::Mut(i))));
            let params = vec![("ptr", Ty::InOut(Box::new(Ty::Int(Int::U8)))), len.clone()];
            all.push((Own::ViewMut, sig("view_mut", params, Ty::Mut(i))));
        }
        if object.form == Form::String {
            let out = Ty::Out(Box::new(Ty::Ref(i)));
            let params = vec![("ptr", Ty::Text), len, ("out", out)];
            all.push((Own::ViewText, sig("view", params, Ty::Bool)));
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
            self.claim(join(&self.object(i), "ref"), what.clone())?;
            if it.form.is_bytes() {
                self.claim(join(&self.object(i), "mut"), what.clone())?;
            }
            for (_, sig) in self.own(i) {
                self.claim(sig.name, what.clone())?;
            }
        }
        for (owner, it) in api.all() {
            let what = format!("the function {}", it.path.join("::"));
            if it.is_group() && it.err.is_some() {
                return Err(format!(
                    "{what} returns a `Result` of an `Option` of a tuple that isn't plain, for which there is no C form"
                ));
            }
            let sig = self.sig(it, owner.as_ref());
            apart(sig.params.into_iter().map(|it| it.0), &what)?;
            self.claim(sig.name, what)?;
            types.extend(it.params.iter().map(|it| it.ty.clone()));
            types.extend(it.slots().map(|it| it.0.clone()));
        }
        for ty in types {
            self.claim_type(&ty)?;
        }
        Ok(())
    }

    fn claim_enum(&mut self, i: usize, it: &Enum, what: &str) -> Result<(), String> {
        if it.is_bare() {
            return Ok(());
        }
        self.claim(join(&self.enumeration(i), "tag"), what.to_string())?;
        let members = it.variants.iter().filter(|it| !it.fields.is_empty());
        let members = members.map(|it| member(&it.name));
        apart(members.chain(["tag".to_string()]), what)
    }

    /// Notes the structs that a type needs.
    fn claim_type(&mut self, ty: &Type) -> Result<(), String> {
        let mut all = Vec::new();
        each(ty, &mut |it| {
            if it.is_plain() && matches!(self.ty(it), Ty::Struct(_)) && self.api.path(it).is_none()
            {
                all.push(it.clone());
            }
        });
        for ty in all {
            let name = self.rt(&key(self.api, &ty));
            match self.structs.get(&name) {
                Some(old) if *old == ty => {}
                _ => {
                    self.claim(name.clone(), format!("`{name}`"))?;
                    self.structs.insert(name, ty);
                }
            }
        }
        Ok(())
    }
}

/// What each library has of its own.
const RUNTIME: [&str; 7] = [
    "contract",
    "status_message",
    "status_holder",
    "must_use",
    "hold",
    "hold_room",
    "release",
];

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
