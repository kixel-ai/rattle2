//! The Python that replays the calls of one crate. It says what each call takes and returns as Python's values, by the types of
//! the API, and `../../python/replay.py` makes the calls and compares. It never reads what `snek ffi` wrote.

use crate::Error;
use crate::c::{is_name, number, parts, result, shown, variant};
use serde_json::Value;
use snek_ffi::Library;
use snek_ffi::ir::{Access, Api, Field, Function, Receiver, Type};
use snek_ffi::name::snake;
use std::fmt::Write;

type Result<T> = std::result::Result<T, Error>;

/// `answered` has the names of the files in `mir/` with an answer for each line of `cases.txt`.
pub fn program(library: &Library, calls: &[Value], answered: &[String]) -> Result<String> {
    let (api, name) = (&library.api, &library.name);
    let writer = Writer { api };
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
    out.push_str("]\n\nreplay(m, CALLS, CASES, ALL)\n");
    Ok(out)
}

struct Writer<'a> {
    api: &'a Api,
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
        let names: Vec<String> = (function.params.iter())
            .map(|it| format!("{:?}", it.name))
            .collect();
        let answer = &call["result"];
        let answer = match &function.err {
            None => format!("Ok({})", self.value(&function.ok, answer)?),
            Some(err) => match result(answer)? {
                (true, it) => format!("Ok({})", self.value(&function.ok, it)?),
                (false, it) => format!(
                    "Err(m.{}Exception, {})",
                    self.name(err),
                    self.value(err, it)?
                ),
            },
        };
        Ok(format!(
            "{:?}, [{}], [{}], {answer}",
            self.path(owner.as_ref(), function),
            args?.join(", "),
            names.join(", ")
        ))
    }

    /// The Python expression of a value.
    fn value(&self, ty: &Type, value: &Value) -> Result<String> {
        Ok(match ty {
            _ if is_name(value) => {
                let name = value["object"].as_str().ok_or("no name")?;
                format!("Name({name:?})")
            }
            Type::Unit => "None".into(),
            Type::Bool => match value.as_bool().ok_or("no bool")? {
                true => "True".into(),
                false => "False".into(),
            },
            Type::Int(_) => number(value)?,
            Type::Str | Type::String => text(value.as_str().ok_or("no text")?),
            Type::Slice | Type::Vec => {
                let hex = value.as_str().ok_or("no bytes")?;
                format!("bytes.fromhex({hex:?})")
            }
            Type::Ref(_, inner) => self.value(inner, value)?,
            Type::Option(_) if value.is_null() => "None".into(),
            Type::Option(inner) => self.value(inner, value)?,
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
                format!("Shown({{{}}})", tells.join(", "))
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
