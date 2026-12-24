//! The Go that replays the calls of one crate. It knows what the package is called in Go, and never reads that.

use crate::Error;
use crate::c::{hex, is_name, number, parts, result, variant};
use serde_json::Value;
use snek_ffi::abi::Abi;
use snek_ffi::go::{package, pascal};
use snek_ffi::ir::{Field, Function, Mutability, Receiver, Type};
use std::collections::BTreeMap;
use std::fmt::Write;

type Result<T> = std::result::Result<T, Error>;

struct Writer<'a> {
    abi: &'a Abi<'a>,
    package: String,
    lines: String,
    /// The Go variable of each object that has a name.
    named: BTreeMap<String, String>,
    count: usize,
}

/// `answered` has the names of the files in `mir/` with an answer for each line of `cases.txt`.
pub fn program(abi: &Abi, calls: &[Value], answered: &[String]) -> Result<String> {
    let mut writer = Writer {
        abi,
        package: package(abi),
        lines: String::new(),
        named: BTreeMap::new(),
        count: 0,
    };
    for (n, call) in calls.iter().enumerate() {
        let line = n + 1;
        writeln!(writer.lines, "\tat = \"line {line} of calls.txt\"")?;
        (writer.step(call)).map_err(|error| format!("line {line} of calls.txt: {error}"))?;
    }
    // A second call does nothing.
    for it in writer.named.values() {
        writeln!(writer.lines, "\t{it}.Free()\n\t{it}.Free()")?;
    }
    for (_, function) in abi.api.all() {
        if answered.iter().any(|it| it == function.name()) {
            let (name, go) = (function.name(), pascal(&function.path[1..]));
            writeln!(
                writer.lines,
                "\tcases(t, \"{}\", \"{name}\", {}.{go})",
                abi.prefix, writer.package
            )?;
        }
    }
    let Writer { package, lines, .. } = writer;
    let title = pascal(std::slice::from_ref(&package));
    Ok(format!(
        "// Written by snek-ffi/examples/replay.\n\npackage replay\n\nimport (\n\t\"testing\"\n\n\t\"replay/go/{package}\"\n)\n\n\
         func TestReplay{title}(t *testing.T) {{\n\tvar at string\n{lines}\t_ = at\n}}\n"
    ))
}

impl Writer<'_> {
    fn name(&self, path: &[String]) -> String {
        format!("{}.{}", self.package, pascal(&path[1..]))
    }

    fn go(&self, ty: &Type) -> Result<String> {
        let api = self.abi.api;
        Ok(match ty {
            Type::Bool => "bool".into(),
            Type::Int(it) => match it.rust() {
                "usize" => "uint".into(),
                "isize" => "int".into(),
                it => it
                    .replace('u', "uint")
                    .replace("i", "int")
                    .replace("uintnt", "uint"),
            },
            Type::Str | Type::String => "string".into(),
            Type::Slice | Type::Vec => "[]byte".into(),
            Type::List(_, it) => format!("[]{}", self.go(it)?),
            Type::Record(i) => self.name(&api.records[*i].path),
            Type::Enum(i) => self.name(&api.enums[*i].path),
            other => return Err(format!("no Go for {other:?}").into()),
        })
    }

    /// A Go expression of the value, of its own type.
    fn value(&self, ty: &Type, value: &Value) -> Result<String> {
        let api = self.abi.api;
        Ok(match ty {
            Type::Object(_) => (self.named.get(&value.to_string()))
                .ok_or_else(|| format!("nothing is called {value} yet"))?
                .clone(),
            Type::Bool => value.as_bool().ok_or("not a bool")?.to_string(),
            Type::Int(_) => format!("{}({})", self.go(ty)?, number(value)?),
            Type::Str | Type::String => quoted(value.as_str().ok_or("not text")?.as_bytes()),
            Type::Slice | Type::Vec => format!("[]byte({})", quoted(&hex(value)?)),
            Type::List(_, item) => {
                let all = value.as_array().ok_or("not a list")?.iter();
                let all: Vec<String> = all.map(|it| self.value(item, it)).collect::<Result<_>>()?;
                format!("{}{{{}}}", self.go(ty)?, all.join(", "))
            }
            Type::Option(_) if value.is_null() => "nil".into(),
            Type::Option(inner)
                if matches!(
                    **inner,
                    Type::Vec | Type::List(..) | Type::Object(_) | Type::Ref(..)
                ) =>
            {
                self.value(inner, value)?
            }
            Type::Option(inner) => format!("some({})", self.value(inner, value)?),
            Type::Ref(_, inner) => self.value(inner, value)?,
            Type::Record(i) => {
                let it = &api.records[*i];
                let values = parts(&it.fields, it.tuple, value)?;
                format!(
                    "{}{{{}}}",
                    self.go(ty)?,
                    self.fields(&it.fields, it.tuple, &values)?
                )
            }
            Type::Enum(i) => {
                let it = &api.enums[*i];
                let (_, found, values) = variant(&it.variants, value)?;
                let name = self.go(ty)?;
                match it.plain() {
                    true => format!("{name}_{}", found.name),
                    false => {
                        let fields = self.fields(&found.fields, found.tuple, &values)?;
                        format!("{name}({name}_{}{{{fields}}})", found.name)
                    }
                }
            }
            other => return Err(format!("no Go for {other:?}").into()),
        })
    }

    fn fields(&self, fields: &[Field], is_tuple: bool, values: &[&Value]) -> Result<String> {
        let mut all = Vec::new();
        for (n, (it, value)) in fields.iter().zip(values).enumerate() {
            let name = match (is_tuple, fields.len()) {
                (true, 1) => "Value".to_string(),
                (true, _) => format!("V{n}"),
                _ => pascal(std::slice::from_ref(&it.name)),
            };
            all.push(format!("{name}: {}", self.value(&it.ty, value)?));
        }
        Ok(all.join(", "))
    }

    fn step(&mut self, call: &Value) -> Result<()> {
        if let Some(name) = call["drop"].as_str() {
            let key = serde_json::json!({ "object": name }).to_string();
            let it = self.named.remove(&key).ok_or("nothing to drop")?;
            writeln!(self.lines, "\t{it}.Free()")?;
            return Ok(());
        }
        let name = call["call"].as_str().ok_or("no call")?;
        let mut all = self.abi.api.all();
        let found = all.find(|(_, it)| it.path[1..].join("::") == name);
        let (owner, function) = found.ok_or_else(|| format!("Go has no {name}"))?;
        self.call(owner.as_ref(), function, call)
    }

    fn call(&mut self, owner: Option<&Type>, function: &Function, call: &Value) -> Result<()> {
        let mut given = call["args"].as_array().ok_or("no args")?.iter();
        let mut moved = Vec::new();
        let mut takes = |ty: &Type, value: &Value| {
            if matches!(ty, Type::Object(i) if !self.abi.api.objects[*i].copy) {
                moved.push(value.to_string());
            }
        };
        let own = pascal(&function.path[function.path.len() - 1..]);
        let mut callee = match (function.receiver, owner) {
            (Some(receiver), Some(owner)) => {
                let value = given.next().ok_or("no self")?;
                if receiver == Receiver::Owned {
                    takes(owner, value);
                }
                format!("{}.{own}", self.value(owner, value)?)
            }
            (None, Some(_)) if own == "New" => format!(
                "{}.New{}",
                self.package,
                pascal(&function.path[1..function.path.len() - 1])
            ),
            _ => self.name(&function.path),
        };
        // A type comes first.
        let api = self.abi.api;
        let mut types =
            (api.records.iter().map(|it| &it.path)).chain(api.enums.iter().map(|it| &it.path));
        if function.receiver.is_none() && types.any(|it| self.name(it) == callee) {
            callee.push('_');
        }
        let mut args = Vec::new();
        let mut has_text = false;
        for (param, value) in function.params.iter().zip(given) {
            args.push(self.value(&param.ty, value)?);
            takes(&param.ty, value);
            self.abi.inside(&param.ty, &mut |it| {
                has_text |= matches!(it, Type::Str | Type::String);
            });
        }
        let has_handle = function.receiver.is_some()
            || (function.params.iter()).any(|it| self.abi.has_handles(&it.ty));
        let is_fallible = has_handle || has_text || function.err.is_some();
        let made = format!("{callee}({})", args.join(", "));
        let answer = &call["result"];
        let (ok, is_optional) = match &function.ok {
            Type::Option(it) => (&**it, true),
            ty => (ty, false),
        };
        self.count += 1;
        let n = self.count;
        if let Type::Ref(m, _) = ok {
            // Both forms see the same.
            let wanted = self.value(&function.ok, answer)?;
            if *m == Mutability::Not {
                writeln!(
                    self.lines,
                    "\tgot{n}, err{n} := {made}\n\tsame(t, at, err{n}, nil)\n\tsame(t, at, got{n}, {wanted})"
                )?;
            }
            let mut args = args;
            args.push(format!(
                "func(lent []byte) error {{\n\t\tsame(t, at, lent, {wanted})\n\t\treturn errView\n\t}}"
            ));
            let view = format!("{callee}View({})", args.join(", "));
            match is_optional {
                true => {
                    let (is_there, why) = match answer.is_null() {
                        true => ("false", "nil"),
                        false => ("true", "errView"),
                    };
                    writeln!(
                        self.lines,
                        "\tthere{n}, viewed{n} := {view}\n\tsame(t, at, there{n}, {is_there})\n\tsame(t, at, viewed{n}, {why})"
                    )?;
                }
                false => writeln!(self.lines, "\tsame(t, at, {view}, errView)")?,
            }
            return Ok(());
        }
        let (held, error) = match &function.err {
            None => (answer, "nil".to_string()),
            Some(err) => match result(answer)? {
                (true, held) => (held, "nil".to_string()),
                (false, held) => (&Value::Null, format!("error({})", self.value(err, held)?)),
            },
        };
        match (function.ok == Type::Unit, is_fallible) {
            (true, false) => writeln!(self.lines, "\t{made}")?,
            (true, true) => writeln!(self.lines, "\tsame(t, at, {made}, {error})")?,
            (false, false) => writeln!(self.lines, "\tgot{n} := {made}")?,
            (false, true) => {
                writeln!(
                    self.lines,
                    "\tgot{n}, err{n} := {made}\n\tsame(t, at, err{n}, {error})"
                )?;
            }
        }
        for it in moved {
            self.named.remove(&it);
        }
        if function.ok == Type::Unit {
            return Ok(());
        }
        if matches!(ok, Type::Object(_)) && !held.is_null() {
            if !is_name(held) {
                return Err("the interpreter shows more than its name".into());
            }
            writeln!(self.lines, "\tif got{n} == nil {{\n\t\tt.Fatal(at)\n\t}}")?;
            if self
                .named
                .insert(held.to_string(), format!("got{n}"))
                .is_some()
            {
                return Err(format!("another is called {held} still").into());
            }
            return Ok(());
        }
        // What it returns beside an error is Go's zero.
        let wanted = match error == "nil" {
            true => self.value(&function.ok, held)?,
            false => format!("zero(got{n})"),
        };
        writeln!(self.lines, "\tsame(t, at, got{n}, {wanted})")?;
        Ok(())
    }
}

fn quoted(bytes: &[u8]) -> String {
    let all: String = bytes.iter().map(|it| format!("\\x{it:02x}")).collect();
    format!("\"{all}\"")
}
