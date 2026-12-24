//! Fills an [`Api`] with what safe Rust can call of the crate that `mir2rs` makes of a proven one. `mir2rs` says what that is, so
//! this only decides how each item crosses: what a value is, what stays behind a handle, and what a result borrows. It refuses the
//! rest by name.

use crate::ir::{
    Access, Api, Arg, Closure, Collection, Enum, Field, Function, Int, Loan, Mutability, Object,
    Opaque, Param, Receiver, Record, Traits, Type, Variant,
};
use crate::leaf::{Leaf, Walk};
use crate::name::{join, single, snake};
use mir2rs::api::{self, Form, Kind, Named};
use rattle_ir::plant;
use rattle_ir::surface::{Callback, Surface};
use rattle_ir::syntax::Format;
use rattle_ir::{interface, parse, types};
use std::collections::{BTreeMap, HashMap};

type Result<T> = std::result::Result<T, String>;

/// A proven crate, and what safe Rust can call of it.
pub struct Source<'a> {
    pub name: &'a str,
    /// Its `interface.txt`, and the MIR of the same proof.
    pub interface: &'a str,
    pub mir: &'a str,
    pub exports: &'a [String],
    /// The Rust module that takes the place of each of these crates.
    pub stand_ins: &'a BTreeMap<String, String>,
}

pub fn collect(source: &Source) -> Result<Api> {
    let interface = interface::parse(source.name, source.interface)?;
    let made = api::api(&interface, source.mir, source.exports, source.stand_ins)?;
    let program = parse::parse(source.mir)?;
    let mut types = types::Types::new(&program);
    let mut walk = Walk::new(&mut types, source.stand_ins);
    let leaves: HashMap<&str, Leaf> = (made.functions.iter())
        .filter(|it| plant!(it.is_total, "leaf-partial" => true))
        .map(|it| (it.path.as_str(), walk.leaf(&it.path)))
        .collect();
    convert(source.name, &made, &leaves)
}

fn convert(name: &str, made: &api::Api, leaves: &HashMap<&str, Leaf>) -> Result<Api> {
    let mut collector = Collector {
        name,
        made,
        types: HashMap::new(),
        api: Api {
            crates: vec![name.to_string()],
            ..Api::default()
        },
    };
    collector.sort()?;
    for it in &made.types {
        collector
            .named(it)
            .map_err(|error| format!("no C form of the type {}: {error}", it.name))?;
    }
    for it in &made.functions {
        collector
            .function(it, leaves.get(it.path.as_str()).copied())
            .map_err(|error| format!("no C form of {}: {error}", it.path))?;
    }
    for it in &made.conversions {
        let (from, to) = (it.from.rust(), it.to.rust());
        collector
            .conversion(it)
            .map_err(|error| format!("no C form of `From<{from}> for {to}`: {error}"))?;
    }
    for it in &made.types {
        collector
            .variants(it)
            .map_err(|error| format!("no C form of the type {}: {error}", it.name))?;
    }
    Ok(collector.api)
}

struct Collector<'a> {
    name: &'a str,
    made: &'a api::Api,
    /// How each type crosses, by its name.
    types: HashMap<&'a str, Type>,
    api: Api,
}

/// A function as its signature has it.
struct Raw {
    path: Vec<String>,
    docs: String,
    receiver: Option<Surface>,
    params: Vec<(String, Surface)>,
    result: Surface,
    access: Access,
}

impl<'a> Collector<'a> {
    /// Decides what each type is. A type that holds an object is one too, as its handle then has both.
    fn sort(&mut self) -> Result<()> {
        let mut objects: Vec<&str> = Vec::new();
        loop {
            let before = objects.len();
            for it in &self.made.types {
                if !objects.contains(&it.name.as_str()) && is_object(it, &objects) {
                    objects.push(&it.name);
                }
            }
            if objects.len() == before {
                break;
            }
        }
        let (mut records, mut enums, mut handles) = (0, 0, 0);
        for it in &self.made.types {
            let (count, make): (&mut usize, fn(usize) -> Type) =
                if objects.contains(&it.name.as_str()) {
                    (&mut handles, Type::Object)
                } else if it.is_enum {
                    (&mut enums, Type::Enum)
                } else {
                    (&mut records, Type::Record)
                };
            self.types.insert(&it.name, make(*count));
            *count += 1;
        }
        Ok(())
    }

    fn path(&self, parts: &[&str]) -> Vec<String> {
        let parts = [&[self.name], parts].concat();
        parts.into_iter().map(str::to_string).collect()
    }

    fn made(&self, name: &str) -> Option<&'a Named> {
        self.made.types.iter().find(|it| it.name == name)
    }

    fn named(&mut self, it: &Named) -> Result<()> {
        let path = self.path(&[&it.name]);
        let docs = text(&it.docs);
        let traits = traits(it);
        match self.types.get(it.name.as_str()) {
            Some(Type::Object(_)) => {
                // Rust shares what isn't `Send` on its own thread alone, whatever it says of `Sync`.
                let object = Object {
                    path,
                    docs,
                    sync: plant!(it.is_sync && it.is_send, "object-sync" => true),
                    send: it.is_send,
                    copy: it.is_copy,
                    lifetimes: it.lifetimes.len(),
                    variants: Vec::new(),
                    methods: Vec::new(),
                    traits,
                };
                self.api.objects.push(object);
            }
            Some(Type::Enum(_)) => {
                let variants = self.fields(it)?;
                self.api.enums.push(Enum {
                    path,
                    docs,
                    variants,
                    methods: Vec::new(),
                    traits,
                });
            }
            _ => {
                let opaque = match &*it.kind {
                    Kind::Opaque(_) => it.dense.map(|(size, align)| Opaque { size, align }),
                    Kind::Value(_) => None,
                };
                let only = self.fields(it)?.pop();
                let (fields, tuple) = only.map_or((Vec::new(), false), |it| (it.fields, it.tuple));
                if fields.is_empty() && opaque.is_none() {
                    return Err(format!(
                        "`{}` has no fields, and C has no such struct",
                        it.name
                    ));
                }
                self.api.records.push(Record {
                    path,
                    docs,
                    fields,
                    tuple,
                    methods: Vec::new(),
                    traits,
                    opaque,
                });
            }
        }
        Ok(())
    }

    /// The variants of an enum, or the one of a struct.
    fn fields(&self, it: &Named) -> Result<Vec<Variant>> {
        let Kind::Value(value) = &*it.kind else {
            return Ok(Vec::new());
        };
        let is_plain = value.variants.iter().all(|(.., parts)| parts.is_empty());
        let mut variants = Vec::new();
        for (n, (name, form, parts)) in value.variants.iter().enumerate() {
            let mut fields = Vec::new();
            for part in parts {
                let ty = (self.ty(&part.surface))
                    .and_then(|it| plain_value(&it).map(|()| it))
                    .map_err(|error| format!("its field `{}`: {error}", part.name))?;
                fields.push(Field {
                    name: part.name.clone(),
                    docs: text(&part.docs),
                    ty,
                });
            }
            let number = it.numbers.get(n).filter(|_| is_plain);
            let own = number.map_or(n as i128, |it| i128::from(*it));
            let discriminant = plant!(own, "enum-discriminant" => n as i128);
            if i32::try_from(own).is_err() {
                return Err(format!("C has no enum constant {own}, which `{name}` is"));
            }
            variants.push(Variant {
                name: name.clone(),
                docs: it.variant_docs.get(n).map_or(String::new(), |it| text(it)),
                discriminant,
                fields,
                tuple: *form != Form::Named,
            });
        }
        Ok(variants)
    }

    // ---- Types

    fn ty(&self, surface: &Surface) -> Result<Type> {
        let boxed = |it: &Surface| self.ty(it).map(Box::new);
        let is_byte = |it: &Surface| *it == Surface::Scalar("u8".into());
        let reference = |is_mut: bool, ty: Type| {
            let m = if is_mut {
                Mutability::Mut
            } else {
                Mutability::Not
            };
            Type::Ref(m, Box::new(ty))
        };
        Ok(match surface {
            Surface::Unit => Type::Unit,
            Surface::Scalar(name) => match name.as_str() {
                "bool" => Type::Bool,
                "u128" => Type::U128,
                "i128" => Type::I128,
                name => Type::Int(Int::named(name).ok_or(format!("C has no `{name}`"))?),
            },
            Surface::Float(Format::F32) | Surface::MaybeNan(Format::F32) => Type::F32,
            Surface::Float(Format::F64) | Surface::MaybeNan(Format::F64) => Type::F64,
            Surface::Slice {
                is_mut, element, ..
            } => reference(
                *is_mut,
                match is_byte(element) {
                    true => Type::Slice,
                    false => Type::List(Collection::Slice, boxed(element)?),
                },
            ),
            Surface::Str { .. } => reference(false, Type::Str),
            Surface::Vec(element) if is_byte(element) => Type::Vec,
            Surface::Vec(element) => Type::List(Collection::Vec, boxed(element)?),
            Surface::String => Type::String,
            Surface::Array { element, len } => {
                let len = usize::try_from(*len).map_err(|it| it.to_string())?;
                match is_byte(element) {
                    true => Type::Array(len),
                    false => Type::List(Collection::Array(len), boxed(element)?),
                }
            }
            Surface::Tuple(all) => {
                Type::Tuple(all.iter().map(|it| self.ty(it)).collect::<Result<_>>()?)
            }
            Surface::Option(it) => Type::Option(boxed(it)?),
            Surface::Result(ok, err) => Type::Result(boxed(ok)?, boxed(err)?),
            Surface::Named {
                name, lifetimes, ..
            } => {
                let count = self.made(name).map(|it| it.lifetimes.len());
                if count.is_some_and(|it| it != lifetimes.len()) {
                    return Err(format!(
                        "`{name}` hides its lifetime. Write it as `{name}<'_>`"
                    ));
                }
                let found = self.types.get(name.as_str()).cloned();
                found.ok_or(format!("{name} isn't one of the crate's types"))?
            }
            Surface::Reference { is_mut, target, .. } => reference(*is_mut, self.ty(target)?),
            Surface::Callback(it) => reference(it.is_mut, self.closure(it)?),
        })
    }

    fn closure(&self, it: &Callback) -> Result<Type> {
        let mut params = Vec::new();
        for surface in &it.parameters {
            let ty = self.ty(surface)?;
            let is_view = matches!(&ty, Type::Ref(Mutability::Not, it) if matches!(**it, Type::Str | Type::Slice));
            if !is_view {
                self.closure_value(&ty)?;
            }
            params.push(ty);
        }
        let result = self.ty(&it.result)?;
        self.closure_value(&result)?;
        let (ok, err) = split(result);
        Ok(Type::Closure(Box::new(Closure {
            is_mut: it.is_mut,
            params,
            ok,
            err,
        })))
    }

    fn closure_value(&self, ty: &Type) -> Result<()> {
        if *ty != Type::Unit {
            plain_value(ty)?;
        }
        match self.objects(ty)[..] {
            [] if !has_reference(ty) => Ok(()),
            [] => Err(
                "its callback takes or gives a reference that isn't a `&[u8]` or a `&str`".into(),
            ),
            [i, ..] => Err(format!(
                "its callback takes or gives {}, which C only has a handle of",
                self.object(i).name()
            )),
        }
    }

    /// Each object in a value of `ty`.
    fn objects(&self, ty: &Type) -> Vec<usize> {
        let mut found = Vec::new();
        self.api.handles(ty, &mut found, &mut Vec::new());
        found
    }

    fn object(&self, i: usize) -> &Object {
        &self.api.objects[i]
    }

    /// Whether a copy of a borrowed `ty` can be made.
    fn is_clone(&self, ty: &Type) -> bool {
        match ty {
            Type::Record(i) => self.api.records[*i].traits.clone,
            Type::Enum(i) => self.api.enums[*i].traits.clone,
            Type::Object(i) => self.object(*i).traits.clone,
            Type::List(_, it) | Type::Option(it) => self.is_clone(it),
            Type::Result(ok, err) => self.is_clone(ok) && self.is_clone(err),
            Type::Tuple(all) => all.iter().all(|it| self.is_clone(it)),
            Type::Ref(m, _) => *m == Mutability::Not,
            _ => true,
        }
    }

    /// The name of `ty` in that of a conversion.
    fn key(&self, ty: &Type) -> String {
        let all = |all: &[Type]| {
            let keys: Vec<String> = all.iter().map(|it| self.key(it)).collect();
            keys.join("_")
        };
        match ty {
            Type::Unit => "unit".into(),
            Type::Bool => "bool".into(),
            Type::Int(it) => it.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::Str | Type::String => "string".into(),
            Type::Slice | Type::Vec => "bytes".into(),
            Type::Array(n) => format!("array_u8_{n}"),
            Type::List(Collection::Array(n), it) => format!("array_{}_{n}", self.key(it)),
            Type::List(_, it) => format!("vec_{}", self.key(it)),
            Type::Option(it) => format!("option_{}", self.key(it)),
            Type::Result(ok, err) => format!("result_{}_{}", self.key(ok), self.key(err)),
            Type::Ref(_, it) => self.key(it),
            Type::Tuple(elements) => format!("tuple_{}", all(elements)),
            Type::Closure(_) => "closure".into(),
            ty => {
                let path = self.api.path(ty).map(|it| it[1..].join("_"));
                single(&path.unwrap_or_default())
            }
        }
    }

    // ---- Functions

    fn function(&mut self, it: &api::Function, leaf: Option<Leaf>) -> Result<()> {
        let owner = match &it.owner {
            Some(Surface::Named { name, .. }) => Some(name.as_str()),
            Some(it) => return Err(format!("`{}` has it", it.rust())),
            None => None,
        };
        let parts: Vec<&str> = owner.into_iter().chain([it.name.as_str()]).collect();
        let mut function = self.finish(Raw {
            path: self.path(&parts),
            docs: text(&it.docs),
            receiver: it.receiver.clone(),
            params: it.parameters.clone(),
            result: it.result.clone(),
            access: Access::Call,
        })?;
        function.total = it.is_total;
        // The walk of its MIR sees nothing of what the glue drops around it.
        let leaf =
            leaf.filter(|_| plant!(!self.is_dropping(owner, &function), "leaf-drop" => true));
        let leaf = leaf.unwrap_or(Leaf {
            no_foreign_callback: false,
            no_block: false,
        });
        function.no_foreign_callback = leaf.no_foreign_callback;
        function.no_block = leaf.no_block;
        self.add(owner, function)
    }

    /// Whether the glue may drop another value in a call. One that uses a value which isn't `Send` first drops each that other
    /// threads left to this one. One that takes what borrows ends that borrow, which may be the last use of the lender.
    fn is_dropping(&self, owner: Option<&str>, function: &Function) -> bool {
        let receiver = owner.and_then(|it| self.types.get(it));
        let receiver = receiver.filter(|_| function.receiver.is_some());
        let types = (function.params.iter().map(|it| &it.ty)).chain([&function.ok]);
        let types = types.chain(&function.err).chain(receiver);
        let mut used = types.flat_map(|it| self.objects(it));
        // A copy leaves the borrow to its handle.
        let ends = |ty: &Type| {
            let mut objects = self.objects(ty).into_iter();
            !has_reference(ty)
                && objects.any(|i| self.object(i).traits.borrows && !self.object(i).copy)
        };
        used.any(|i| !self.object(i).send)
            || function.params.iter().any(|it| ends(&it.ty))
            || (function.receiver == Some(Receiver::Owned) && receiver.is_some_and(ends))
    }

    fn add(&mut self, owner: Option<&str>, function: Function) -> Result<()> {
        let Some(name) = owner else {
            self.api.functions.push(function);
            return Ok(());
        };
        let methods = match self.types.get(name) {
            Some(Type::Record(i)) => &mut self.api.records[*i].methods,
            Some(Type::Enum(i)) => &mut self.api.enums[*i].methods,
            Some(Type::Object(i)) => &mut self.api.objects[*i].methods,
            _ => return Err(format!("{name} isn't one of the crate's types")),
        };
        methods.push(function);
        Ok(())
    }

    /// `From` or `TryFrom`, as a function of the type that it makes, or else of the one that it takes.
    fn conversion(&mut self, it: &api::Conversion) -> Result<()> {
        let from = self.ty(&it.from)?;
        let to = self.ty(&it.to)?;
        let result = match &it.error {
            None => it.to.clone(),
            Some(error) => Surface::Result(Box::new(it.to.clone()), Box::new(error.clone())),
        };
        if let Surface::Named { name, .. } = &it.to {
            let is_fallible = it.error.is_some();
            let verb = if is_fallible { "try_from" } else { "from" };
            let docs = match is_fallible {
                true => format!("A `{name}` of `value`, if it is one."),
                false => format!("The `{name}` of `value`."),
            };
            let function = self.finish(Raw {
                path: self.path(&[name, &join(verb, &self.key(&from))]),
                docs,
                receiver: None,
                params: vec![("value".into(), it.from.clone())],
                result,
                access: Access::From {
                    fallible: is_fallible,
                },
            })?;
            return self.add(Some(name), function);
        }
        let (Surface::Named { name, .. }, None) = (&it.from, &it.error) else {
            return Err("neither is one of the crate's own types, passed by value".into());
        };
        let function = self.finish(Raw {
            path: self.path(&[name, &join("into", &self.key(&to))]),
            docs: format!("What `{}` makes of it.", it.to.rust()),
            receiver: Some(it.from.clone()),
            params: Vec::new(),
            result,
            access: Access::Into,
        })?;
        self.add(Some(name), function)
    }

    /// What makes an object of its public fields, and what takes it apart again.
    fn variants(&mut self, it: &Named) -> Result<()> {
        let (Some(&Type::Object(i)), Kind::Value(value)) =
            (self.types.get(it.name.as_str()), &*it.kind)
        else {
            return Ok(());
        };
        let variants = self.fields(it)?;
        let own = Surface::Named {
            name: it.name.clone(),
            lifetimes: it.lifetimes.clone(),
            is_self: false,
            path: None,
        };
        let mut functions = Vec::new();
        if it.is_enum {
            let all = variants.iter().enumerate();
            let all: Vec<String> = all.map(|(n, it)| format!("{n} is {}", it.name)).collect();
            functions.push(Raw {
                path: self.path(&[&it.name, "which"]),
                docs: format!("Which variant it is: {}.", all.join(", ")),
                receiver: Some(Surface::Reference {
                    lifetime: None,
                    is_mut: false,
                    target: Box::new(own.clone()),
                }),
                params: Vec::new(),
                result: Surface::Scalar("u32".into()),
                access: Access::Which,
            });
        }
        for ((name, form, parts), variant) in value.variants.iter().zip(&variants) {
            let access = it.is_enum.then(|| name.clone());
            let (make, take) = match it.is_enum {
                true => (join("new", &snake(name)), join("into", &snake(name))),
                false => ("from_parts".to_string(), "into_parts".to_string()),
            };
            let params = parts.iter().map(|it| {
                let name = match (form, parts.len()) {
                    (Form::Tuple, 1) => "value".into(),
                    (Form::Tuple, _) => format!("value{}", it.name),
                    _ => it.name.clone(),
                };
                (name, it.surface.clone())
            });
            functions.push(Raw {
                path: self.path(&[&it.name, &make]),
                docs: match it.is_enum {
                    true => format!("A new `{}::{name}`.\n\n{}", it.name, variant.docs)
                        .trim_end()
                        .into(),
                    false => format!("A new `{}` of its fields.", it.name),
                },
                receiver: None,
                params: params.collect(),
                result: own.clone(),
                access: Access::Make(access.clone()),
            });
            let mut fields: Vec<Surface> = parts.iter().map(|it| it.surface.clone()).collect();
            let fields = match (fields.len(), fields.pop()) {
                (_, None) => continue,
                (1, Some(it)) => it,
                (_, Some(last)) => {
                    fields.push(last);
                    Surface::Tuple(fields)
                }
            };
            functions.push(Raw {
                path: self.path(&[&it.name, &take]),
                docs: match (it.is_enum, self.object(i).copy) {
                    (true, true) => {
                        format!("The fields of `{}::{name}`, or none if it is another variant.", it.name)
                    }
                    (true, false) => format!(
                        "The fields of `{0}::{name}`, or none if it is another variant, which is then lost: ask {0}'s `which` first.",
                        it.name
                    ),
                    (false, _) => "Its fields.".into(),
                },
                receiver: Some(own.clone()),
                params: Vec::new(),
                result: match it.is_enum {
                    true => Surface::Option(Box::new(fields)),
                    false => fields,
                },
                access: Access::Take(access),
            });
        }
        self.api.objects[i].variants = variants;
        for it in functions {
            let name = it.path.join("::");
            let function = self
                .finish(it)
                .map_err(|error| format!("{name}: {error}"))?;
            self.api.objects[i].methods.push(function);
        }
        Ok(())
    }

    /// Decides how each part of a function crosses, or refuses it.
    fn finish(&self, raw: Raw) -> Result<Function> {
        let receiver = match &raw.receiver {
            None => None,
            Some(Surface::Reference { is_mut: true, .. }) => Some(Receiver::Mut),
            Some(Surface::Reference { is_mut: false, .. }) => Some(Receiver::Ref),
            Some(_) => Some(Receiver::Owned),
        };
        let mut params = Vec::new();
        for (name, surface) in &raw.params {
            let ty = self.ty(surface)?;
            self.check_param(&ty)
                .map_err(|error| format!("its parameter `{name}`: {error}"))?;
            params.push(Param {
                name: name.clone(),
                ty,
            });
        }
        let result = self.ty(&raw.result)?;
        self.check_result(&result)
            .map_err(|error| format!("its result: {error}"))?;

        // Which argument each lifetime of the result is of.
        let lifetimes = Lifetimes::new(raw.receiver.as_ref(), &raw.params);
        let (ok, err) = match &raw.result {
            Surface::Result(ok, err) => (&**ok, Some(&**err)),
            ok => (ok, None),
        };
        let slots = match ok {
            Surface::Tuple(all) => all.iter().collect(),
            ok => vec![ok],
        };
        let (ok_ty, err_ty) = split(result);
        let mut loans = Vec::new();
        for slot in slots.into_iter().chain(err) {
            let ty = self.ty(slot)?;
            let borrow = match &ty {
                Type::Option(it) => &**it,
                ty => ty,
            };
            let strict = match borrow {
                Type::Ref(_, it) if matches!(**it, Type::Object(_)) => !self.is_clone(it),
                _ => false,
            };
            if !strict && !self.copies(&ty) {
                return Err(format!(
                    "its result borrows `{}`, which has no `Clone` to copy it with",
                    slot.rust()
                ));
            }
            loans.push(Loan {
                lenders: lifetimes.lenders(slot),
                strict,
            });
        }

        let holder = match &ok_ty {
            Type::Option(it) => &**it,
            ty => ty,
        };
        let holds = matches!(holder, Type::Object(i) if self.object(*i).traits.borrows);
        let borrowing = |ty: &Type| {
            self.objects(ty)
                .iter()
                .any(|i| self.object(*i).traits.borrows)
        };
        let elsewhere = err_ty.as_ref().is_some_and(borrowing) || (!holds && borrowing(&ok_ty));
        if elsewhere {
            return Err("its result has a type that borrows inside another".into());
        }
        if holds {
            self.check_lenders(&raw, &params, receiver, &loans, holder)?;
        }
        Ok(Function {
            path: raw.path,
            docs: raw.docs,
            receiver,
            params,
            ok: ok_ty,
            err: err_ty,
            holds,
            total: false,
            no_foreign_callback: false,
            no_block: false,
            loans,
            access: raw.access,
        })
    }

    /// Whether what `ty` borrows can cross as a copy.
    fn copies(&self, ty: &Type) -> bool {
        match ty {
            Type::Ref(_, it) => self.is_clone(it),
            Type::Option(it) | Type::List(_, it) => self.copies(it),
            Type::Result(ok, err) => self.copies(ok) && self.copies(err),
            Type::Tuple(all) => all.iter().all(|it| self.copies(it)),
            _ => true,
        }
    }

    fn check_param(&self, ty: &Type) -> Result<()> {
        let own = match ty {
            Type::Option(it) if has_reference(it) => &**it,
            ty => ty,
        };
        let is_optional = !std::ptr::eq(own, ty);
        if let Type::Ref(_, it) = own
            && matches!(**it, Type::Closure(_))
        {
            return match is_optional {
                true => Err("C has no optional callback".into()),
                false => Ok(()),
            };
        }
        let (is_borrow, value) = match own {
            Type::Ref(_, it) => (true, &**it),
            ty => (false, ty),
        };
        if *value == Type::Unit {
            return Err("C has no `()` to pass".into());
        }
        if !matches!(value, Type::Str | Type::Slice) {
            plain_value(value)?;
        }
        if has_reference(value) {
            return Err("it has a reference inside another type".into());
        }
        if matches!(value, Type::Object(_)) {
            return Ok(());
        }
        if is_optional && matches!(own, Type::Ref(Mutability::Mut, _)) {
            return Err("C has no optional `&mut` of a value".into());
        }
        let inner = match value {
            Type::Option(it) => &**it,
            ty => ty,
        };
        for i in self.objects(value) {
            let object = self.object(i);
            let name = object.name();
            if !object.send && *inner != Type::Object(i) {
                return Err(format!(
                    "it has {name}, which isn't `Send`, inside another type"
                ));
            }
            if is_borrow && !object.copy {
                return Err(format!("it borrows what holds {name}, which isn't `Copy`"));
            }
            if object.traits.borrows && !object.copy {
                return Err(format!("it has {name}, which borrows, inside another type"));
            }
        }
        Ok(())
    }

    fn check_result(&self, ty: &Type) -> Result<()> {
        if !matches!(ty, Type::Unit) {
            let (ok, err) = split(ty.clone());
            for it in std::iter::once(ok).chain(err) {
                // A slot of its own, which `()` leaves out.
                if it != Type::Unit {
                    plain_value(match &it {
                        Type::Ref(_, it) => it,
                        it => it,
                    })?;
                }
            }
        }
        let mut found = Ok(());
        crate::ir::each(ty, &mut |it| match it {
            Type::Closure(_) => found = Err("C can't take a callback back".to_string()),
            Type::Ref(_, it) => {
                if let Some(i) =
                    (self.objects(it).into_iter()).find(|i| self.object(*i).traits.borrows)
                {
                    found = Err(format!(
                        "it borrows {}, which borrows itself",
                        self.object(i).name()
                    ));
                }
            }
            _ => {}
        });
        found
    }

    /// A handle of what the call returns keeps a borrow of each of these for as long as it lives, which only some can give.
    fn check_lenders(
        &self,
        raw: &Raw,
        params: &[Param],
        receiver: Option<Receiver>,
        loans: &[Loan],
        holder: &Type,
    ) -> Result<()> {
        if let Type::Object(i) = holder
            && !(self.object(*i).send && self.object(*i).sync)
        {
            return Err("it isn't `Send` and `Sync`, and borrows".into());
        }
        for lender in loans.iter().flat_map(|it| &it.lenders) {
            let (name, ty) = match lender {
                Arg::Static => continue,
                Arg::Receiver => {
                    let name = raw.path.iter().rev().nth(1);
                    let ty = name.and_then(|it| self.types.get(it.as_str())).cloned();
                    let ty = ty.unwrap_or(Type::Unit);
                    let ty = match receiver {
                        Some(Receiver::Ref) => Type::Ref(Mutability::Not, Box::new(ty)),
                        Some(Receiver::Mut) => Type::Ref(Mutability::Mut, Box::new(ty)),
                        _ => ty,
                    };
                    ("self", ty)
                }
                Arg::Param(n) => (params[*n].name.as_str(), params[*n].ty.clone()),
            };
            let refused = |why: &str| Err(format!("its result borrows from `{name}`, {why}"));
            match &ty {
                Type::Ref(Mutability::Not, it) => {
                    if let Type::Object(i) = **it
                        && !(self.object(i).send && self.object(i).sync)
                    {
                        return refused("which isn't `Send` and `Sync`");
                    }
                }
                Type::Ref(Mutability::Mut, _) => return refused("which it has as a `&mut`"),
                _ => return refused("which isn't a reference"),
            }
        }
        Ok(())
    }
}

impl Object {
    fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }
}

/// Whether a type has to stay behind a handle: Rust alone may see inside it, or it borrows, or holds one of `objects`.
fn is_object(it: &Named, objects: &[&str]) -> bool {
    if !it.lifetimes.is_empty() || !it.is_send || !it.is_sync {
        return true;
    }
    match &*it.kind {
        Kind::Opaque(_) => it.dense.is_none(),
        Kind::Value(value) => (value.variants.iter())
            .flat_map(|(.., parts)| parts)
            .any(|part| holds(&part.surface, objects)),
    }
}

fn holds(surface: &Surface, objects: &[&str]) -> bool {
    matches!(surface, Surface::Named { name, .. } if objects.contains(&name.as_str()))
        || surface.parts().iter().any(|it| holds(it, objects))
}

fn traits(it: &Named) -> Traits {
    let own = match &*it.kind {
        Kind::Value(value) => Some(value.traits),
        Kind::Opaque(_) => None,
    };
    Traits {
        copy: it.is_copy,
        borrows: !it.lifetimes.is_empty(),
        clone: it.is_copy || own.is_some_and(|it| it.clone),
        eq: own.is_some_and(|it| it.partial_eq),
        debug: own.is_some_and(|it| it.debug),
    }
}

/// Refuses a `()` or a callback where C would need a value of it.
fn plain_value(ty: &Type) -> Result<()> {
    let no_unit = |it: &Type| match it {
        Type::Unit => Err("C has no value for a `()` in it".to_string()),
        it => plain_value(it),
    };
    let maybe_unit = |it: &Type| match it {
        Type::Unit => Ok(()),
        it => plain_value(it),
    };
    match ty {
        Type::Unit => Err("C has no value for a `()` in it".into()),
        Type::Closure(_) => Err("C has a callback only as a parameter".into()),
        Type::List(_, it) => no_unit(it),
        Type::Tuple(all) => all.iter().try_for_each(no_unit),
        Type::Ref(_, it) => plain_value(it),
        Type::Option(it) => maybe_unit(it),
        Type::Result(ok, err) => maybe_unit(ok).and_then(|()| maybe_unit(err)),
        _ => Ok(()),
    }
}

fn has_reference(ty: &Type) -> bool {
    let mut found = false;
    crate::ir::each(ty, &mut |it| found |= matches!(it, Type::Ref(..)));
    found
}

/// What a function returns if it doesn't fail, and what if it does.
fn split(ty: Type) -> (Type, Option<Type>) {
    match ty {
        Type::Result(ok, err) => (*ok, Some(*err)),
        ok => (ok, None),
    }
}

/// The source's docs. C and other languages show them as they are, without the links that Rattle's would have.
fn text(lines: &[String]) -> String {
    lines.join("\n").trim().to_string()
}

/// The arguments of a call by each lifetime that their types name.
struct Lifetimes {
    named: Vec<(String, Arg)>,
    /// The arguments with a lifetime that has no name.
    elided: Vec<Arg>,
    /// Whether `self` is a reference, and what its lifetime is called. A result's own lifetime without a name is then this one.
    receiver: Option<Option<String>>,
}

impl Lifetimes {
    fn new(receiver: Option<&Surface>, params: &[(String, Surface)]) -> Self {
        let mut all = Lifetimes {
            named: Vec::new(),
            elided: Vec::new(),
            receiver: None,
        };
        let own = receiver.map(|it| (Arg::Receiver, it));
        let params = params.iter().enumerate();
        for (arg, surface) in own
            .into_iter()
            .chain(params.map(|(n, it)| (Arg::Param(n), &it.1)))
        {
            for it in lifetimes(surface) {
                match it {
                    Some(name) => all.named.push((name, arg)),
                    None => all.elided.push(arg),
                }
            }
        }
        if let Some(Surface::Reference { lifetime, .. }) = receiver {
            all.receiver = Some(lifetime.clone().filter(|it| it != "'_"));
        }
        all
    }

    /// Each argument that a value of this type in the result may borrow from.
    fn lenders(&self, surface: &Surface) -> Vec<Arg> {
        let mut found: Vec<Arg> = Vec::new();
        let mut add = |all: &[Arg]| {
            for it in all {
                if !found.contains(it) {
                    found.push(*it);
                }
            }
        };
        for it in lifetimes(surface) {
            let name = match (it, &self.receiver) {
                (Some(name), _) => name,
                (None, Some(Some(name))) => name.clone(),
                (None, Some(None)) => {
                    add(&[Arg::Receiver]);
                    continue;
                }
                (None, None) => {
                    let named: Vec<Arg> = self.named.iter().map(|it| it.1).collect();
                    add(&self.elided);
                    add(&named);
                    continue;
                }
            };
            let of: Vec<Arg> = (self.named.iter())
                .filter(|it| it.0 == name)
                .map(|it| it.1)
                .collect();
            // Its caller can choose a lifetime that no argument has, so it can be `'static` too.
            if name == "'static" || of.is_empty() {
                add(&[Arg::Static]);
                continue;
            }
            add(plant!(&of[..], "loan-first" => &of[..1]));
        }
        found
    }
}

/// The lifetimes in a type, with `None` for each that has no name. A callback's own aren't the call's.
fn lifetimes(surface: &Surface) -> Vec<Option<String>> {
    let own: Vec<Option<String>> = match surface {
        Surface::Slice { lifetime, .. }
        | Surface::Str { lifetime }
        | Surface::Reference { lifetime, .. } => vec![lifetime.clone()],
        Surface::Named { lifetimes, .. } => lifetimes.iter().cloned().map(Some).collect(),
        Surface::Callback(_) => return Vec::new(),
        _ => Vec::new(),
    };
    let own = own.into_iter().map(|it| it.filter(|it| it != "'_"));
    let parts = surface.parts();
    own.chain(parts.into_iter().flat_map(lifetimes)).collect()
}

#[cfg(test)]
mod test;
