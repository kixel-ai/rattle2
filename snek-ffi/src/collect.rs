//! Fills an [`Api`] with what safe Rust can call of the crate that `mir2rs` makes of a proven one. `mir2rs` says what that is, so
//! this only decides how each item crosses: what is plain, what stays behind a handle, and what a result borrows. It refuses the
//! rest by name.

use crate::ir::{
    Access, Api, Arg, Closure, Enum, Field, Form, Function, Int, Mutability, Object, Opaque, Param,
    Receiver, Record, Type, Variant,
};
use crate::name::{join, single, snake};
use mir2rs::api::{self, Form as Shape, Kind, Named};
use rattle_ir::surface::{Callback, Surface};
use rattle_ir::syntax::Format;
use rattle_ir::types::Types;
use rattle_lower::export::ExportSchema;
use rattle_lower::mono::effects::EffectFlags;
use rattle_lower::mono::{Request, lower};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

type Result<T> = std::result::Result<T, String>;

/// What safe Rust can call of a proven crate, or of a library of several.
pub fn collect(source: &mir2rs::Library) -> Result<(Api, Sources)> {
    let mut made = source.api()?;
    for it in &mut made.types {
        // Rust's type may have more, as `mir2rs` derives them where it can.
        let shape = source.interface.types.get(&it.path);
        let has = |name: &str| shape.is_some_and(|it| it.implements.iter().any(|own| own == name));
        if let Kind::Value(value) = Rc::make_mut(&mut it.kind) {
            value.traits.clone &= has("Clone");
            value.traits.debug &= has("Debug");
        }
    }
    let mut api = convert(&source.name, &made, &effects(source, &made))?;
    api.crates.clone_from(&source.crates);
    let sources = sources(&source.name, &made);
    Ok((api, sources))
}

/// Where Rattle's source has each type and function of an [`Api`], by the path that the API has for it. Those that the crate has no
/// name for aren't here, nor is what the glue adds.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    pub types: HashMap<Vec<String>, String>,
    pub functions: HashMap<Vec<String>, String>,
    /// The number `T` for each type that borrows a `&[T]` in a private field, by its path in Rattle. The type has a `from_parts` that
    /// makes one of the slice, and an `into_parts` that gives the slice back.
    pub parts: BTreeMap<String, String>,
}

fn sources(name: &str, made: &api::Api) -> Sources {
    let place = |module: &Option<String>, parts: &[&str]| -> Vec<String> {
        let start = [name].into_iter().chain(module.as_deref());
        let all = start.chain(parts.iter().copied());
        all.map(str::to_string).collect()
    };
    let types = made.types.iter();
    let types: HashMap<_, _> = types
        .map(|it| (place(&it.module, &[&it.name]), it.path.clone()))
        .collect();
    let functions = made.functions.iter().map(|it| {
        let owner = it.owner.as_ref().map(path_of);
        let owner = owner.and_then(|path| types.iter().find(|it| it.1 == path));
        let path = match owner {
            Some((own, _)) => own.iter().cloned().chain([it.name.clone()]).collect(),
            None => place(&it.module, &[&it.name]),
        };
        (path, it.path.clone())
    });
    let functions = functions.collect();
    Sources {
        types,
        functions,
        parts: BTreeMap::new(),
    }
}

/// What each function that Rattle proved to end may do, by its path. One that isn't here may do anything.
fn effects<'a>(source: &mir2rs::Library, made: &'a api::Api) -> HashMap<&'a str, EffectFlags> {
    let stand_ins: Vec<String> = source.stand_ins.keys().cloned().collect();
    let mut types = Types::new(&source.program);
    let mut exports = ExportSchema::new(Vec::new(), None, &stand_ins);
    let mut paths = Vec::new();
    for it in made.functions.iter().filter(|it| it.is_total) {
        if exports.add(&mut types, &it.path, &[]).is_ok() {
            paths.push(it.path.as_str());
        }
    }
    let unit = lower(types, exports, &Request::default());
    let own = unit.exports.functions().zip(paths);
    own.filter_map(|((_, it), path)| Some((path, unit.effects[it.function?])))
        .collect()
}

fn convert(name: &str, made: &api::Api, effects: &HashMap<&str, EffectFlags>) -> Result<Api> {
    let mut collector = Collector {
        name,
        made,
        types: HashMap::new(),
        api: Api {
            crates: vec![name.to_string()],
            ..Api::default()
        },
    };
    let of_type = |it: &Named, error| format!("no C form of the type {}: {error}", it.name);
    collector.sort();
    for it in &made.types {
        collector.named(it).map_err(|error| of_type(it, error))?;
    }
    for it in &made.functions {
        collector
            .function(it, effects.get(it.path.as_str()).copied())
            .map_err(|error| format!("no C form of {}: {error}", it.path))?;
    }
    for it in &made.conversions {
        let (from, to) = (it.from.rust(), it.to.rust());
        collector
            .conversion(it)
            .map_err(|error| format!("no C form of `From<{from}> for {to}`: {error}"))?;
    }
    for it in &made.types {
        collector.derived(it).map_err(|error| of_type(it, error))?;
    }
    // Each may have lists and tuples that nothing else has.
    let mut i = 0;
    while i < collector.api.objects.len() {
        collector.parts(i)?;
        i += 1;
    }
    Ok(collector.api)
}

struct Collector<'a> {
    name: &'a str,
    made: &'a api::Api,
    /// How each type of the crate crosses, by its path in MIR. Two modules can each have one of the same name.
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

/// What Rust can do with a value of a type.
#[derive(Clone, Copy)]
struct Traits {
    clone: bool,
    eq: bool,
    hash: bool,
}

impl<'a> Collector<'a> {
    /// Decides which types are plain, and names each. One that holds an object isn't plain, nor one that lends a part of itself,
    /// as a value that crosses as a copy has no place to lend from.
    fn sort(&mut self) {
        let mut objects: Vec<&str> = self.made.functions.iter().flat_map(lenders).collect();
        loop {
            let before = objects.len();
            for it in &self.made.types {
                if !objects.contains(&it.path.as_str()) && is_object(it, &objects) {
                    objects.push(&it.path);
                }
            }
            if objects.len() == before {
                break;
            }
        }
        for it in &self.made.types {
            let (path, docs) = (self.path(&it.module, &[&it.name]), text(&it.docs));
            let methods = Vec::new();
            let ty = if objects.contains(&it.path.as_str()) {
                self.api.objects.push(Object {
                    path,
                    docs,
                    form: Form::Hidden,
                    sync: it.is_sync,
                    lifetimes: it.lifetimes.len(),
                    methods,
                });
                Type::Object(self.api.objects.len() - 1)
            } else if it.is_enum {
                self.api.enums.push(Enum {
                    path,
                    docs,
                    variants: Vec::new(),
                    methods,
                    is_kind: false,
                });
                Type::Enum(self.api.enums.len() - 1)
            } else {
                self.api.records.push(Record {
                    path,
                    docs,
                    fields: Vec::new(),
                    tuple: false,
                    methods,
                    opaque: None,
                });
                Type::Record(self.api.records.len() - 1)
            };
            self.types.insert(&it.path, ty);
        }
    }

    fn path(&self, module: &Option<String>, parts: &[&str]) -> Vec<String> {
        let start = [self.name].into_iter().chain(module.as_deref());
        let all = start.chain(parts.iter().copied());
        all.map(str::to_string).collect()
    }

    /// The type that MIR has at this path.
    fn made(&self, path: &str) -> Option<&'a Named> {
        self.made.types.iter().find(|it| it.path == path)
    }

    /// The path of a method of a type.
    fn below(&self, owner: &Type, name: &str) -> Vec<String> {
        let path = self.api.path(owner).cloned().unwrap_or_default();
        path.into_iter().chain([name.to_string()]).collect()
    }

    /// Fills in what a type has.
    fn named(&mut self, it: &Named) -> Result<()> {
        let mut variants = self.variants(it)?;
        match self.types.get(it.path.as_str()) {
            Some(&Type::Object(i)) => {
                if !it.is_send {
                    return Err(
                        "it isn't `Send`, and no handle has a value that stays on one thread"
                            .into(),
                    );
                }
                self.api.objects[i].form = match (it.is_enum, variants.is_empty()) {
                    (_, true) => Form::Hidden,
                    (true, _) => Form::Enum(variants),
                    (false, _) => Form::Struct(variants.remove(0).fields),
                };
            }
            Some(&Type::Enum(i)) => self.api.enums[i].variants = variants,
            Some(&Type::Record(i)) => {
                let record = &mut self.api.records[i];
                if let Some(only) = variants.pop() {
                    (record.fields, record.tuple) = (only.fields, only.tuple);
                }
                if let Kind::Opaque(_) = &*it.kind {
                    record.opaque = it.room.map(|(size, align)| Opaque { size, align });
                }
                if record.fields.is_empty() && record.opaque.is_none() {
                    let name = &it.name;
                    return Err(format!("`{name}` has no fields, and C has no such struct"));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The variants of an enum, or the one of a struct.
    fn variants(&mut self, it: &Named) -> Result<Vec<Variant>> {
        let Kind::Value(value) = &*it.kind else {
            return Ok(Vec::new());
        };
        let is_bare = value.variants.iter().all(|(.., parts)| parts.is_empty());
        let mut variants = Vec::new();
        for (n, (name, form, parts)) in value.variants.iter().enumerate() {
            let mut fields = Vec::new();
            for part in parts {
                let ty = (self.ty(&part.surface))
                    .and_then(|ty| self.check_part(&ty, !it.lifetimes.is_empty()).map(|()| ty))
                    .map_err(|error| format!("its field `{}`: {error}", part.name))?;
                fields.push(Field {
                    name: plain(&part.name),
                    docs: text(&part.docs),
                    ty,
                });
            }
            let number = it.numbers.get(n).filter(|_| is_bare);
            let discriminant = number.map_or(n as i128, |it| i128::from(*it));
            if i32::try_from(discriminant).is_err() {
                return Err(format!(
                    "C has no enum constant {discriminant}, which `{name}` is"
                ));
            }
            variants.push(Variant {
                name: plain(name),
                docs: it.variant_docs.get(n).map_or(String::new(), |it| text(it)),
                discriminant,
                fields,
                tuple: *form != Shape::Named,
            });
        }
        Ok(variants)
    }

    // ---- Types

    fn ty(&mut self, surface: &Surface) -> Result<Type> {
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
            } => reference(*is_mut, Type::Slice(self.list(element)?)),
            Surface::Str { .. } => reference(false, Type::Slice(self.object(Form::String))),
            Surface::Vec(element) => Type::Object(self.list(element)?),
            Surface::String => Type::Object(self.object(Form::String)),
            Surface::Array { element, len } => {
                let len = usize::try_from(*len).map_err(|it| it.to_string())?;
                match self.ty(element)? {
                    Type::Unit => return Err(NO_UNIT.into()),
                    it if it.is_plain() && len == 0 => {
                        return Err("C has no array without items".into());
                    }
                    it if it.is_plain() => Type::Array(len, Box::new(it)),
                    it => {
                        self.check_part(&it, false)?;
                        Type::Object(self.object(Form::Array(len, it)))
                    }
                }
            }
            Surface::Tuple(all) => {
                let all = self.all(all)?;
                if all.contains(&Type::Unit) {
                    return Err(NO_UNIT.into());
                }
                match all.iter().all(Type::is_plain) {
                    true => Type::Tuple(all),
                    false => {
                        all.iter().try_for_each(|it| self.check_part(it, false))?;
                        Type::Object(self.object(Form::Tuple(all)))
                    }
                }
            }
            Surface::Option(it) => match self.ty(it)? {
                it @ Type::Option(_) if !it.is_plain() => {
                    return Err("C has no `Option` of an `Option` that isn't plain".into());
                }
                it => Type::Option(Box::new(it)),
            },
            Surface::Result(ok, err) => {
                let both = [self.ty(ok)?, self.ty(err)?];
                if !both.iter().all(Type::is_plain) {
                    return Err(
                        "C has a `Result` that isn't plain only as all that a function returns"
                            .into(),
                    );
                }
                let [ok, err] = both.map(Box::new);
                Type::Result(ok, err)
            }
            Surface::Named { name, .. } => {
                let path = path_of(surface);
                let found = self.types.get(path).cloned();
                found.ok_or(format!("{name} isn't one of the crate's types"))?
            }
            Surface::Reference { is_mut, target, .. } => match self.ty(target)? {
                Type::Unit => return Err(NO_UNIT.into()),
                it if it.is_plain() || it.is_object() => reference(*is_mut, it),
                _ => return Err(NO_NESTED.into()),
            },
            Surface::Callback(it) => reference(it.is_mut, self.closure(it)?),
        })
    }

    fn all(&mut self, all: &[Surface]) -> Result<Vec<Type>> {
        all.iter().map(|it| self.ty(it)).collect()
    }

    fn list(&mut self, element: &Surface) -> Result<usize> {
        let item = self.ty(element)?;
        if item == Type::Unit {
            return Err(NO_UNIT.into());
        }
        self.check_part(&item, false)?;
        Ok(self.object(Form::List(item)))
    }

    /// The object of a type that the crate has no name for.
    fn object(&mut self, form: Form) -> usize {
        let known = self.api.objects.iter().position(|it| it.form == form);
        if let Some(i) = known.filter(|_| !matches!(form, Form::Hidden | Form::Struct(_))) {
            return i;
        }
        let parts: Vec<&Type> = match &form {
            Form::List(it) | Form::Array(_, it) => vec![it],
            Form::Tuple(all) => all.iter().collect(),
            _ => Vec::new(),
        };
        let is_sync = |it: &&Type| match it.some() {
            Type::Object(i) => self.api.objects[*i].sync,
            _ => true,
        };
        let sync = parts.iter().all(is_sync);
        let keys: Vec<String> = parts.iter().map(|it| self.key(it)).collect();
        let (name, docs) = match &form {
            Form::String => ("String".to_string(), "Text: a `String`."),
            it if it.is_bytes() => ("Bytes".to_string(), "Bytes: a `Vec<u8>`."),
            Form::List(_) => (format!("Vec_{}", keys[0]), "A `Vec`."),
            Form::Array(n, _) => (format!("Array_{}_{n}", keys[0]), "An array."),
            _ => (format!("Tuple_{}", keys.join("_")), "A tuple."),
        };
        self.api.objects.push(Object {
            path: self.path(&None, &[&name]),
            docs: docs.into(),
            form,
            sync,
            lifetimes: 0,
            methods: Vec::new(),
        });
        self.api.objects.len() - 1
    }

    fn closure(&mut self, it: &Callback) -> Result<Type> {
        let params = self.all(&it.parameters)?;
        let (ok, err) = match &*it.result {
            Surface::Result(ok, err) => (self.ty(ok)?, Some(self.ty(err)?)),
            ok => (self.ty(ok)?, None),
        };
        if params.contains(&Type::Unit) {
            return Err(NO_UNIT.into());
        }
        for it in params.iter().chain([&ok]).chain(&err) {
            self.check_part(it, false)
                .map_err(|error| format!("what its callback takes or gives: {error}"))?;
        }
        Ok(Type::Closure(Box::new(Closure {
            is_mut: it.is_mut,
            params,
            ok,
            err,
        })))
    }

    /// Checks what a field, an item or a value of a callback is. Only a type with a lifetime has a borrow in it.
    fn check_part(&self, ty: &Type, is_borrowing: bool) -> Result<()> {
        match ty.some() {
            it if it.is_plain() => Ok(()),
            Type::Object(i) if self.api.objects[*i].lifetimes > 0 => {
                let name = self.api.objects[*i].name();
                Err(format!("it has {name}, which borrows, inside another type"))
            }
            Type::Object(_) => Ok(()),
            Type::Ref(Mutability::Not, it) if is_borrowing && !it.is_plain() => match ty {
                Type::Option(_) => Err("C has no optional borrow in a field".into()),
                _ => Ok(()),
            },
            _ => Err(NO_NESTED.into()),
        }
    }

    /// The name of `ty` in that of a conversion, or of a type made of it.
    fn key(&self, ty: &Type) -> String {
        key(&self.api, ty)
    }

    fn traits(&self, ty: &Type) -> Traits {
        let all = Traits {
            clone: true,
            eq: true,
            hash: true,
        };
        let and = |parts: Vec<&Type>| {
            parts.into_iter().fold(all, |all, it| {
                let it = self.traits(it);
                Traits {
                    clone: all.clone && it.clone,
                    eq: all.eq && it.eq,
                    hash: all.hash && it.hash,
                }
            })
        };
        match ty {
            Type::F32 | Type::F64 => Traits {
                eq: false,
                hash: false,
                ..all
            },
            Type::Array(_, it) | Type::Option(it) | Type::Ref(_, it) => self.traits(it),
            Type::Result(ok, err) => and(vec![ok, err]),
            Type::Tuple(parts) => and(parts.iter().collect()),
            Type::Object(i) | Type::Slice(i) => match &self.api.objects[*i].form {
                Form::String => all,
                Form::List(it) | Form::Array(_, it) => self.traits(it),
                Form::Tuple(parts) => and(parts.iter().collect()),
                _ => self.traits_of(ty),
            },
            Type::Record(_) | Type::Enum(_) => self.traits_of(ty),
            _ => all,
        }
    }

    /// Those of a type that the crate has a name for.
    fn traits_of(&self, ty: &Type) -> Traits {
        let path = self.types.iter().find(|it| it.1 == ty).map(|it| *it.0);
        let made = path.and_then(|it| self.made(it));
        let clone = |it: &Named| match &*it.kind {
            Kind::Value(value) => value.traits.clone,
            Kind::Opaque(_) => false,
        };
        Traits {
            clone: made.is_some_and(|it| it.is_copy || clone(it)),
            eq: made.is_some_and(|it| it.is_eq),
            hash: made.is_some_and(|it| it.is_hash),
        }
    }

    // ---- Functions

    fn function(&mut self, it: &api::Function, effects: Option<EffectFlags>) -> Result<()> {
        let owner = (it.owner.as_ref())
            .map(|it| match self.types.get(path_of(it)) {
                Some(ty) => Ok(ty.clone()),
                None => Err(format!(
                    "`{}` has it, which isn't one of the crate's types",
                    it.rust()
                )),
            })
            .transpose()?;
        let owner = owner.as_ref();
        let path = match owner {
            Some(owner) => self.below(owner, &it.name),
            None => self.path(&it.module, &[&it.name]),
        };
        let mut function = self.finish(Raw {
            path,
            docs: text(&it.docs),
            receiver: it.receiver.clone(),
            params: it.parameters.clone(),
            result: it.result.clone(),
            access: Access::Call,
        })?;
        function.total = it.is_total;
        // Its MIR says nothing of what the glue drops around it.
        let is_dropping = self.is_dropping(owner, &function);
        let effects = effects.filter(|_| !is_dropping);
        function.no_foreign_callback =
            effects.is_some_and(|it| !it.intersects(EffectFlags::MAY_CALLBACK));
        function.no_block = effects.is_some_and(EffectFlags::is_leaf);
        match owner {
            Some(owner) => self.methods(owner).push(function),
            None => self.api.functions.push(function),
        }
        Ok(())
    }

    /// Whether the glue may drop another value in a call. One that takes what borrows ends that borrow, which may be the last
    /// use of the lender.
    fn is_dropping(&self, owner: Option<&Type>, function: &Function) -> bool {
        let own = owner.filter(|_| function.receiver == Some(Receiver::Owned));
        let mut taken = function.params.iter().map(|it| &it.ty).chain(own);
        taken.any(|it| matches!(it.some(), Type::Object(i) if self.api.objects[*i].lifetimes > 0))
    }

    fn methods(&mut self, ty: &Type) -> &mut Vec<Function> {
        match ty {
            Type::Record(i) => &mut self.api.records[*i].methods,
            Type::Enum(i) => &mut self.api.enums[*i].methods,
            Type::Object(i) => &mut self.api.objects[*i].methods,
            _ => &mut self.api.functions,
        }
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
            let fallible = it.error.is_some();
            let (verb, docs) = match fallible {
                true => ("try_from", format!("A `{name}` of `value`, if it is one.")),
                false => ("from", format!("The `{name}` of `value`.")),
            };
            let function = self.finish(Raw {
                path: self.below(&to, &join(verb, &snake(&self.key(&from)))),
                docs,
                receiver: None,
                params: vec![("value".into(), it.from.clone())],
                result,
                access: Access::From { fallible },
            })?;
            self.methods(&to).push(function);
            return Ok(());
        }
        let (Surface::Named { .. }, None) = (&it.from, &it.error) else {
            return Err("neither is one of the crate's own types, passed by value".into());
        };
        let function = self.finish(Raw {
            path: self.below(&from, &join("into", &snake(&self.key(&to)))),
            docs: format!("What `{}` makes of it.", it.to.rust()),
            receiver: Some(it.from.clone()),
            params: Vec::new(),
            result,
            access: Access::Into,
        })?;
        self.methods(&from).push(function);
        Ok(())
    }

    /// Decides how each part of a function crosses, or refuses it.
    fn finish(&mut self, raw: Raw) -> Result<Function> {
        let receiver = match &raw.receiver {
            None => None,
            Some(Surface::Reference { is_mut: true, .. }) => Some(Receiver::Mut),
            Some(Surface::Reference { is_mut: false, .. }) => Some(Receiver::Ref),
            Some(_) => Some(Receiver::Owned),
        };
        let mut params = Vec::new();
        for (name, surface) in &raw.params {
            let ty = self
                .ty(surface)
                .and_then(|ty| self.check_param(ty))
                .map_err(|error| format!("its parameter `{name}`: {error}"))?;
            let name = name.clone();
            params.push(Param { name, ty });
        }

        // A tuple isn't one value where it is all that a function returns.
        let (ok, err) = match &raw.result {
            Surface::Result(ok, err) => (&**ok, Some(&**err)),
            ok => (ok, None),
        };
        let tuple = match ok {
            Surface::Tuple(all) => Some((all, false)),
            Surface::Option(it) => match &**it {
                Surface::Tuple(all) => Some((all, true)),
                _ => None,
            },
            _ => None,
        };
        let in_result = |error: String| format!("its result: {error}");
        let mut slots: Vec<&Surface> = vec![ok];
        let mut ok_ty = None;
        if let Some((all, is_option)) = tuple {
            let parts = self.all(all).map_err(in_result)?;
            if parts.contains(&Type::Unit) {
                return Err(in_result(NO_UNIT.into()));
            }
            let is_plain = parts.iter().all(Type::is_plain);
            let whole = Type::Tuple(parts);
            ok_ty = Some(match is_option {
                true => Type::Option(Box::new(whole)),
                false => whole,
            });
            if !is_plain {
                slots = all.iter().collect();
            }
        }
        let ok_ty = match ok_ty {
            Some(it) => it,
            None => self.ty(ok).map_err(in_result)?,
        };
        let err_ty = err.map(|it| self.ty(it)).transpose().map_err(in_result)?;

        // Which argument each lifetime of the result is of.
        let lifetimes = Lifetimes::new(raw.receiver.as_ref(), &raw.params);
        let mut loans = Vec::new();
        for slot in slots.into_iter().chain(err) {
            let ty = self.ty(slot)?;
            self.check_slot(&ty).map_err(in_result)?;
            let lenders = lifetimes.lenders(slot);
            if let [one, two, ..] = lenders[..] {
                let name = |it| match it {
                    Arg::Param(n) => params[n].name.as_str(),
                    _ => "self",
                };
                return Err(format!(
                    "its result borrows from both `{}` and `{}`, and a borrow is of one value",
                    name(one),
                    name(two)
                ));
            }
            // Its caller can choose a lifetime that no argument has, so it can be `'static` too.
            let is_static = || (!lifetimes_of(slot).is_empty()).then_some(Arg::Static);
            loans.push(lenders.first().copied().or_else(is_static));
        }

        let mut function = Function {
            path: raw.path,
            docs: raw.docs,
            receiver,
            params,
            ok: ok_ty,
            err: err_ty,
            holds: false,
            rebuilds: false,
            total: false,
            no_foreign_callback: false,
            no_block: false,
            loans,
            access: raw.access,
        };
        let borrows = |ty: &Type| match ty.some() {
            Type::Object(i) if self.api.objects[*i].lifetimes > 0 => Some(*i),
            _ => None,
        };
        let holder = borrows(&function.ok);
        if holder.is_none() && function.slots().any(|it| borrows(it.0).is_some()) {
            return Err("its result has a type that borrows inside another".into());
        }
        if function.err.as_ref().and_then(borrows).is_some() {
            return Err("its result has a type that borrows inside another".into());
        }
        if let Some(i) = holder {
            if !self.api.objects[i].sync {
                return Err("it isn't `Sync`, and borrows".into());
            }
            function.holds = true;
        }
        for loan in &function.loans {
            self.check_lender(&raw.receiver, &function.params, *loan, function.holds)?;
        }
        let surfaces = raw.params.iter().map(|it| &it.1);
        function.rebuilds = (surfaces.chain(&raw.receiver).chain([&raw.result]))
            .any(|it| self.is_rebuilt(it, &mut Vec::new()));
        Ok(function)
    }

    fn check_param(&self, ty: Type) -> Result<Type> {
        match &ty {
            Type::Unit => Err("C has no `()` to pass".into()),
            Type::Option(it) if !ty.is_plain() => match &**it {
                Type::Ref(_, it) if matches!(**it, Type::Closure(_)) => {
                    Err("C has no optional callback".into())
                }
                Type::Ref(Mutability::Not, it) if it.is_plain() => Err(NO_OPTIONAL.into()),
                Type::Ref(Mutability::Mut, _) => Err("C has no optional `&mut`".into()),
                _ => Ok(ty),
            },
            _ => Ok(ty),
        }
    }

    /// Checks one part of what a function returns.
    fn check_slot(&self, ty: &Type) -> Result<()> {
        let Type::Ref(m, it) = ty.some() else {
            return Ok(());
        };
        if let Type::Closure(_) = **it {
            return Err("C can't take a callback back".into());
        }
        let (Type::Object(i) | Type::Slice(i)) = **it else {
            return match (m, ty) {
                (Mutability::Mut, _) => Err("it borrows a plain value as a `&mut`".into()),
                (_, Type::Option(_)) => Err(NO_OPTIONAL.into()),
                _ => Ok(()),
            };
        };
        let object = &self.api.objects[i];
        let why = if object.lifetimes > 0 {
            ", which borrows itself"
        } else if !object.sync {
            ", which isn't `Sync`"
        } else if *m == Mutability::Mut && !object.form.is_bytes() {
            " as a `&mut`"
        } else {
            return Ok(());
        };
        Err(format!("it borrows {}{why}", object.name()))
    }

    /// Checks that `lender` can lend what a call returns: each use of a borrow checks that its lender, a value behind a handle,
    /// is as it was. If the call `holds` it, a handle of what it returns keeps a shared borrow of it for as long as it lives.
    fn check_lender(
        &self,
        receiver: &Option<Surface>,
        params: &[Param],
        lender: Option<Arg>,
        holds: bool,
    ) -> Result<()> {
        let (name, ty) = match lender {
            None | Some(Arg::Static) => return Ok(()),
            Some(Arg::Receiver) => {
                let (target, m) = match receiver {
                    Some(Surface::Reference { is_mut, target, .. }) => (&**target, Some(*is_mut)),
                    Some(it) => (it, None),
                    None => return Err("its result borrows from no argument".into()),
                };
                let own = self.types.get(path_of(target)).cloned();
                let own = own.unwrap_or(Type::Unit);
                ("self", m.map_or(own.clone(), |it| reference(it, own)))
            }
            Some(Arg::Param(n)) => (params[n].name.as_str(), params[n].ty.clone()),
        };
        let why = match ty.some() {
            Type::Ref(_, it) if it.is_plain() => "which is plain, and crosses as a copy",
            Type::Ref(Mutability::Mut, _) if holds => "which it has as a `&mut`",
            Type::Ref(_, it) => match **it {
                Type::Object(i) if holds && self.api.objects[i].lifetimes > 0 => {
                    "which borrows itself"
                }
                Type::Object(i) | Type::Slice(i) if holds && !self.api.objects[i].sync => {
                    "which isn't `Sync`"
                }
                _ if holds && ty.some() != &ty => "which is optional",
                _ => return Ok(()),
            },
            _ => "which the call takes",
        };
        Err(format!("its result borrows from `{name}`, {why}"))
    }

    /// Whether a value has a list whose items `mir2rs` converts one by one, as they are laid out in another way in MIR.
    fn is_rebuilt(&self, surface: &Surface, seen: &mut Vec<String>) -> bool {
        match surface {
            Surface::Vec(it) if !self.is_exact(it) => true,
            Surface::Named { .. } if !seen.iter().any(|it| it == path_of(surface)) => {
                seen.push(path_of(surface).to_string());
                let Some(Kind::Value(value)) = self.made(path_of(surface)).map(|it| &*it.kind)
                else {
                    return false;
                };
                let mut parts = value.variants.iter().flat_map(|(.., parts)| parts);
                parts.any(|it| self.is_rebuilt(&it.surface, seen))
            }
            it => (it.parts().iter()).any(|it| self.is_rebuilt(it, seen)),
        }
    }

    fn is_exact(&self, surface: &Surface) -> bool {
        match surface {
            Surface::Unit | Surface::Float(_) | Surface::MaybeNan(_) => true,
            Surface::Scalar(name) => !name.ends_with("128"),
            Surface::Array { element, .. } => self.is_exact(element),
            Surface::Named { .. } => {
                match self
                    .made(path_of(surface))
                    .map(|it| (it.is_enum, &*it.kind))
                {
                    Some((false, Kind::Opaque(_))) => true,
                    Some((false, Kind::Value(it))) => it.order.is_some(),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    // ---- What the glue adds

    /// What Rattle derives for a type of the crate.
    fn derived(&mut self, it: &Named) -> Result<()> {
        let ty = self.types[it.path.as_str()].clone();
        let debug = matches!(&*it.kind, Kind::Value(value) if value.traits.debug);
        if debug {
            let path = self.api.path(&ty).cloned().unwrap_or_default();
            let mut function = made_up(
                &path,
                "debug",
                "What Rust's `{:?}` writes of it.",
                Access::Debug,
            );
            function.ok = Type::Object(self.object(Form::String));
            self.methods(&ty).push(function);
        }
        if !ty.is_object() {
            self.compared(&ty);
        }
        Ok(())
    }

    /// `==` where Rattle derives it, and a hash unless the crate has its own.
    fn compared(&mut self, ty: &Type) {
        let traits = self.traits(ty);
        if !traits.eq {
            return;
        }
        let path = self.api.path(ty).cloned().unwrap_or_default();
        let docs = "Whether the two are equal.";
        let mut eq = made_up(&path, "eq", docs, Access::Eq);
        eq.params = vec![Param {
            name: "other".into(),
            ty: Receiver::Ref.of(&self.api, ty),
        }];
        eq.ok = Type::Bool;
        self.methods(ty).push(eq);
        if !traits.hash {
            return;
        }
        let docs = "A hash, the same for any two that are equal, and another in each process.";
        let mut hash = made_up(&path, "hash", docs, Access::Hash);
        hash.ok = Type::Int(Int::U64);
        self.methods(ty).push(hash);
    }

    /// The functions that make an object of its parts, look at them, and take it apart again.
    fn parts(&mut self, i: usize) -> Result<()> {
        let Object {
            path,
            form,
            lifetimes,
            ..
        } = self.api.objects[i].clone();
        let own = Type::Object(i);
        let mut all = Vec::new();
        let numbered = |parts: Vec<Type>| {
            let fields = parts.into_iter().enumerate().map(|(n, ty)| Field {
                name: n.to_string(),
                docs: String::new(),
                ty,
            });
            fields.collect::<Vec<_>>()
        };
        match form {
            Form::Hidden => {}
            Form::Struct(fields) => all = shape(&self.api, &own, None, &fields)?,
            Form::Tuple(parts) => all = shape(&self.api, &own, None, &numbered(parts))?,
            Form::Array(n, item) if n <= 12 => {
                all = shape(&self.api, &own, None, &numbered(vec![item; n]))?;
            }
            Form::Array(..) => return Err(format!("C has no {}, of so many parts", last(&path))),
            Form::Enum(variants) => {
                let kinds = kinds(&path, &variants);
                self.api.enums.push(kinds);
                let mut which = made_up(&path, "which", "Which variant it is.", Access::Which);
                which.ok = Type::Enum(self.api.enums.len() - 1);
                all.push(which);
                for it in &variants {
                    all.extend(shape(&self.api, &own, Some(it), &it.fields)?);
                }
            }
            Form::List(_) if self.api.objects[i].form.block().is_some() => {
                let docs = "One of `len` zeros.";
                let mut zeroed = made_up(&path, "zeroed", docs, Access::Zeroed);
                zeroed.params = vec![number("len")];
                zeroed.ok = own.clone();
                all.push(zeroed);
            }
            Form::List(item) => {
                let docs = "One without items, and with room for `room` of them.";
                let mut new = made_up(&path, "new", docs, Access::New);
                new.params = vec![number("room")];
                new.ok = own.clone();
                let mut push = made_up(&path, "push", "Adds `item` at its end.", Access::Push);
                push.params = vec![Param {
                    name: "item".into(),
                    ty: item.clone(),
                }];
                let docs = "Takes its last item, if it has any.";
                let mut pop = made_up(&path, "pop", docs, Access::Pop);
                pop.ok = Type::Option(Box::new(match &item {
                    it @ Type::Option(_) if !it.is_plain() => Type::Tuple(vec![it.clone()]),
                    it => it.clone(),
                }));
                let docs = "The item at `index`. It aborts if there is none: compare `index` with its length first.";
                let mut get = made_up(&path, "get", docs, Access::Item);
                get.params = vec![number("index")];
                get.ok = self.api.lent(&item);
                get.loans = vec![(!get.ok.is_plain()).then_some(Arg::Receiver)];
                all.extend([new, push, pop, get]);
            }
            Form::String => {}
        }
        if self.traits(&own).clone {
            let mut clone = made_up(&path, "clone", "Another that is equal.", Access::Clone);
            clone.ok = own.clone();
            all.push(clone);
        }
        for it in &all {
            for (slot, _) in it.slots() {
                let about = |error| format!("no C form of {}: {error}", it.path.join("::"));
                self.check_slot(slot).map_err(about)?;
            }
        }
        self.api.objects[i].methods.extend(all);
        if lifetimes == 0 {
            self.compared(&own);
        }
        Ok(())
    }
}

/// A function that the glue writes itself, without the crate's code.
fn made_up(owner: &[String], name: &str, docs: &str, access: Access) -> Function {
    let is_short = !matches!(
        access,
        Access::Clone | Access::Eq | Access::Hash | Access::Debug | Access::Zeroed
    );
    let receiver = match access {
        Access::Make(_) | Access::New | Access::Zeroed => None,
        Access::Push | Access::Pop => Some(Receiver::Mut),
        Access::Take(_) => Some(Receiver::Owned),
        _ => Some(Receiver::Ref),
    };
    Function {
        path: owner.iter().cloned().chain([name.to_string()]).collect(),
        docs: docs.into(),
        receiver,
        params: Vec::new(),
        ok: Type::Unit,
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: is_short,
        loans: vec![None],
        access,
    }
}

/// What makes a struct, a tuple or one variant of an enum, what gives each field, and what takes it apart.
fn shape(api: &Api, ty: &Type, of: Option<&Variant>, fields: &[Field]) -> Result<Vec<Function>> {
    let path = api.path(ty).cloned().unwrap_or_default();
    let is_borrowing = matches!(ty, Type::Object(i) if api.objects[*i].lifetimes > 0);
    let own = last(&path);
    let variant = of.map(|it| it.name.clone());
    let what = match &variant {
        Some(it) => format!("{own}::{it}"),
        None => own.to_string(),
    };
    let part = variant.as_ref().map(|it| snake(it));
    let mut all = Vec::new();

    let (make, docs) = match (&part, of) {
        (Some(part), Some(it)) => (
            join("new", part),
            format!("A new `{what}`.\n\n{}", it.docs)
                .trim_end()
                .to_string(),
        ),
        _ => (
            "from_fields".to_string(),
            format!("A new `{what}` of its fields."),
        ),
    };
    let mut new = made_up(&path, &make, &docs, Access::Make(variant.clone()));
    new.params = (fields.iter())
        .map(|it| Param {
            name: match it.name.parse::<usize>() {
                Ok(_) if fields.len() == 1 => "value".into(),
                Ok(n) => format!("value{n}"),
                Err(_) => it.name.clone(),
            },
            ty: it.ty.clone(),
        })
        .collect();
    new.ok = ty.clone();
    new.holds = is_borrowing;
    if is_borrowing {
        let borrows = |it: &(usize, &Field)| it.1.ty.some().is_ref();
        let lenders: Vec<usize> = (fields.iter().enumerate().filter(borrows))
            .map(|it| it.0)
            .collect();
        if let [one, two, ..] = lenders[..] {
            return Err(format!(
                "`{what}` borrows with both `{}` and `{}`, and a borrow is of one value",
                fields[one].name, fields[two].name
            ));
        }
        new.loans = vec![Some(
            lenders.first().map_or(Arg::Static, |n| Arg::Param(*n)),
        )];
    }
    all.push(new);

    for (n, it) in fields.iter().enumerate() {
        let name = match (&part, it.name.as_str()) {
            (Some(part), "0") if fields.len() == 1 => join("get", part),
            (Some(part), name) => join(&join("get", part), name),
            (None, name) => join("get", name),
        };
        let docs = match &variant {
            Some(it) => format!("Of a `{it}`, or none if it is another variant."),
            None => format!("Its `{}`.", it.name),
        };
        let docs = format!("{docs}\n\n{}", it.docs).trim_end().to_string();
        let mut get = made_up(&path, &name, &docs, Access::Get(variant.clone(), n));
        let lent = api.lent(&it.ty);
        get.ok = match (&variant, lent) {
            (Some(_), lent @ Type::Option(_)) | (None, lent) => lent,
            (Some(_), lent) => Type::Option(Box::new(lent)),
        };
        get.loans = vec![(!get.ok.is_plain()).then_some(Arg::Receiver)];
        all.push(get);
    }
    if is_borrowing || fields.is_empty() {
        return Ok(all);
    }

    let (take, docs) = match &part {
        Some(part) => (
            join("into", part),
            format!(
                "The fields of a `{what}`. If it is another variant, this gives none, and it stays as it is."
            ),
        ),
        None => ("into_fields".to_string(), "Its fields.".to_string()),
    };
    let mut take = made_up(&path, &take, &docs, Access::Take(variant.clone()));
    let types: Vec<Type> = fields.iter().map(|it| it.ty.clone()).collect();
    let whole = match &types[..] {
        [it] if variant.is_none() || it.is_plain() || !matches!(it, Type::Option(_)) => it.clone(),
        _ => Type::Tuple(types),
    };
    take.ok = match variant {
        Some(_) => Type::Option(Box::new(whole)),
        None => whole,
    };
    take.loans = vec![None; take.oks().len()];
    all.push(take);
    Ok(all)
}

/// The same API, with functions that make each plain struct and enum of its parts, and that give those, as an object has them: for a
/// language to which every value of Rust's is one that it can't see inside.
pub fn with_parts(api: &Api) -> Result<Api> {
    let mut made = api.clone();
    let not_taken = |it: &Function| !matches!(it.access, Access::Take(_));
    for (i, it) in api.records.iter().enumerate() {
        if it.opaque.is_none() {
            let all = shape(api, &Type::Record(i), None, &it.fields)?;
            let own = &mut made.records[i].methods;
            own.extend(all.into_iter().filter(not_taken));
        }
    }
    for (i, it) in api.enums.iter().enumerate() {
        if it.is_bare() {
            continue;
        }
        made.enums.push(kinds(&it.path, &it.variants));
        let docs = "Which variant it is.";
        let mut which = made_up(&it.path, "which", docs, Access::Which);
        which.ok = Type::Enum(made.enums.len() - 1);
        let mut all = vec![which];
        for of in &it.variants {
            all.extend(shape(api, &Type::Enum(i), Some(of), &of.fields)?);
        }
        let own = &mut made.enums[i].methods;
        own.extend(all.into_iter().filter(not_taken));
    }
    Ok(made)
}

/// An enumeration of the variants of an enum, which the crate has no type for.
fn kinds(path: &[String], variants: &[Variant]) -> Enum {
    Enum {
        path: path.iter().cloned().chain(["Kind".to_string()]).collect(),
        docs: format!("Which variant a `{}` is.", last(path)),
        variants: (variants.iter().enumerate())
            .map(|(n, it)| Variant {
                discriminant: n as i128,
                fields: Vec::new(),
                tuple: false,
                ..it.clone()
            })
            .collect(),
        methods: Vec::new(),
        is_kind: true,
    }
}

const NO_UNIT: &str = "C has no value for a `()` in it";
const NO_NESTED: &str = "it has a reference inside another type";
const NO_OPTIONAL: &str = "C has no optional borrow of a plain value";

fn number(name: &str) -> Param {
    Param {
        name: name.into(),
        ty: Type::Int(Int::Usize),
    }
}

fn reference(is_mut: bool, ty: Type) -> Type {
    let m = match is_mut {
        true => Mutability::Mut,
        false => Mutability::Not,
    };
    Type::Ref(m, Box::new(ty))
}

/// The name of a type in that of another item.
pub fn key(api: &Api, ty: &Type) -> String {
    let all = |all: &[Type]| {
        let keys: Vec<String> = all.iter().map(|it| key(api, it)).collect();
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
        Type::Array(n, it) => format!("array_{}_{n}", key(api, it)),
        Type::Option(it) => format!("option_{}", key(api, it)),
        Type::Result(ok, err) => format!("result_{}_{}", key(api, ok), key(api, err)),
        Type::Ref(_, it) => key(api, it),
        Type::Tuple(parts) => format!("tuple_{}", all(parts)),
        Type::Closure(_) => "closure".into(),
        ty => {
            let path = api.path(ty).map(|it| it[1..].join("_"));
            single(&path.unwrap_or_default())
        }
    }
}

impl Object {
    fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }
}

/// The name of a type, at the end of its path.
fn last(path: &[String]) -> &str {
    path.last().map_or("", String::as_str)
}

/// Where MIR has this type of the crate, or nothing for any other type.
fn path_of(surface: &Surface) -> &str {
    match surface {
        Surface::Named { path, .. } => path,
        _ => "",
    }
}

/// The types of the arguments that a function's result borrows from, by their paths.
fn lenders(it: &api::Function) -> Vec<&str> {
    let arguments = Lifetimes::new(it.receiver.as_ref(), &it.parameters);
    let lenders = arguments.lenders(&it.result).into_iter();
    let surfaces = lenders.filter_map(|arg| match arg {
        Arg::Receiver => it.receiver.as_ref(),
        Arg::Param(n) => it.parameters.get(n).map(|it| &it.1),
        Arg::Static => None,
    });
    let names = surfaces.filter_map(|it| match it {
        Surface::Reference { target, .. } => Some(path_of(target)),
        _ => None,
    });
    names.collect()
}

/// Whether a type has to stay behind a handle: it owns memory, borrows, or drops, or holds one of `objects`.
fn is_object(it: &Named, objects: &[&str]) -> bool {
    if !it.lifetimes.is_empty() || !it.is_send {
        return true;
    }
    match &*it.kind {
        Kind::Opaque(_) => !it.is_copy,
        Kind::Value(value) => (value.variants.iter())
            .flat_map(|(.., parts)| parts)
            .any(|part| owns(&part.surface, objects)),
    }
}

fn owns(surface: &Surface, objects: &[&str]) -> bool {
    match surface {
        Surface::Vec(_) | Surface::String => true,
        it if objects.contains(&path_of(it)) => true,
        it => it.parts().iter().any(|it| owns(it, objects)),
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
            for it in lifetimes_of(surface) {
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

    /// Each argument that a value of this type in the result may borrow from, if any.
    fn lenders(&self, surface: &Surface) -> Vec<Arg> {
        let mut found: Vec<Arg> = Vec::new();
        let mut add = |all: &[Arg]| {
            for it in all {
                if !found.contains(it) {
                    found.push(*it);
                }
            }
        };
        for it in lifetimes_of(surface) {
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
            // None is `'static`'s, nor of one that the caller chooses.
            let of: Vec<Arg> = (self.named.iter())
                .filter(|it| it.0 == name && name != "'static")
                .map(|it| it.1)
                .collect();
            add(&of);
        }
        found
    }
}

/// The lifetimes in a type, with `None` for each that has no name. A callback's own aren't the call's.
fn lifetimes_of(surface: &Surface) -> Vec<Option<String>> {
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
    own.chain(parts.into_iter().flat_map(lifetimes_of))
        .collect()
}

#[cfg(test)]
mod test;

/// A name without the `r#` that a keyword has in Rattle. Each generator has its own keywords.
fn plain(name: &str) -> String {
    name.strip_prefix("r#").unwrap_or(name).into()
}
