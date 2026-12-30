//! The C ABI that an [`Api`] becomes: every C name, and every function's C signature, decided once so that the header and
//! the Rattle under it agree.
//!
//! Names follow one rule: the library's name, then the item's path from its crate's root, each segment as Rattle spells it,
//! joined by `_`. A method's path goes through its type's. Two items that would share a name are refused.
//!
//! A plain value crosses by value. What owns an object takes its handle, `T *`, and what borrows one a `T_ref`, which names what
//! lent it, so that each use checks that Rust would still allow it.

use crate::collect::key;
use crate::ir::{
    Api, Arg, AsyncFunction, Closure, Enum, Form, Function, Int, Mutability, Param, Type, each,
};
use crate::name::{escape, join, member, parameter, single, snake};
use std::collections::{BTreeMap, BTreeSet};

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
    /// An enumeration, passed as a typedef of `int32_t`.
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
    /// `snek_status`: why a call failed a check of a handle, returned directly.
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

/// The C declaration of an asynchronous callback. It is separate from [`Sig`] because its
/// `cancelled` bit and callback-owned output slots are part of the wire contract.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AsyncSig {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub callback: Vec<(String, Ty)>,
    /// Whether it returns a status and gives the task through `out`, as it does if it takes a handle, whose check may fail.
    pub has_status: bool,
}

impl Sig {
    pub fn has_status(&self) -> bool {
        self.ret == Ty::Status
    }

    /// A single value or discriminant returned directly or through the final output.
    pub fn value(&self) -> &Ty {
        if !self.has_status() {
            return &self.ret;
        }
        match self.params.last() {
            Some((name, Ty::Out(ty))) if name == "out" || name == "matched" => ty,
            _ => &Ty::Void,
        }
    }

    fn checked(mut self, checked: bool, discriminant: bool) -> Self {
        if checked {
            let value = std::mem::replace(&mut self.ret, Ty::Status);
            if value != Ty::Void {
                let name = if discriminant { "matched" } else { "out" };
                self.params.push((name.into(), Ty::Out(Box::new(value))));
            }
        }
        self
    }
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
        // Hand-written APIs and locks need not have gone through collection.
        crate::collect::check_opaque(api)?;
        Self::for_names(api, lib)
    }

    /// The Python extension and the Node-API addon share these names but have no C value parameters.
    pub(crate) fn for_names(api: &'a Api, lib: &str) -> Result<Self, String> {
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

    /// The signed 32-bit type of an enumeration or of the tag beside its payload.
    pub fn tag(&self, i: usize) -> String {
        let name = self.enumeration(i);
        if self.api.enums[i].is_bare() {
            name
        } else {
            join(&name, "tag")
        }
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
            Type::F32 | Type::MaybeNanF32 => Ty::F32,
            Type::F64 | Type::MaybeNanF64 => Ty::F64,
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
        Sig {
            name: self.name(&function.path),
            params,
            ret,
        }
        .checked(is_checked, function.err.is_some() || function.is_group())
    }

    /// The input slots of the initiating call and the three output slots of its callback.
    pub fn async_sig(&self, it: &AsyncFunction) -> AsyncSig {
        let f = &it.function;
        let params = f
            .params
            .iter()
            .map(|p| (parameter(&p.name), self.ty(&p.ty)))
            .collect::<Vec<_>>();
        let has_status = params.iter().any(|it| matches!(it.1, Ty::Handle { .. }));
        let callback = ["cancelled", "error", "value"]
            .into_iter()
            .zip(&it.callback.params)
            .map(|(name, ty)| (name.to_string(), self.ty(ty)))
            .collect();
        AsyncSig {
            name: join(&self.name(&f.path), "async"),
            params,
            callback,
            has_status,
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
        all.push((
            Own::AsRef,
            sig("as_ref", vec![("self", handle(true))], Ty::Ref(i)).checked(true, false),
        ));
        if let Some(item) = object.form.block() {
            let ptr = ("ptr", Ty::In(Box::new(self.ty(item))));
            let params = vec![ptr, len.clone()];
            all.push((Own::View, sig("view", params, Ty::Ref(i))));
        }
        if object.form.is_bytes() {
            let params = vec![("self", handle(false))];
            all.push((
                Own::AsMut,
                sig("as_mut", params, Ty::Mut(i)).checked(true, false),
            ));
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
        if !api.async_functions.is_empty() {
            for name in ASYNC_RUNTIME {
                self.claim(self.rt(name), "the async runtime".into())?;
            }
        }
        for it in &api.async_functions {
            let what = format!("the async adapter of {}", it.function.path.join("::"));
            if &crate::collect::adapter(api, &it.function)? != it {
                return Err(format!("invalid callback signature for {what}"));
            }
            let sig = self.async_sig(it);
            let own = ["callback", "user_data"].into_iter();
            let own = own.chain(sig.has_status.then_some("out"));
            let params = sig.params.into_iter().map(|it| it.0);
            apart(params.chain(own.map(String::from)), &what)?;
            self.claim(join(&sig.name, "callback"), what.clone())?;
            self.claim(sig.name, what)?;
            types.extend(it.callback.params.iter().cloned());
            types.extend(it.function.params.iter().map(|p| p.ty.clone()));
        }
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
            let mut borrows = vec!["ref"];
            if it.form.is_bytes() {
                borrows.push("mut");
            }
            for borrow in borrows {
                let borrow = join(&self.object(i), borrow);
                self.claim(borrow.clone(), what.clone())?;
                self.claim(format!("{borrow}_is_some"), what.clone())?;
                if it.form.is_sliced() {
                    self.claim(format!("{borrow}_len"), what.clone())?;
                }
                if it.form.is_readable() {
                    self.claim(format!("{borrow}_hold"), what.clone())?;
                }
            }
            for (_, sig) in self.own(i) {
                self.claim(sig.name, what.clone())?;
            }
        }
        for i in self.returned() {
            let what = format!("the type {}", api.objects[i].path.join("::"));
            self.claim(format!("{}_callback_check", self.object(i)), what)?;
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

    /// The types with a handle that a callback returns, which C++ checks before the library takes one.
    pub fn returned(&self) -> BTreeSet<usize> {
        let mut all = BTreeSet::new();
        for param in self.api.all().flat_map(|(_, it)| &it.params) {
            if let Type::Closure(closure) = param.ty.base() {
                for ty in [&closure.ok].into_iter().chain(&closure.err) {
                    if let Type::Object(i) = ty.some() {
                        all.insert(*i);
                    }
                }
            }
        }
        all
    }

    fn claim_enum(&mut self, i: usize, it: &Enum, what: &str) -> Result<(), String> {
        if it.is_bare() {
            return Ok(());
        }
        self.claim(self.tag(i), what.to_string())?;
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
const RUNTIME: [&str; 8] = [
    "contract",
    "status_message",
    "abi_witness",
    "must_use",
    "hold",
    "hold_release",
    "hold_ptr",
    "hold_len",
];

const ASYNC_RUNTIME: [&str; 9] = [
    "dispatcher",
    "task",
    "task_cancel",
    "task_free",
    "work",
    "work_run",
    "set_dispatcher",
    "shutdown",
    "started",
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
