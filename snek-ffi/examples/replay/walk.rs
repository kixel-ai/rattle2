//! Walks the calls that Rattle's interpreter recorded of a crate, and has a [`Language`] make each of them and compare what it gives.
//! It knows the API, and what each function costs a caller: which values it makes, moves, borrows and frees. How a language writes
//! that is all that a [`Language`] knows.
//!
//! It makes some values that no call has too, one of each type that a caller can make by itself, so that each function which the
//! glue adds is called.

use crate::Error;
use serde_json::{Value, json};
use snek_ffi::ir::{
    Access, Api, Arg, Closure, Field, Form, Function, Int, Mutability, Receiver, Type, Variant,
};
use std::collections::{BTreeMap, BTreeSet};

pub type Result<T> = std::result::Result<T, Error>;

/// A plain value, whose parts are expressions of a language. A part that is a `()` is empty.
pub enum Shape {
    Bool(bool),
    /// In decimal digits: of a float, its bits.
    Number(String),
    None,
    Some(String),
    Ok(String),
    Err(String),
    /// Every field of a struct, element of a tuple or item of an array.
    All(Vec<String>),
    /// This variant of an enum, with its fields.
    Variant(usize, Vec<String>),
}

/// Where a part of a plain value is.
#[derive(Clone, Copy)]
pub enum Part {
    Some,
    Ok,
    Err,
    /// A struct's field, a tuple's element or an array's item.
    At(usize),
    /// A field of this variant.
    Of(usize, usize),
}

/// How a call ends: with a value, or with one of the two that an `Option` of a tuple or a `Result` may be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Whole,
    Some,
    None,
    Ok,
    Err,
}

/// What a program has so far.
#[derive(Default)]
pub struct Text {
    /// The statements of the block that is written.
    pub lines: Vec<String>,
    /// What comes before the function that has the block.
    pub globals: String,
    /// So that no two names are the same.
    count: usize,
}

impl Text {
    pub fn line(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    pub fn fresh(&mut self, stem: &str) -> String {
        self.count += 1;
        format!("{stem}{}", self.count)
    }
}

/// One call of a callback: what checks its arguments, and what it returns then.
pub struct Reply {
    pub lines: Vec<String>,
    pub answer: Answer,
    /// The value, or nothing for a `()`.
    pub value: String,
}

/// Why a language has to refuse a call. No interpreter records one, but `snek-ffi-fuzz` puts them between those that it did.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Misuse {
    /// The value moved into the call before.
    Moved,
    /// The program just freed it. A second time does nothing.
    Freed,
    /// Something that lives borrows it, and the call would change or move it.
    Borrowed,
    /// What lent the borrow has changed since.
    Outlived,
    /// It is no handle at all.
    Null,
    /// It is a number that no variant of the enum has.
    Tag,
    /// There is no place for what the call gives.
    Out,
}

impl Misuse {
    fn named(word: &str) -> Result<Self> {
        Ok(match word {
            "moved" => Misuse::Moved,
            "freed" => Misuse::Freed,
            "borrowed" => Misuse::Borrowed,
            "outlived" => Misuse::Outlived,
            "null" => Misuse::Null,
            "tag" => Misuse::Tag,
            "out" => Misuse::Out,
            _ => return Err(format!("no misuse is called {word}").into()),
        })
    }
}

/// A call that has to be refused, and changes nothing then.
pub struct Refused<'a> {
    pub misuse: Misuse,
    pub owner: Option<&'a Type>,
    pub function: &'a Function,
    /// The argument that is wrong, and its type. The others are right.
    pub at: usize,
    pub ty: Type,
    /// Whether what the call would return borrows from it.
    is_kept: bool,
    /// The handle or the borrow, if there is one.
    pub handle: String,
    /// Nothing for the wrong one.
    pub args: Vec<String>,
}

impl Refused<'_> {
    /// All arguments, with this one.
    pub fn with(&self, wrong: &str) -> Vec<String> {
        let mut args = self.args.clone();
        args[self.at] = wrong.into();
        args
    }

    /// Whether it is a handle that the call only borrows to read, for as long as it runs.
    pub fn is_lent(&self) -> bool {
        let is_shared = matches!(&self.ty, Type::Ref(Mutability::Not, it) if it.is_object());
        is_shared && !self.is_kept && self.misuse != Misuse::Outlived
    }
}

/// How a language writes each step. An expression of an object is a variable that has a handle, or a borrow of one.
pub trait Language {
    fn literal(&self, ty: &Type, shape: &Shape) -> Result<String>;
    /// A condition: `got` is this, as far as that isn't up to its parts.
    fn is(&self, ty: &Type, got: &str, shape: &Shape) -> Result<String>;
    fn part(&self, ty: &Type, got: &str, part: Part) -> String;
    fn check(&self, text: &mut Text, condition: &str);
    /// A new variable of this value, for as long as the block or for good.
    fn bind(&self, text: &mut Text, ty: &Type, value: &str, is_global: bool) -> String;

    /// A condition: whether an optional handle or borrow is none.
    fn is_none(&self, ty: &Type, got: &str, is: bool) -> String;
    fn none(&self, ty: &Type) -> String;
    /// An optional handle or borrow that has this one.
    fn wrapped(&self, _ty: &Type, it: String) -> String {
        it
    }
    /// What an optional handle or borrow has.
    fn some(&self, _ty: &Type, got: &str) -> String {
        got.into()
    }

    /// A borrow of a handle's value.
    fn lend(&self, object: usize, handle: &str) -> String;
    /// A `&mut [u8]` of one.
    fn lend_mut(&self, object: usize, handle: &str) -> String;
    /// A handle, for a call to move its value out.
    fn give(&self, handle: &str) -> String {
        handle.into()
    }
    /// A handle, for a call to change.
    fn change(&self, handle: &str) -> String {
        handle.into()
    }
    /// A handle, for what a call returns to borrow.
    fn keep(&self, handle: &str) -> String {
        handle.into()
    }
    /// A plain value in a variable, for a call to change.
    fn change_plain(&self, variable: &str) -> String;
    /// Frees a handle, whose value may have moved out.
    fn free(&self, text: &mut Text, object: usize, handle: &str);

    /// A borrow of the caller's own text or bytes.
    fn view(&self, text: &mut Text, object: usize, bytes: &[u8]) -> String;
    /// One of the caller's own numbers, each an expression.
    fn view_numbers(&self, text: &mut Text, object: usize, items: &[String]) -> String;
    /// The caller's own bytes for a call to change, and an expression that borrows them again to read.
    fn view_mut(&self, text: &mut Text, object: usize, bytes: &[u8]) -> (String, String);
    /// A condition: this borrow leads to these bytes.
    fn is_bytes(&self, object: usize, got: &str, bytes: &[u8]) -> String;
    fn len(&self, got: &str) -> String;
    /// A number of a list, where it lies.
    fn number(&self, object: usize, got: &str, at: usize) -> String;

    /// Makes a call that no check of a handle refuses, and checks how it ends. It gives what the call gave then, but for a `()`.
    fn call(
        &self,
        text: &mut Text,
        owner: Option<&Type>,
        function: &Function,
        args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>>;
    /// Makes a call that has to be refused, and checks that it is, and why. A language that can't even write it says so.
    fn refused(&self, _text: &mut Text, _call: &Refused) -> Result<()> {
        Err("this language has no such mistake".into())
    }
    /// A callback that gives these replies in turn, and a condition that says that each was asked for.
    fn callback(
        &self,
        text: &mut Text,
        closure: &Closure,
        replies: Vec<Reply>,
    ) -> Result<(String, String)>;
}

/// What the interpreter recorded of one crate.
pub struct Recorded {
    /// The crate's module, in a library of several.
    pub module: Option<String>,
    pub of: String,
    /// The lines of its `calls.txt`, each with its number.
    pub calls: Vec<(usize, Value)>,
}

impl Recorded {
    /// Whether this is the function that a call names.
    pub fn is(&self, function: &Function, name: &str) -> bool {
        let is_own = matches!(
            function.access,
            Access::Call | Access::From { .. } | Access::Into
        );
        let path = &function.path[1..];
        let path = match &self.module {
            None => Some(path),
            Some(module) => path.strip_prefix(std::slice::from_ref(module)),
        };
        is_own && path.is_some_and(|it| it.join("::") == name)
    }
}

/// A part of a program: what it tries, for a failure to say, what comes before it, and its statements.
pub struct Block {
    pub at: String,
    pub globals: String,
    pub lines: Vec<String>,
}

/// A value that later calls name.
struct Named {
    variable: String,
    ty: Type,
    /// Whether it is a borrow, which nothing frees.
    is_borrow: bool,
}

pub struct Walk<'a, L> {
    pub api: &'a Api,
    pub language: L,
    pub text: Text,
    named: BTreeMap<String, Named>,
    /// The names of the plain values that the call takes. One that it returns may be the next version of those.
    passed: BTreeSet<String>,
    /// The handles that only the block needs.
    spent: Vec<(usize, String)>,
    /// What had a name until this step.
    gone: BTreeMap<String, Named>,
    /// What a later misuse calls the borrow that the call gives.
    kept: Option<Value>,
    /// Some choices take turns, so that each is made.
    turn: usize,
}

impl<'a, L: Language> Walk<'a, L> {
    pub fn new(api: &'a Api, language: L) -> Self {
        Self {
            api,
            language,
            text: Text::default(),
            named: BTreeMap::new(),
            passed: BTreeSet::new(),
            spent: Vec::new(),
            gone: BTreeMap::new(),
            kept: None,
            turn: 0,
        }
    }

    /// What this writes, freeing what it makes at the end, and what has to come before the function that has it.
    fn block(&mut self, write: impl FnOnce(&mut Self) -> Result<()>) -> Result<Vec<String>> {
        let lines = std::mem::take(&mut self.text.lines);
        let spent = std::mem::take(&mut self.spent);
        let done = write(self);
        for (i, it) in std::mem::replace(&mut self.spent, spent) {
            self.language.free(&mut self.text, i, &it);
        }
        let lines = std::mem::replace(&mut self.text.lines, lines);
        done.map(|()| lines)
    }

    /// Every step of a program: each call, the end of what they left, and the values that no call has.
    pub fn blocks(&mut self, recorded: &[Recorded]) -> Result<Vec<Block>> {
        let mut blocks = Vec::new();
        let mut add = |it: &mut Self, at, lines| {
            let globals = std::mem::take(&mut it.text.globals);
            blocks.push(Block { at, globals, lines });
        };
        for all in recorded {
            for (line, call) in &all.calls {
                let at = format!("line {line} of {}'s calls.txt", all.of);
                let lines = self.step(all, call);
                let lines = lines.map_err(|error| format!("{at}: {error}"))?;
                add(self, at, lines);
            }
            let lines = self.rest()?;
            add(self, format!("what is left of {}", all.of), lines);
        }
        for (name, lines) in self.samples()? {
            add(self, format!("a {name}"), lines);
        }
        Ok(blocks)
    }

    /// A call that the interpreter recorded.
    fn step(&mut self, all: &Recorded, call: &Value) -> Result<Vec<String>> {
        self.block(|it| {
            it.gone.clear();
            if let Some(misuse) = call["misuse"].as_str() {
                return it.misused(all, Misuse::named(misuse)?, call);
            }
            if let Some(name) = call["drop"].as_str() {
                it.end(&json!({ "object": name }).to_string())?;
            } else {
                it.kept = call["keep"].as_str().map(|it| json!({ "object": it }));
                let (owner, function) = it.function(all, call)?;
                it.recorded(owner.as_ref(), function, call)?;
            }
            for wrong in call["then"].as_array().into_iter().flatten() {
                let misuse = wrong["misuse"].as_str().unwrap_or_default();
                it.misused(all, Misuse::named(misuse)?, wrong)?;
            }
            Ok(())
        })
    }

    /// What a line calls.
    fn function(&self, all: &Recorded, call: &Value) -> Result<(Option<Type>, &'a Function)> {
        let name = call["call"].as_str().ok_or("no call")?;
        let found = self.api.all().find(|(_, it)| all.is(it, name));
        Ok(found.ok_or_else(|| format!("there is no {name}"))?)
    }

    /// Each argument that a call takes, with its type.
    fn arguments(&self, owner: Option<&Type>, function: &Function) -> Vec<(Arg, Type)> {
        let own = (function.receiver.zip(owner))
            .map(|(it, owner)| (Arg::Receiver, it.of(self.api, owner)));
        let params = function.params.iter().enumerate();
        let params = params.map(|(n, it)| (Arg::Param(n), it.ty.clone()));
        own.into_iter().chain(params).collect()
    }

    /// A call that has to be refused.
    fn misused(&mut self, all: &Recorded, misuse: Misuse, call: &Value) -> Result<()> {
        let (owner, function) = self.function(all, call)?;
        let at = usize::try_from(call["at"].as_u64().ok_or("no wrong argument")?)?;
        let types = self.arguments(owner.as_ref(), function);
        let (arg, ty) = types.get(at).ok_or("no such argument")?.clone();
        let is_kept = |it: Arg| function.keeps() == Some(it);
        let values = call["args"].as_array().ok_or("no args")?;
        let mut args = Vec::new();
        for (n, ((arg, ty), value)) in types.iter().zip(values).enumerate() {
            args.push(match n == at && misuse != Misuse::Out {
                true => String::new(),
                false => self.argument(ty, value, is_kept(*arg))?.0,
            });
        }
        let key = values[at].to_string();
        let known = self.gone.get(&key).or_else(|| self.named.get(&key));
        let handle = known.map_or(String::new(), |it| it.variable.clone());
        let has_none = matches!(misuse, Misuse::Null | Misuse::Tag | Misuse::Out);
        if handle.is_empty() != has_none {
            return Err(format!("nothing is called {key}").into());
        }
        let refused = Refused {
            misuse,
            owner: owner.as_ref(),
            function,
            at,
            ty,
            is_kept: is_kept(arg),
            handle,
            args,
        };
        self.language.refused(&mut self.text, &refused)
    }

    /// Frees all that still has a name.
    fn rest(&mut self) -> Result<Vec<String>> {
        self.block(|it| {
            while let Some(key) = it.named.keys().next().cloned() {
                it.end(&key)?;
            }
            Ok(())
        })
    }

    /// For each type that a caller can make by itself, the functions that every such type has.
    fn samples(&mut self) -> Result<Vec<(String, Vec<String>)>> {
        let mut all = Vec::new();
        let api = self.api;
        for (i, it) in api.objects.iter().enumerate() {
            let values: Vec<Value> = match &it.form {
                Form::Enum(variants) => (variants.iter())
                    .filter_map(|it| self.sample_variant(it, 8))
                    .collect(),
                _ => self.sample(&Type::Object(i), 8).into_iter().collect(),
            };
            for value in values {
                let block = self.block(|it| it.exercise(i, &value))?;
                all.push((it.path.join("::"), block));
            }
        }
        let records = (0..api.records.len()).map(Type::Record);
        for ty in records.chain((0..api.enums.len()).map(Type::Enum)) {
            let values: Vec<Value> = match &ty {
                Type::Enum(i) if api.enums[*i].is_kind => continue,
                Type::Enum(i) => (api.enums[*i].variants.iter())
                    .filter_map(|it| self.sample_variant(it, 8))
                    .collect(),
                ty => self.sample(ty, 8).into_iter().collect(),
            };
            for value in values {
                let block = self.block(|it| {
                    let got = it.plain(&ty, &value)?;
                    let got = it.language.bind(&mut it.text, &ty, &got, false);
                    it.received(&ty, &got, &value)
                })?;
                all.push((
                    api.path(&ty).map_or(String::new(), |it| it.join("::")),
                    block,
                ));
            }
        }
        Ok(all)
    }

    fn check(&mut self, condition: &str) {
        self.language.check(&mut self.text, condition);
    }

    // ---- Plain values

    /// An expression of a plain value.
    fn plain(&mut self, ty: &Type, value: &Value) -> Result<String> {
        let named = self.named.get(&value.to_string());
        // What has a name is in the option.
        if let Some(it) = named.filter(|_| !matches!(ty, Type::Option(_))) {
            self.passed.insert(value.to_string());
            return Ok(it.variable.clone());
        }
        let api = self.api;
        let shape = match ty {
            Type::Unit => return Ok(String::new()),
            Type::Bool => Shape::Bool(value.as_bool().ok_or("not a bool")?),
            Type::Int(_)
            | Type::U128
            | Type::I128
            | Type::F32
            | Type::F64
            | Type::MaybeNanF32
            | Type::MaybeNanF64 => Shape::Number(number(value)?),
            Type::Ref(_, it) => return self.plain(it, value),
            Type::Option(_) if value.is_null() => Shape::None,
            Type::Option(it) => Shape::Some(self.plain(it, value)?),
            Type::Result(ok, err) => match result(value)? {
                (true, it) => Shape::Ok(self.plain(ok, it)?),
                (false, it) => Shape::Err(self.plain(err, it)?),
            },
            Type::Array(n, it) => {
                let types = vec![(**it).clone(); *n];
                Shape::All(self.plain_all(&types, &items(it, value)?)?)
            }
            Type::Tuple(types) => Shape::All(self.plain_all(types, &items(&Type::Unit, value)?)?),
            Type::Record(i) => {
                let it = &api.records[*i];
                if it.opaque.is_some() {
                    return self.converted(ty, &it.methods, value);
                }
                let (types, values) = parts(&it.fields, it.tuple, value)?;
                Shape::All(self.plain_all(&types, &values)?)
            }
            Type::Enum(i) => {
                let (n, it, held) = variant(&api.enums[*i].variants, value)?;
                let (types, values) = parts(&it.fields, it.tuple, held)?;
                Shape::Variant(n, self.plain_all(&types, &values)?)
            }
            _ => return Err(format!("{ty:?} isn't plain").into()),
        };
        self.language.literal(ty, &shape)
    }

    fn plain_all(&mut self, types: &[Type], values: &[Value]) -> Result<Vec<String>> {
        let all = types.iter().zip(values);
        all.map(|(ty, it)| self.plain(ty, it)).collect()
    }

    /// A value that hides its fields, made of what it converts from.
    fn converted(&mut self, ty: &Type, methods: &[Function], value: &Value) -> Result<String> {
        for it in methods {
            let is_like = matches!(
                (value, it.params.first().map(|it| it.ty.base())),
                (Value::Number(_), Some(Type::Int(_))) | (Value::String(_), Some(Type::Slice(_)))
            );
            if !is_like || !matches!(it.access, Access::From { fallible: true }) {
                continue;
            }
            let (from, _) = self.argument(&it.params[0].ty, value, false)?;
            let got = self.call(Some(ty), it, vec![from], Answer::Ok)?;
            return Ok(got.concat());
        }
        Err(format!("nothing makes {} of {value}", self.name(ty)).into())
    }

    fn name(&self, ty: &Type) -> String {
        self.api.path(ty).map_or(String::new(), |it| it.join("::"))
    }

    /// Compares a plain value, part by part.
    fn same(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        let api = self.api;
        let is = |it: &mut Self, shape: &Shape| {
            let condition = it.language.is(ty, got, shape)?;
            it.check(&condition);
            Ok::<_, Error>(())
        };
        let mut inside: Vec<(Type, Part, Value)> = Vec::new();
        let at = |(n, (ty, value)): (usize, (Type, Value))| (ty, Part::At(n), value);
        match ty {
            Type::Unit => {}
            Type::Bool => is(self, &Shape::Bool(value.as_bool().ok_or("not a bool")?))?,
            Type::Int(_)
            | Type::U128
            | Type::I128
            | Type::F32
            | Type::F64
            | Type::MaybeNanF32
            | Type::MaybeNanF64 => {
                is(self, &Shape::Number(number(value)?))?;
            }
            Type::Option(_) if value.is_null() => is(self, &Shape::None)?,
            Type::Option(it) => {
                is(self, &Shape::Some(String::new()))?;
                inside.push(((**it).clone(), Part::Some, value.clone()));
            }
            Type::Result(ok, err) => match result(value)? {
                (true, it) => {
                    is(self, &Shape::Ok(String::new()))?;
                    inside.push(((**ok).clone(), Part::Ok, it.clone()));
                }
                (false, it) => {
                    is(self, &Shape::Err(String::new()))?;
                    inside.push(((**err).clone(), Part::Err, it.clone()));
                }
            },
            Type::Array(n, it) => {
                let all = vec![(**it).clone(); *n].into_iter().zip(items(it, value)?);
                inside.extend(all.enumerate().map(at));
            }
            Type::Tuple(types) => {
                let all = types.iter().cloned().zip(items(&Type::Unit, value)?);
                inside.extend(all.enumerate().map(at));
            }
            Type::Record(i) if api.records[*i].opaque.is_some() => {
                // Only Rust looks inside.
                let known = self.named.get(&value.to_string());
                return match known.filter(|_| !self.passed.contains(&value.to_string())) {
                    Some(it) => {
                        let known = it.variable.clone();
                        self.probe(ty, got, &known)
                    }
                    None if is_name(value) => {
                        // Compare the saved copy even when no later call uses this name.
                        let kept = self.remember(value, ty, got, false);
                        self.probe(ty, got, &kept)
                    }
                    // The interpreter shows nothing of it.
                    None if *value == json!({}) => self.probe(ty, got, got),
                    None => {
                        let wanted = self.plain(ty, value)?;
                        self.probe(ty, got, &wanted)
                    }
                };
            }
            Type::Record(i) => {
                let it = &api.records[*i];
                let (types, values) = parts(&it.fields, it.tuple, value)?;
                inside.extend(types.into_iter().zip(values).enumerate().map(at));
            }
            Type::Enum(i) => {
                let (n, it, held) = variant(&api.enums[*i].variants, value)?;
                is(self, &Shape::Variant(n, Vec::new()))?;
                let (types, values) = parts(&it.fields, it.tuple, held)?;
                let all = types.into_iter().zip(values).enumerate();
                inside.extend(all.map(|(at, (ty, value))| (ty, Part::Of(n, at), value)));
            }
            _ => return Err(format!("{ty:?} isn't plain").into()),
        }
        for (part, at, value) in inside.iter().filter(|it| it.0 != Type::Unit) {
            let got = self.language.part(ty, got, *at);
            self.same(part, &got, value)?;
        }
        Ok(())
    }

    // ---- Objects

    fn method(&self, i: usize, access: &Access) -> Result<&'a Function> {
        let object = &self.api.objects[i];
        let found = object.methods.iter().find(|it| it.access == *access);
        found.ok_or_else(|| format!("{} has no {access:?}", object.path.join("::")).into())
    }

    fn call(
        &mut self,
        owner: Option<&Type>,
        function: &Function,
        args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>> {
        (self.language).call(&mut self.text, owner, function, args, answer)
    }

    /// A method of an object that the glue adds.
    fn own_call(&mut self, i: usize, access: &Access, args: Vec<String>) -> Result<String> {
        let function = self.method(i, access)?;
        let got = self.call(Some(&Type::Object(i)), function, args, Answer::Whole)?;
        Ok(got.concat())
    }

    /// As [`Self::own_call`], but it compares what that gives.
    fn asked(&mut self, i: usize, access: &Access, args: Vec<String>, value: &Value) -> Result<()> {
        let function = self.method(i, access)?;
        self.answered(Some(&Type::Object(i)), function, args, value)
    }

    /// A handle of a value: one that has a name, which it loses, or a new one.
    fn own(&mut self, i: usize, value: &Value) -> Result<String> {
        if is_name(value) {
            let named = self.named.remove(&value.to_string());
            let named = named.filter(|it| !it.is_borrow);
            let named = named.ok_or_else(|| format!("nothing is called {value} yet"))?;
            let variable = named.variable.clone();
            self.gone.insert(value.to_string(), named);
            return Ok(variable);
        }
        match &self.api.objects[i].form {
            Form::Hidden => Err(format!("nothing makes {value}").into()),
            Form::List(item) if self.api.objects[i].form.block().is_none() => {
                let all = value.as_array().ok_or("not a list")?;
                let room = self.plain(&Type::Int(Int::Usize), &json!(all.len()))?;
                let list = self.own_call(i, &Access::New, vec![room])?;
                for it in all {
                    let (it, _) = self.argument(item, it, false)?;
                    let to = self.language.change(&list);
                    self.own_call(i, &Access::Push, vec![to, it])?;
                }
                Ok(list)
            }
            Form::String | Form::List(_) => {
                let view = self.view(i, value)?;
                self.own_call(i, &Access::Clone, vec![view])
            }
            form => {
                let (made, fields, values) = fields_of(form, value)?;
                let function = self.method(i, &Access::Make(made.clone()))?;
                let mut args = Vec::new();
                for (n, (ty, it)) in fields.iter().zip(&values).enumerate() {
                    let is_kept = function.keeps() == Some(Arg::Param(n));
                    args.push(self.argument(ty, it, is_kept)?.0);
                }
                self.own_call(i, &Access::Make(made), args)
            }
        }
    }

    /// A borrow of memory that the caller has.
    fn view(&mut self, i: usize, value: &Value) -> Result<String> {
        match self.api.objects[i].form.block() {
            Some(it) if *it != Type::Int(Int::U8) => {
                let all = value.as_array().ok_or("not a list")?;
                let all = all.iter().map(|value| self.plain(it, value));
                let all: Vec<String> = all.collect::<Result<_>>()?;
                Ok(self.language.view_numbers(&mut self.text, i, &all))
            }
            _ => {
                let bytes = self.bytes(i, value)?;
                Ok(self.language.view(&mut self.text, i, &bytes))
            }
        }
    }

    fn bytes(&self, i: usize, value: &Value) -> Result<Vec<u8>> {
        match self.api.objects[i].form {
            Form::String => {
                let text = value
                    .as_str()
                    .ok_or_else(|| format!("{value} isn't text"))?;
                Ok(text.as_bytes().to_vec())
            }
            _ => hex(value),
        }
    }

    /// An expression that passes `value`, and one that reads it again after the call if that may change it.
    fn argument(&mut self, ty: &Type, value: &Value, is_kept: bool) -> Result<(String, String)> {
        let none = String::new;
        if ty.some() != ty && value.is_null() {
            return Ok((self.language.none(ty), none()));
        }
        match ty.some() {
            it if it.is_plain() => Ok((self.plain(it, value)?, none())),
            it if ty != it => {
                let (it, left) = self.argument(it, value, is_kept)?;
                Ok((self.language.wrapped(ty, it), left))
            }
            Type::Object(i) => {
                let it = self.own(*i, value)?;
                self.spent.push((*i, it.clone()));
                Ok((self.language.give(&it), none()))
            }
            Type::Ref(m, it) => match (&**it, m) {
                (it, Mutability::Not) if it.is_plain() => Ok((self.plain(it, value)?, none())),
                (it, Mutability::Mut) if it.is_plain() => {
                    let own = self.plain(it, value)?;
                    let own = self.language.bind(&mut self.text, it, &own, false);
                    Ok((self.language.change_plain(&own), own))
                }
                (Type::Object(i) | Type::Slice(i), m) => {
                    self.borrowed(*i, **it != Type::Object(*i), *m, value, is_kept)
                }
                _ => Err("a borrow of nothing".into()),
            },
            _ => Err("a callback is no value".into()),
        }
    }

    fn borrowed(
        &mut self,
        i: usize,
        is_slice: bool,
        m: Mutability,
        value: &Value,
        is_kept: bool,
    ) -> Result<(String, String)> {
        self.turn += 1;
        let form = &self.api.objects[i].form;
        let is_mut = m == Mutability::Mut;
        let has_view = matches!(form, Form::String) || form.block().is_some();
        if has_view && !is_kept && self.turn.is_multiple_of(2) {
            if !is_mut {
                return Ok((self.view(i, value)?, String::new()));
            }
            if form.is_bytes() && is_slice {
                let bytes = self.bytes(i, value)?;
                return Ok(self.language.view_mut(&mut self.text, i, &bytes));
            }
        }
        let known = self.named.get(&value.to_string());
        if let Some(it) = known.filter(|it| it.is_borrow) {
            return Ok((it.variable.clone(), String::new()));
        }
        let handle = match known {
            Some(it) => it.variable.clone(),
            None => {
                let it = self.own(i, value)?;
                self.spent.push((i, it.clone()));
                it
            }
        };
        let lent = self.language.lend(i, &handle);
        Ok(match (is_mut, is_kept) {
            (true, _) if is_slice && form.is_bytes() => (self.language.lend_mut(i, &handle), lent),
            (true, _) => (self.language.change(&handle), lent),
            (_, true) => (self.language.keep(&handle), String::new()),
            _ => (lent, String::new()),
        })
    }

    /// Compares what a borrow leads to.
    fn look(&mut self, i: usize, got: &str, value: &Value) -> Result<()> {
        let ty = Type::Object(i);
        if is_name(value) {
            let known = self.named.get(&value.to_string());
            let Some(it) = known else {
                self.remember(value, &ty, got, true);
                return Ok(());
            };
            let known = match it.is_borrow {
                true => it.variable.clone(),
                false => self.language.lend(i, &it.variable),
            };
            return self.probe(&ty, got, &known);
        }
        let form = &self.api.objects[i].form;
        match form {
            Form::Hidden => return Err(format!("{} shows {value}", self.name(&ty)).into()),
            Form::List(item) if !form.is_bytes() => {
                let all = value.as_array().ok_or("not a list")?;
                let len = self.language.len(got);
                self.check(&format!("{len} == {}", all.len()));
                for (n, it) in all.iter().enumerate() {
                    if form.block().is_some() {
                        let got = self.language.number(i, got, n);
                        self.same(item, &got, it)?;
                    } else {
                        let at = self.plain(&Type::Int(Int::Usize), &json!(n))?;
                        self.asked(i, &Access::Item, vec![got.into(), at], it)?;
                    }
                }
            }
            Form::String | Form::List(_) => {
                let bytes = self.bytes(i, value)?;
                let is = self.language.is_bytes(i, got, &bytes);
                self.check(&is);
            }
            form => {
                let (made, _, values) = fields_of(form, value)?;
                // One that has no name yet gets it once the whole is taken apart.
                let values = values.iter().enumerate().filter(|it| !has_names(it.1));
                for (n, it) in values {
                    self.asked(i, &Access::Get(made.clone(), n), vec![got.into()], it)?;
                }
                if let Form::Enum(all) = form {
                    self.asked(i, &Access::Which, vec![got.into()], &json!(made))?;
                    let other =
                        |it: &&Variant| Some(&it.name) != made.as_ref() && !it.fields.is_empty();
                    if let Some(other) = all.iter().find(other) {
                        let get = Access::Get(Some(other.name.clone()), 0);
                        self.asked(i, &get, vec![got.into()], &Value::Null)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Compares a handle that a call gave, and frees it or gives it a name.
    fn consume(&mut self, i: usize, got: &str, value: &Value) -> Result<()> {
        let ty = Type::Object(i);
        self.turn += 1;
        if !is_name(value) {
            let lent = self.language.lend(i, got);
            let is_opened = has_names(value);
            if is_opened && !matches!(self.api.objects[i].form, Form::List(_)) {
                self.look(i, &lent, value)?;
            }
            if is_opened || self.turn.is_multiple_of(2) {
                return self.open(i, got, value);
            }
            self.look(i, &lent, value)?;
            self.language.free(&mut self.text, i, got);
            return Ok(());
        }
        let known = self.named.get(&value.to_string());
        // A borrow of what had this name gives way.
        let Some(known) = known
            .filter(|it| !it.is_borrow)
            .map(|it| it.variable.clone())
        else {
            self.remember(value, &ty, got, false);
            return Ok(());
        };
        let (one, other) = (self.language.lend(i, got), self.language.lend(i, &known));
        self.probe(&ty, &one, &other)?;
        self.language.free(&mut self.text, i, got);
        Ok(())
    }

    /// Takes a value apart, and compares each part.
    fn open(&mut self, i: usize, handle: &str, value: &Value) -> Result<()> {
        let object = &self.api.objects[i];
        match &object.form {
            Form::List(_) if object.form.block().is_none() => {
                let all = value.as_array().ok_or("not a list")?;
                let pop = self.method(i, &Access::Pop)?;
                for it in all.iter().rev() {
                    let it = match pop.is_group() {
                        true => json!([it]),
                        false => it.clone(),
                    };
                    self.asked(i, &Access::Pop, vec![self.language.change(handle)], &it)?;
                }
                self.asked(
                    i,
                    &Access::Pop,
                    vec![self.language.change(handle)],
                    &Value::Null,
                )?;
            }
            form @ (Form::Struct(_) | Form::Tuple(_) | Form::Array(..) | Form::Enum(_))
                if object.lifetimes == 0 =>
            {
                let (made, _, values) = fields_of(form, value)?;
                if let Form::Enum(all) = form {
                    let other =
                        |it: &&Variant| Some(&it.name) != made.as_ref() && !it.fields.is_empty();
                    // Another variant leaves it as it is.
                    if let Some(other) = all.iter().find(other) {
                        let take = Access::Take(Some(other.name.clone()));
                        self.asked(i, &take, vec![self.language.give(handle)], &Value::Null)?;
                    }
                }
                if !values.is_empty() {
                    let take = self.method(i, &Access::Take(made.clone()))?;
                    let whole = match &take.ok {
                        Type::Option(it) => &**it,
                        it => it,
                    };
                    let whole = match whole {
                        Type::Tuple(_) => Value::Array(values),
                        _ => values[0].clone(),
                    };
                    self.asked(
                        i,
                        &Access::Take(made),
                        vec![self.language.give(handle)],
                        &whole,
                    )?;
                }
            }
            _ => {
                let lent = self.language.lend(i, handle);
                self.look(i, &lent, value)?;
            }
        }
        self.language.free(&mut self.text, i, handle);
        Ok(())
    }

    /// Calls each function that the glue adds to a type, on one value of it.
    fn exercise(&mut self, i: usize, value: &Value) -> Result<()> {
        let own = self.own(i, value)?;
        let own = self
            .language
            .bind(&mut self.text, &Type::Object(i), &own, false);
        let lent = self.language.lend(i, &own);
        self.look(i, &lent, value)?;
        let object = &self.api.objects[i];
        let has = |access: &Access| object.methods.iter().any(|it| it.access == *access);
        if has(&Access::Zeroed) {
            let len = self.plain(&Type::Int(Int::Usize), &json!(2))?;
            let zeros = self.own_call(i, &Access::Zeroed, vec![len])?;
            let value = match object.form.is_bytes() {
                true => json!("0000"),
                false => json!([0, 0]),
            };
            self.open(i, &zeros, &value)?;
        }
        if object.form.is_bytes() {
            let bytes = self.bytes(i, value)?;
            let (view, _) = self.language.view_mut(&mut self.text, i, &bytes);
            for it in [view, self.language.lend_mut(i, &own)] {
                let len = self.language.len(&it);
                self.check(&format!("{len} == {}", bytes.len()));
            }
        }
        self.glued(&Type::Object(i), &lent)?;
        self.open(i, &own, value)
    }

    /// The functions that Rattle derives for a type.
    fn glued(&mut self, ty: &Type, got: &str) -> Result<()> {
        let methods = self.methods(ty);
        let has = |access: &Access| methods.iter().find(|it| it.access == *access);
        if let Some(debug) = has(&Access::Debug) {
            let shown = self
                .call(Some(ty), debug, vec![got.into()], Answer::Whole)?
                .concat();
            if let Type::Object(i) = debug.ok {
                let lent = self.language.lend(i, &shown);
                let lent = self
                    .language
                    .bind(&mut self.text, &reference(i), &lent, false);
                let len = self.language.len(&lent);
                self.check(&format!("{len} > 0"));
                self.language.free(&mut self.text, i, &shown);
            }
        }
        let Type::Object(i) = ty else {
            return self.probe(ty, got, got);
        };
        if let Some(clone) = has(&Access::Clone) {
            let other = self
                .call(Some(ty), clone, vec![got.into()], Answer::Whole)?
                .concat();
            let lent = self.language.lend(*i, &other);
            self.probe(ty, got, &lent)?;
            self.language.free(&mut self.text, *i, &other);
        }
        Ok(())
    }

    fn methods(&self, ty: &Type) -> &'a [Function] {
        match ty {
            Type::Record(i) => &self.api.records[*i].methods,
            Type::Enum(i) => &self.api.enums[*i].methods,
            Type::Object(i) => &self.api.objects[*i].methods,
            _ => &[],
        }
    }

    /// Checks that all that two borrows, or two plain values, tell of themselves is the same.
    fn probe(&mut self, ty: &Type, one: &str, other: &str) -> Result<()> {
        for it in self.methods(ty) {
            if it.access == Access::Eq {
                let args = vec![one.to_string(), other.to_string()];
                self.answered(Some(ty), it, args, &json!(true))?;
                continue;
            }
            let is_number = matches!(it.ok, Type::Int(_) | Type::Bool);
            let is_reading = it.receiver == Some(Receiver::Ref)
                || ty.is_plain() && it.receiver == Some(Receiver::Owned);
            if !is_number || !is_reading || !it.params.is_empty() || it.err.is_some() {
                continue;
            }
            let one = self
                .call(Some(ty), it, vec![one.into()], Answer::Whole)?
                .concat();
            let other = self
                .call(Some(ty), it, vec![other.into()], Answer::Whole)?
                .concat();
            self.check(&format!("{one} == {other}"));
        }
        Ok(())
    }

    /// Keeps a value for later calls, by what they call it.
    fn remember(&mut self, value: &Value, ty: &Type, got: &str, is_borrow: bool) -> String {
        let c = match (ty, is_borrow) {
            (Type::Object(i), true) => reference(*i),
            (ty, _) => ty.clone(),
        };
        let variable = self.language.bind(&mut self.text, &c, got, true);
        let named = Named {
            variable: variable.clone(),
            ty: ty.clone(),
            is_borrow,
        };
        self.named.insert(value.to_string(), named);
        variable
    }

    /// Frees what has a name.
    fn end(&mut self, key: &str) -> Result<()> {
        let it = self.named.remove(key);
        let it = it.ok_or_else(|| format!("nothing is called {key}"))?;
        if let (Type::Object(i), false) = (&it.ty, it.is_borrow) {
            let lent = self.language.lend(*i, &it.variable);
            self.glued(&it.ty, &lent)?;
            self.language.free(&mut self.text, *i, &it.variable);
        }
        self.gone.insert(key.into(), it);
        Ok(())
    }

    // ---- Calls

    fn recorded(&mut self, owner: Option<&Type>, function: &Function, call: &Value) -> Result<()> {
        self.passed.clear();
        let mut given = call["args"].as_array().ok_or("no args")?.iter();
        let mut after = call["after"].as_array().into_iter().flatten();
        let types = self.arguments(owner, function);
        let (mut args, mut written, mut counts) = (Vec::new(), Vec::new(), Vec::new());
        for (arg, ty) in types {
            let value = given.next().ok_or("too few arguments")?;
            if let Type::Closure(closure) = ty.base() {
                let (it, count) = self.callback(closure, value)?;
                args.push(it);
                counts.push(count);
                continue;
            }
            let is_kept = function.keeps() == Some(arg);
            let (it, left) = self.argument(&ty, value, is_kept)?;
            args.push(it);
            if matches!(ty, Type::Ref(Mutability::Mut, _)) && !is_name(value) {
                let value = after
                    .next()
                    .ok_or("it doesn't show what a `&mut` has after")?;
                written.push((ty.base().clone(), left, value));
            }
        }
        self.answered(owner, function, args, &call["result"])?;
        for it in counts {
            self.check(&it);
        }
        for (ty, left, value) in written {
            match ty {
                Type::Object(i) | Type::Slice(i) => self.look(i, &left, value)?,
                ty => self.same(&ty, &left, value)?,
            }
        }
        Ok(())
    }

    /// Makes a call, and compares what it gives.
    fn answered(
        &mut self,
        owner: Option<&Type>,
        function: &Function,
        args: Vec<String>,
        value: &Value,
    ) -> Result<()> {
        let oks = function.oks();
        let all = |value: &Value| match oks.len() == 1 && !function.is_group() {
            true => Ok(vec![value.clone()]),
            false => items(&Type::Unit, value),
        };
        let (answer, types, values) = match (&function.err, function.is_group()) {
            (Some(err), _) => match result(value)? {
                (true, it) => (Answer::Ok, oks, all(it)?),
                (false, it) => (Answer::Err, std::slice::from_ref(err), vec![it.clone()]),
            },
            (None, true) if value.is_null() => (Answer::None, &[][..], Vec::new()),
            (None, true) => (Answer::Some, oks, all(value)?),
            (None, false) => (Answer::Whole, oks, all(value)?),
        };
        let got = self.call(owner, function, args, answer)?;
        let slots = types.iter().zip(&values).filter(|it| *it.0 != Type::Unit);
        for ((ty, value), got) in slots.zip(&got) {
            self.received(ty, got, value)?;
        }
        Ok(())
    }

    /// Compares one part of what a call gave, and frees it.
    fn received(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        if ty.is_plain() {
            self.same(ty, got, value)?;
            if matches!(ty, Type::Record(_) | Type::Enum(_)) {
                self.glued(ty, got)?;
            }
            return Ok(());
        }
        let mut got = got.to_string();
        if ty.some() != ty {
            let is_none = self.language.is_none(ty, &got, value.is_null());
            self.check(&is_none);
            if value.is_null() {
                return Ok(());
            }
            got = self.language.some(ty, &got);
        }
        match (ty.some(), ty.some().base()) {
            (Type::Object(i), _) => self.consume(*i, &got, value),
            (_, Type::Object(i) | Type::Slice(i)) => {
                if let Some(name) = self.kept.take() {
                    got = self.remember(&name, &Type::Object(*i), &got, true);
                }
                self.look(*i, &got, value)
            }
            (_, it) => self.same(it, &got, value),
        }
    }

    /// A callback that answers each call as the recorded one did.
    fn callback(&mut self, closure: &Closure, value: &Value) -> Result<(String, String)> {
        let mut replies = Vec::new();
        for call in value["callback"].as_array().ok_or("not a callback")? {
            let all = call.as_array().ok_or("not a call of the callback")?;
            let (given, params) = all.split_last().ok_or("no result")?;
            let (mut answer, mut reply) = (Answer::Whole, String::new());
            let lines = self.block(|it| {
                for (n, (ty, value)) in closure.params.iter().zip(params).enumerate() {
                    it.received(ty, &format!("a{n}"), value)?;
                }
                let (ty, value) = match &closure.err {
                    None => (&closure.ok, given),
                    Some(err) => match result(given)? {
                        (true, value) => {
                            answer = Answer::Ok;
                            (&closure.ok, value)
                        }
                        (false, value) => {
                            answer = Answer::Err;
                            (err, value)
                        }
                    },
                };
                // Rust gets a handle that it frees itself.
                reply = match ty.some() {
                    Type::Object(_) if value.is_null() => it.language.none(ty),
                    Type::Object(i) => {
                        let own = it.own(*i, value)?;
                        it.language.give(&own)
                    }
                    ty => it.plain(ty, value)?,
                };
                Ok(())
            })?;
            replies.push(Reply {
                lines,
                answer,
                value: reply,
            });
        }
        self.language.callback(&mut self.text, closure, replies)
    }

    // ---- Values that no call has

    /// A value of a type that a caller can make by itself, as the interpreter would show it.
    fn sample(&self, ty: &Type, depth: usize) -> Option<Value> {
        let depth = depth.checked_sub(1)?;
        let all = |types: &[Type]| {
            let all = types.iter().map(|it| self.sample(it, depth));
            all.collect::<Option<Vec<Value>>>().map(Value::Array)
        };
        let is_byte = |it: &Type| *it == Type::Int(Int::U8);
        match ty {
            Type::Unit | Type::Closure(_) => None,
            Type::Bool => Some(json!(true)),
            Type::Int(_) => Some(json!(3)),
            Type::U128 | Type::I128 => Some(json!("3")),
            Type::F32 | Type::MaybeNanF32 => Some(json!(1.5f32.to_bits())),
            Type::F64 | Type::MaybeNanF64 => Some(json!(1.5f64.to_bits().to_string())),
            Type::Array(n, it) if is_byte(it) => Some(json!("07".repeat(*n))),
            Type::Array(n, it) => all(&vec![(**it).clone(); *n]),
            Type::Option(it) | Type::Ref(_, it) => self.sample(it, depth),
            Type::Result(ok, _) if **ok == Type::Unit => Some(json!({ "Ok": null })),
            Type::Result(ok, _) => Some(json!({ "Ok": self.sample(ok, depth)? })),
            Type::Tuple(types) => all(types),
            Type::Record(i) => {
                let it = &self.api.records[*i];
                match it.opaque {
                    // As far as one of a small number can be made.
                    Some(_) => (it.methods.iter())
                        .any(|it| {
                            it.access == Access::From { fallible: true }
                                && matches!(it.params[0].ty, Type::Int(_))
                        })
                        .then(|| json!(3)),
                    None => self.sample_fields(&it.fields, it.tuple, depth),
                }
            }
            Type::Enum(i) => {
                (self.api.enums[*i].variants.iter()).find_map(|it| self.sample_variant(it, depth))
            }
            Type::Object(i) | Type::Slice(i) => match &self.api.objects[*i].form {
                Form::Hidden => None,
                Form::String => Some(json!("né")),
                Form::List(it) if is_byte(it) => Some(json!("0102")),
                // One without items, if a caller can't make any.
                Form::List(it) => all(std::slice::from_ref(it)).or(Some(json!([]))),
                Form::Array(n, it) => all(&vec![it.clone(); *n]),
                Form::Tuple(types) => all(types),
                Form::Struct(it) => {
                    let is_tuple = it.iter().all(|it| it.name.parse::<usize>().is_ok());
                    self.sample_fields(it, is_tuple, depth)
                }
                Form::Enum(all) => all.iter().find_map(|it| self.sample_variant(it, depth)),
            },
        }
    }

    fn sample_fields(&self, fields: &[Field], is_tuple: bool, depth: usize) -> Option<Value> {
        let all = fields.iter().map(|it| self.sample(&it.ty, depth));
        let all: Vec<Value> = all.collect::<Option<_>>()?;
        Some(match (is_tuple, &all[..]) {
            (true, [one]) => one.clone(),
            (true, _) => Value::Array(all),
            _ => Value::Object(fields.iter().map(|it| it.name.clone()).zip(all).collect()),
        })
    }

    fn sample_variant(&self, it: &Variant, depth: usize) -> Option<Value> {
        if it.fields.is_empty() {
            return Some(json!(it.name));
        }
        let held = self.sample_fields(&it.fields, it.tuple, depth)?;
        Some(json!({ &*it.name: held }))
    }
}

fn reference(i: usize) -> Type {
    Type::Ref(Mutability::Not, Box::new(Type::Object(i)))
}

// ---- What the interpreter shows

fn is_name(value: &Value) -> bool {
    let fields = value.as_object().filter(|it| it.len() == 1);
    fields.is_some_and(|it| it.contains_key("object"))
}

/// Whether a value has a part that only has a name.
fn has_names(value: &Value) -> bool {
    value.to_string().contains("{\"object\":")
}

/// The number in a value, which is a string if a float couldn't hold it.
fn number(value: &Value) -> Result<String> {
    let is_number = |it: &str| {
        let digits = it.trim_start_matches('-');
        !digits.is_empty() && digits.chars().all(|it| it.is_ascii_digit())
    };
    match value {
        Value::Number(it) => Ok(it.to_string()),
        Value::String(it) if is_number(it) => Ok(it.clone()),
        _ => Err(format!("{value} isn't a number").into()),
    }
}

fn hex(value: &Value) -> Result<Vec<u8>> {
    let text = value.as_str();
    let text = text.ok_or_else(|| format!("{value} isn't bytes"))?;
    let digit = |it: &u8| char::from(*it).to_digit(16).ok_or("not hexadecimal");
    let mut bytes = Vec::new();
    for pair in text.as_bytes().chunks(2) {
        let [high, low] = pair else {
            return Err("half a byte".into());
        };
        bytes.push(u8::try_from(digit(high)? * 16 + digit(low)?)?);
    }
    Ok(bytes)
}

/// The items of a list, each of type `item`: of bytes, the interpreter shows all as one text.
fn items(item: &Type, value: &Value) -> Result<Vec<Value>> {
    if *item == Type::Int(Int::U8) && value.is_string() {
        return Ok(hex(value)?.into_iter().map(Value::from).collect());
    }
    let all = value.as_array();
    Ok(all.ok_or_else(|| format!("{value} isn't a list"))?.clone())
}

/// The type and the value of each field of a struct or a variant.
fn parts(fields: &[Field], is_tuple: bool, value: &Value) -> Result<(Vec<Type>, Vec<Value>)> {
    let wrong = || Error::from(format!("{value} doesn't have the fields"));
    let types = fields.iter().map(|it| it.ty.clone()).collect();
    let values = match (fields, is_tuple) {
        ([], _) => Vec::new(),
        (_, false) => (fields.iter())
            .map(|it| value.get(&it.name).cloned().ok_or_else(wrong))
            .collect::<Result<_>>()?,
        ([_], true) => vec![value.clone()],
        (_, true) => {
            let all = value.as_array().filter(|it| it.len() == fields.len());
            all.ok_or_else(wrong)?.clone()
        }
    };
    Ok((types, values))
}

/// The variant that a value is, and what that has.
fn variant<'t, 'v>(
    variants: &'t [Variant],
    value: &'v Value,
) -> Result<(usize, &'t Variant, &'v Value)> {
    let (name, held) = match value {
        Value::String(name) => (name, &Value::Null),
        Value::Object(it) if it.len() == 1 => it.iter().next().ok_or("empty")?,
        _ => return Err(format!("{value} isn't a variant").into()),
    };
    let found = variants.iter().enumerate().find(|it| it.1.name == *name);
    let (n, found) = found.ok_or_else(|| format!("no variant {name}"))?;
    Ok((n, found, held))
}

/// The variant of an enum's value, and the type and the value of each part of any object that has parts.
type Parts = (Option<String>, Vec<Type>, Vec<Value>);

fn fields_of(form: &Form, value: &Value) -> Result<Parts> {
    Ok(match form {
        Form::Struct(fields) => {
            let is_tuple = fields.iter().all(|it| it.name.parse::<usize>().is_ok());
            let (types, values) = parts(fields, is_tuple, value)?;
            (None, types, values)
        }
        Form::Tuple(types) => (None, types.clone(), items(&Type::Unit, value)?),
        Form::Array(n, it) => (None, vec![it.clone(); *n], items(it, value)?),
        Form::Enum(all) => {
            let (_, it, held) = variant(all, value)?;
            let (types, values) = parts(&it.fields, it.tuple, held)?;
            (Some(it.name.clone()), types, values)
        }
        _ => return Err(format!("{value} has no parts").into()),
    })
}

/// Whether a `Result` is `Ok`, and what is in it.
fn result(value: &Value) -> Result<(bool, &Value)> {
    match (value.get("Ok"), value.get("Err")) {
        (Some(ok), None) => Ok((true, ok)),
        (None, Some(err)) => Ok((false, err)),
        _ => Err(format!("{value} isn't a Result").into()),
    }
}
