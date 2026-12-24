//! The Python that replays the calls of one crate. It says what each call takes and returns as Python's values, by the types of
//! the API, and `../../python/replay.py` makes the calls and compares. It never reads what `snek ffi` wrote.
//!
//! It also has each call as a plain one in a function that never runs, for mypy to check the types that the stub says.

use crate::Error;
use crate::c::{is_name, number, parts, result, shown, variant};
use serde_json::Value;
use snek_ffi::Library;
use snek_ffi::ir::{Access, Api, Field, Function, Receiver, Type};
use snek_ffi::name::snake;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write;

type Result<T> = std::result::Result<T, Error>;

/// `answered` has the names of the files in `mir/` with an answer for each line of `cases.txt`.
pub fn program(library: &Library, calls: &[Value], answered: &[String]) -> Result<String> {
    let (api, name) = (&library.api, &library.name);
    let writer = Writer { api, typed: None };
    let mut out = format!(
        "# Written by snek-ffi/examples/replay.\nimport {name} as m\nfrom replay import Err, Name, Ok, Shown, replay\n\nCALLS = [\n"
    );
    for (n, call) in calls.iter().enumerate() {
        let line = n + 1;
        let step = writer.step(call);
        let step = step.map_err(|error| format!("line {line} of {name}'s calls.txt: {error}"))?;
        writeln!(out, "    ({line}, {step}),")?;
    }
    out.push_str("]\n\n# Each has a file of answers, one for each line of cases.txt.\nCASES = [\n");
    for it in &api.functions {
        let takes_bytes = matches!(&it.params[..], [it] if matches!(&it.ty, Type::Ref(_, it) if **it == Type::Slice));
        if takes_bytes && answered.iter().any(|name| name == it.name()) {
            writeln!(out, "    {:?},", it.name())?;
        }
    }
    out.push_str("]\n\n# Every function that Python can call.\nALL = [\n");
    for (owner, it) in api.all() {
        writeln!(out, "    {:?},", writer.path(owner.as_ref(), it))?;
    }
    out.push_str("]\n\n");
    let typed = Writer {
        api,
        typed: Some(RefCell::default()),
    };
    let lines: Result<String> = (calls.iter().enumerate())
        .filter(|(_, call)| call["drop"].is_null())
        .map(|(n, call)| typed.typed(n + 1, call))
        .collect();
    let lines = lines?;
    out.push_str("\ndef typed(\n");
    for class in typed.typed.iter().flat_map(|it| it.take()) {
        writeln!(out, "    a_{class}: m.{class},")?;
    }
    write!(out, ") -> None:\n    pass\n{lines}")?;
    out.push_str("\n\nreplay(m, CALLS, CASES, ALL)\n");
    Ok(out)
}

struct Writer<'a> {
    api: &'a Api,
    /// The classes of the objects that `typed` has a variable for, where the values are for it.
    typed: Option<RefCell<BTreeSet<String>>>,
}

/// A call, by the function's path.
struct Step<'a> {
    path: String,
    function: &'a Function,
    args: Vec<String>,
    /// Without an exception's class, it returns.
    raises: Option<String>,
    answer: String,
}

/// A text as Python writes it, which `{:?}` does for all but what isn't ASCII.
fn text(value: &str) -> String {
    let inside: String = value
        .chars()
        .map(|it| match it {
            '"' | '\\' => format!("\\{it}"),
            ' '..='~' => it.to_string(),
            it => format!("\\U{:08x}", u32::from(it)),
        })
        .collect();
    format!("\"{inside}\"")
}

fn field(name: &str) -> String {
    match name.parse::<usize>() {
        Ok(_) => format!("_{name}"),
        Err(_) => name.into(),
    }
}

impl Writer<'_> {
    fn name(&self, ty: &Type) -> &str {
        let path = self.api.path(ty).and_then(|it| it.last());
        path.map_or("", String::as_str)
    }

    fn path(&self, owner: Option<&Type>, function: &Function) -> String {
        match owner {
            Some(it) => format!("{}.{}", self.name(it), function.name()),
            None => function.name().into(),
        }
    }

    fn step(&self, call: &Value) -> Result<String> {
        if let Some(name) = call["drop"].as_str() {
            return Ok(format!("\"drop\", {name:?}"));
        }
        let it = self.read(call)?;
        let names: Vec<String> = (it.function.params.iter())
            .map(|it| format!("{:?}", it.name))
            .collect();
        let answer = match it.raises {
            None => format!("Ok({})", it.answer),
            Some(class) => format!("Err(m.{class}, {})", it.answer),
        };
        Ok(format!(
            "{:?}, [{}], [{}], {answer}",
            it.path,
            it.args.join(", "),
            names.join(", ")
        ))
    }

    /// The call, and that a variable of what it returns may also be what the interpreter returned.
    fn typed(&self, line: usize, call: &Value) -> Result<String> {
        let it = self.read(call)?;
        let made = format!("m.{}({})", it.path, it.args.join(", "));
        Ok(match (it.raises, &it.function.ok) {
            (None, ok) if *ok != Type::Unit => {
                format!("    r{line} = {made}\n    r{line} = {}\n", it.answer)
            }
            _ => format!("    {made}\n"),
        })
    }

    fn read(&self, call: &Value) -> Result<Step<'_>> {
        let name = call["call"].as_str().ok_or("no call")?;
        let mut all = self.api.all();
        let found = all.find(|(_, it)| it.path[1..].join("::") == name);
        let (owner, function) = found.ok_or_else(|| format!("there is no {name}"))?;
        let args = call["args"].as_array().ok_or("no arguments")?;
        let mut types: Vec<&Type> = Vec::new();
        types.extend(owner.as_ref().filter(|_| function.receiver.is_some()));
        types.extend(function.params.iter().map(|it| &it.ty));
        if types.len() != args.len() {
            return Err("another number of arguments".into());
        }
        let is_mut = |it: &Type| matches!(it, Type::Ref(snek_ffi::ir::Mutability::Mut, it) if !matches!(**it, Type::Object(_)));
        if types.iter().any(|it| is_mut(it))
            || function.receiver == Some(Receiver::Mut) && !matches!(owner, Some(Type::Object(_)))
        {
            return Err("it writes back to what isn't an object".into());
        }
        let args: Result<Vec<String>> = (types.iter().zip(args))
            .map(|(ty, it)| self.value(ty, it))
            .collect();
        let answer = &call["result"];
        let (raises, answer) = match &function.err {
            None => (None, self.value(&function.ok, answer)?),
            Some(err) => match result(answer)? {
                (true, it) => (None, self.value(&function.ok, it)?),
                (false, it) => (
                    Some(format!("{}Exception", self.name(err))),
                    self.value(err, it)?,
                ),
            },
        };
        Ok(Step {
            path: self.path(owner.as_ref(), function),
            function,
            args: args?,
            raises,
            answer,
        })
    }

    /// The variable of `typed` that stands for any object of this class.
    fn variable(&self, ty: &Type) -> Option<String> {
        let class = self.name(ty);
        self.typed.as_ref()?.borrow_mut().insert(class.into());
        Some(format!("a_{class}"))
    }

    /// The Python expression of a value.
    fn value(&self, ty: &Type, value: &Value) -> Result<String> {
        Ok(match ty {
            Type::Option(_) if value.is_null() => "None".into(),
            Type::Option(inner) | Type::Ref(_, inner) => self.value(inner, value)?,
            _ if is_name(value) => {
                let name = value["object"].as_str().ok_or("no name")?;
                let variable = self.variable(ty);
                variable.unwrap_or_else(|| format!("Name({name:?})"))
            }
            Type::Unit => "None".into(),
            Type::Bool => match value.as_bool().ok_or("no bool")? {
                true => "True".into(),
                false => "False".into(),
            },
            Type::Int(_) => number(value)?,
            Type::Str | Type::String => text(value.as_str().ok_or("no text")?),
            Type::Slice | Type::Vec if self.typed.is_some() => "memoryview(b\"\")".into(),
            Type::Slice | Type::Vec => {
                let hex = value.as_str().ok_or("no bytes")?;
                format!("bytes.fromhex({hex:?})")
            }
            Type::List(_, item) => {
                let items = value.as_array().ok_or("no list")?.iter();
                let items: Result<Vec<String>> = items.map(|it| self.value(item, it)).collect();
                format!("[{}]", items?.join(", "))
            }
            Type::Tuple(types) => {
                let items = types.iter().zip(value.as_array().ok_or("no tuple")?);
                let items: Result<String> = items
                    .map(|(ty, it)| Ok(self.value(ty, it)? + ", "))
                    .collect();
                format!("({})", items?)
            }
            // Nothing tells what is in it.
            Type::Record(i) if self.api.records[*i].opaque.is_some() => {
                let variable = self.variable(ty);
                variable.unwrap_or_else(|| format!("Shown(m.{}, {{}})", self.name(ty)))
            }
            Type::Record(i) => {
                let it = &self.api.records[*i];
                self.made(
                    self.name(ty),
                    &it.fields,
                    &parts(&it.fields, it.tuple, value)?,
                )?
            }
            Type::Enum(i) => {
                let it = &self.api.enums[*i];
                let (_, found, values) = variant(&it.variants, value)?;
                let name = self.name(ty);
                match it.plain() {
                    true => format!("m.{name}.{}", snake(&found.name).to_uppercase()),
                    false => {
                        self.made(&format!("{name}.{}", found.name), &found.fields, &values)?
                    }
                }
            }
            Type::Object(i) => {
                if let Some(variable) = self.variable(ty) {
                    return Ok(variable);
                }
                let it = &self.api.objects[*i];
                let (n, found, values) = shown(&it.variants, &it.methods, value)?;
                let mut tells = Vec::new();
                for method in &it.methods {
                    let answer = match &method.access {
                        Access::Which => n.to_string(),
                        Access::Take(name) if name.as_ref().is_none_or(|it| *it == found.name) => {
                            let whole =
                                Value::Array(values.iter().map(|it| (*it).clone()).collect());
                            let whole = if values.len() == 1 { values[0] } else { &whole };
                            self.value(&method.ok, whole)?
                        }
                        Access::Take(_) => "None".into(),
                        _ => continue,
                    };
                    tells.push(format!("{:?}: {answer}", method.name()));
                }
                format!("Shown(m.{}, {{{}}})", self.name(ty), tells.join(", "))
            }
            ty => return Err(format!("no Python for {ty:?}").into()),
        })
    }

    fn made(&self, name: &str, fields: &[Field], values: &[&Value]) -> Result<String> {
        let all: Result<Vec<String>> = (fields.iter().zip(values))
            .map(|(it, value)| {
                Ok(format!(
                    "{}={}",
                    field(&it.name),
                    self.value(&it.ty, value)?
                ))
            })
            .collect();
        Ok(format!("m.{name}({})", all?.join(", ")))
    }
}
