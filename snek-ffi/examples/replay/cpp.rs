//! The C++ that replays the calls of one crate. It frees nothing: the classes do.

use crate::Error;
use crate::c::{bytes, hex, int, is_name, number, parts, result, shown, variant};
use serde_json::Value;
use snek_ffi::abi::{Abi, Back, Lent, Twin};
use snek_ffi::cpp::Names;
use snek_ffi::ir::{Access, Closure, Collection, Field, Function, Mutability, Receiver, Type};
use snek_ffi::name::escape;
use std::collections::HashMap;
use std::fmt::Write;

type Result<T> = std::result::Result<T, Error>;

/// Whether a replay lends its objects and bytes, where a function has a form for that.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Plain,
    Ref,
}

/// A value that later calls name, in a `std::optional` of its own.
struct Named {
    variable: String,
    ty: Type,
    /// What the interpreter showed of it, if that isn't just its name.
    shown: Option<Value>,
    /// Whether it is a checked borrow.
    borrow: Option<Mutability>,
}

struct Writer<'a> {
    abi: &'a Abi<'a>,
    names: Names<'a>,
    mode: Mode,
    /// The statements of the block that is written.
    lines: Vec<String>,
    /// Variables that outlive a call.
    globals: String,
    named: HashMap<String, Named>,
    /// So that no two names are the same.
    count: usize,
}

/// `answered` has the names of the files in `mir/` with an answer for each line of `cases.txt`.
pub fn program(abi: &Abi, calls: &[Value], answered: &[String]) -> Result<String> {
    let lib = &abi.prefix;
    let mut out = format!(
        "// Written by snek-ffi/examples/replay.\n#include \"{lib}.hpp\"\n#include \"test.hpp\"\n\n"
    );
    for (mode, name) in [(Mode::Plain, "plain"), (Mode::Ref, "ref")] {
        let mut writer = Writer {
            abi,
            names: Names::new(abi),
            mode,
            lines: Vec::new(),
            globals: String::new(),
            named: HashMap::new(),
            count: 0,
        };
        // Each call is a function of its own, as compilers take long for a large one.
        let (mut functions, mut body) = (String::new(), String::new());
        for (n, call) in calls.iter().enumerate() {
            let line = n + 1;
            let about = || format!("line {line} of {lib}'s calls.txt");
            let block = writer.block(|it| it.step(call));
            let block = block.map_err(|error| format!("{}: {error}", about()))?;
            functions += &std::mem::take(&mut writer.globals);
            writeln!(functions, "static void {name}_{line}() {{\n{block}}}")?;
            writeln!(body, "\tat = \"{}, {name}\";\n\t{name}_{line}();", about())?;
        }
        let rest = writer.block(Writer::finish)?;
        writeln!(
            functions,
            "{}static void {name}_rest() {{\n{rest}}}",
            writer.globals
        )?;
        writeln!(
            body,
            "\tat = \"what is left of {lib}, {name}\";\n\t{name}_rest();"
        )?;
        for (_, function) in abi.api.all() {
            let takes_bytes = matches!(&function.params[..], [it] if matches!(&it.ty, Type::Ref(_, it) if **it == Type::Slice));
            let is_answered = answered.iter().any(|it| it == function.name());
            if !(takes_bytes && is_answered && function.receiver.is_none()) {
                continue;
            }
            let bytes = match mode {
                Mode::Plain => "bytes".to_string(),
                Mode::Ref => format!("{lib}::buf_as_ref({lib}::buf_copy(bytes))"),
            };
            // The copy lives until the call is over.
            writeln!(
                body,
                "\tcases(folder, \"{}\", [](std::span<const uint8_t> bytes) {{ return {lib}::{}({bytes}); }});",
                function.name(),
                writer.names.free(function)
            )?;
        }
        writeln!(
            out,
            "{functions}static void replay_{name}(const char *folder) {{\n{body}}}\n"
        )?;
    }
    // Some answers depend on all calls before, so a process makes the calls of one mode only.
    writeln!(
        out,
        "int main(int argc, char **argv) {{
	CHECK(argc == 3);
	return run([&] {{
		LIBRARY({lib});
		if (std::string_view(argv[1]) == \"plain\") replay_plain(argv[2]);
		if (std::string_view(argv[1]) == \"ref\") replay_ref(argv[2]);
	}});
}}"
    )?;
    Ok(out)
}

/// A view of bytes or text.
fn view(ty: &Type, value: &Value) -> Result<String> {
    let bytes = bytes(ty, value)?;
    let text: String = bytes.iter().map(|it| format!("\\{it:03o}")).collect();
    let of = match ty.base() {
        Type::Str | Type::String => "text",
        _ => "bytes",
    };
    Ok(format!("{of}(\"{text}\", {})", bytes.len()))
}

impl Writer<'_> {
    /// The lines that this writes.
    fn block(&mut self, write: impl FnOnce(&mut Self) -> Result<()>) -> Result<String> {
        let before = std::mem::take(&mut self.lines);
        let done = write(self);
        let lines = std::mem::replace(&mut self.lines, before);
        done?;
        Ok(lines.iter().map(|it| format!("\t{it}\n")).collect())
    }

    fn fresh(&mut self, stem: &str) -> String {
        self.count += 1;
        let mode = match self.mode {
            Mode::Plain => "p",
            Mode::Ref => "r",
        };
        format!("{stem}_{mode}{}", self.count)
    }

    fn line(&mut self, line: String) {
        self.lines.push(line);
    }

    fn check(&mut self, condition: String) {
        self.line(format!("CHECK({condition});"));
    }

    /// A new variable with this value.
    fn bind(&mut self, stem: &str, value: &str) -> String {
        let name = self.fresh(stem);
        self.line(format!("auto {name} = {value};"));
        name
    }

    fn lib(&self) -> &str {
        &self.abi.prefix
    }

    /// The method's name in its class.
    fn method(&self, owner: &Type, function: &Function) -> Result<String> {
        let api = self.abi.api;
        let methods = match owner {
            Type::Object(i) => &api.objects[*i].methods,
            Type::Record(i) => &api.records[*i].methods,
            Type::Enum(i) => &api.enums[*i].methods,
            _ => return Err("it has no methods".into()),
        };
        let mut all = methods.iter().zip(self.names.members(owner).methods);
        let found = all.find(|(it, _)| it.path == function.path);
        Ok(found.ok_or("no such method")?.1)
    }

    // ---- C++ values of what the interpreter was given or gave

    /// A C++ expression of the value, which owns it. It moves out of the variable of an object that isn't `Copy`.
    fn value(&mut self, ty: &Type, value: &Value) -> Result<String> {
        if let (Type::Object(_) | Type::Record(_), Some(it)) =
            (ty, self.named.get(&value.to_string()))
        {
            let it = &it.variable;
            return Ok(match ty {
                Type::Object(i) if self.abi.api.objects[*i].copy => format!("{it}.clone()"),
                Type::Object(_) => format!("std::move({it})"),
                _ => it.clone(),
            });
        }
        let cpp = self.names.owned(ty);
        Ok(match ty {
            Type::Unit => format!("{cpp}()"),
            Type::Bool => value.as_bool().ok_or("not a bool")?.to_string(),
            Type::Int(it) => int(*it, &number(value)?),
            Type::U128 => {
                let it: u128 = number(value)?.parse()?;
                let (low, high) = (it & u128::from(u64::MAX), it >> 64);
                format!("{cpp}{{UINT64_C({low}), UINT64_C({high})}}")
            }
            Type::I128 => {
                let it: i128 = number(value)?.parse()?;
                let low = it.cast_unsigned() & u128::from(u64::MAX);
                let high = int(snek_ffi::ir::Int::I64, &(it >> 64).to_string());
                format!("{cpp}{{UINT64_C({low}), {high}}}")
            }
            Type::F32 => format!("std::bit_cast<float>(UINT32_C({}))", number(value)?),
            Type::F64 => format!("std::bit_cast<double>(UINT64_C({}))", number(value)?),
            Type::Str | Type::String | Type::Slice | Type::Vec => {
                format!("{cpp}({})", view(ty, value)?)
            }
            Type::Array(_) => {
                let all: Vec<String> = hex(value)?.iter().map(u8::to_string).collect();
                format!("{cpp}{{{}}}", all.join(", "))
            }
            Type::List(collection, item) => {
                let all = value.as_array().ok_or("not a list")?;
                let items: Vec<String> = (all.iter())
                    .map(|it| self.value(item, it))
                    .collect::<Result<_>>()?;
                match collection {
                    Collection::Array(_) => format!("{cpp}{{{}}}", items.join(", ")),
                    _ => format!("list<{}>({})", self.names.owned(item), items.join(", ")),
                }
            }
            Type::Option(_) if value.is_null() => format!("{cpp}()"),
            Type::Option(inner) => format!("{cpp}(std::in_place, {})", self.value(inner, value)?),
            Type::Result(ok, err) => match result(value)? {
                (true, _) if **ok == Type::Unit => format!("{cpp}()"),
                (true, held) => format!("{cpp}(std::in_place, {})", self.value(ok, held)?),
                (false, held) => format!("{cpp}(std::unexpect, {})", self.value(err, held)?),
            },
            Type::Ref(_, inner) => self.value(inner, value)?,
            Type::Tuple(types) => {
                let all = value.as_array().filter(|it| it.len() == types.len());
                let all = all.ok_or("not a tuple")?;
                let fields: Vec<String> = (types.iter().zip(all))
                    .map(|(ty, it)| self.value(ty, it))
                    .collect::<Result<_>>()?;
                format!("{cpp}({})", fields.join(", "))
            }
            Type::Record(i) => {
                let it = &self.abi.api.records[*i];
                if it.opaque.is_some() {
                    return self.converted(ty, &it.methods, value);
                }
                let values = parts(&it.fields, it.tuple, value)?;
                format!("{cpp}{{{}}}", self.fields(&it.fields, &values)?)
            }
            Type::Enum(i) => {
                let it = &self.abi.api.enums[*i];
                let (_, found, values) = variant(&it.variants, value)?;
                if it.plain() {
                    return Ok(format!("{cpp}::{}", escape(&found.name)));
                }
                let payload = format!("{}::{}", self.lib(), self.names.payload(*i, found));
                format!(
                    "{cpp}({payload}{{{}}})",
                    self.fields(&found.fields, &values)?
                )
            }
            Type::Object(i) => {
                let it = &self.abi.api.objects[*i];
                if is_name(value) || it.variants.is_empty() {
                    return Err(format!("nothing is called {value} yet").into());
                }
                let (_, found, values) = shown(it.variants.as_slice(), &it.methods, value)?;
                let make = it.methods.iter().find(|it| match &it.access {
                    Access::Make(Some(it)) => *it == found.name,
                    Access::Make(None) => true,
                    _ => false,
                });
                let make = make.ok_or("nothing makes it")?;
                let mut args = Vec::new();
                for (param, it) in make.params.iter().zip(&values) {
                    args.push(self.value(&param.ty, it)?);
                }
                format!("{cpp}::{}({})", self.method(ty, make)?, args.join(", "))
            }
            Type::Closure(_) => return Err("a callback is no value".into()),
        })
    }

    fn fields(&mut self, fields: &[Field], values: &[&Value]) -> Result<String> {
        let all: Vec<String> = (fields.iter().zip(values))
            .map(|(field, it)| self.value(&field.ty, it))
            .collect::<Result<_>>()?;
        Ok(all.join(", "))
    }

    /// An opaque value, made of what it converts from.
    fn converted(&mut self, ty: &Type, methods: &[Function], value: &Value) -> Result<String> {
        for it in methods {
            let from = it.params.first().map(|it| it.ty.base());
            let is_like = matches!(
                (value, from),
                (Value::Number(_), Some(Type::Int(_))) | (Value::String(_), Some(Type::Slice))
            );
            if is_like && matches!(it.access, Access::From { fallible: true }) {
                let from = self.value(&it.params[0].ty, value)?;
                let (cpp, method) = (self.names.owned(ty), self.method(ty, it)?);
                return Ok(format!("{cpp}::{method}({from}).value()"));
            }
        }
        Err(format!("nothing makes an opaque value of {value}").into())
    }

    // ---- Comparisons

    /// Compares what C++ got with what the interpreter gave, and moves each object out of it that gets a name.
    fn same(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        match ty {
            Type::Unit => {}
            Type::Bool | Type::Int(_) | Type::U128 | Type::I128 => {
                let it = self.value(ty, value)?;
                self.check(format!("({got} == {it})"));
            }
            Type::F32 => self.check(format!(
                "std::bit_cast<uint32_t>({got}) == {}u",
                number(value)?
            )),
            Type::F64 => self.check(format!(
                "std::bit_cast<uint64_t>({got}) == UINT64_C({})",
                number(value)?
            )),
            Type::Str | Type::String | Type::Slice | Type::Vec => {
                let it = view(ty, value)?;
                self.check(format!("same({got}, {it})"));
            }
            Type::Array(_) => {
                let it = view(&Type::Slice, value)?;
                self.check(format!("same({got}, {it})"));
            }
            Type::List(_, item) => {
                let all = value.as_array().ok_or("not a list")?;
                self.check(format!("{got}.size() == {}", all.len()));
                for (n, it) in all.iter().enumerate() {
                    self.same(item, &format!("{got}[{n}]"), it)?;
                }
            }
            Type::Option(_) if value.is_null() => self.check(format!("!{got}.has_value()")),
            Type::Option(inner) => {
                self.check(format!("{got}.has_value()"));
                self.same(inner, &format!("(*{got})"), value)?;
            }
            Type::Result(ok, err) => {
                let (is_ok, held) = result(value)?;
                self.check(format!("{got}.has_value() == {is_ok}"));
                match is_ok {
                    true => self.same(ok, &format!("(*{got})"), held)?,
                    false => self.same(err, &format!("{got}.error()"), held)?,
                }
            }
            Type::Ref(_, inner) => self.same(inner, got, value)?,
            Type::Tuple(types) => {
                let all = value.as_array().ok_or("not a tuple")?;
                for (n, (ty, it)) in types.iter().zip(all).enumerate() {
                    self.same(ty, &format!("std::get<{n}>({got})"), it)?;
                }
            }
            Type::Record(_) if is_name(value) => self.keep(ty, got, value, None, None),
            Type::Record(i) => {
                let it = &self.abi.api.records[*i];
                if it.opaque.is_some() {
                    let wanted = self.value(ty, value)?;
                    let wanted = self.bind("wanted", &wanted);
                    self.check(format!(
                        "std::memcmp(&{got}.raw(), &{wanted}.raw(), sizeof {wanted}) == 0"
                    ));
                    return Ok(());
                }
                let values = parts(&it.fields, it.tuple, value)?;
                for (field, value) in it.fields.iter().zip(values) {
                    self.same(&field.ty, &format!("{got}.{}", escape(&field.name)), value)?;
                }
                self.equal(ty, got, value)?;
            }
            Type::Enum(i) => {
                let it = &self.abi.api.enums[*i];
                let (n, found, values) = variant(&it.variants, value)?;
                if it.plain() {
                    let wanted = self.value(ty, value)?;
                    self.check(format!("{got} == {wanted}"));
                } else {
                    self.check(format!("{got}.index() == {n}"));
                    for (field, value) in found.fields.iter().zip(values) {
                        let inside = format!("std::get<{n}>({got}).{}", escape(&field.name));
                        self.same(&field.ty, &inside, value)?;
                    }
                }
                self.equal(ty, got, value)?;
            }
            Type::Object(i) => {
                let known = self.named.get(&value.to_string());
                // A checked borrow of what had this name gives way.
                if let Some(known) = known.filter(|it| it.borrow.is_none()) {
                    let known = known.variable.clone();
                    return self.probe(*i, got, &known);
                }
                let shown = (!is_name(value)).then(|| value.clone());
                self.keep(ty, got, value, shown, None);
            }
            Type::Closure(_) => return Err("a callback is no value".into()),
        }
        Ok(())
    }

    /// Has Rust compare the same two values, and write one down, as far as the type can.
    fn equal(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        let (traits, function) = match ty {
            Type::Record(i) => (self.abi.api.records[*i].traits, None),
            Type::Enum(i) => {
                let it = &self.abi.api.enums[*i];
                (it.traits, it.plain().then(|| self.names.debug(*i)))
            }
            _ => return Ok(()),
        };
        if traits.eq {
            let it = self.value(ty, value)?;
            self.check(format!("({got} == {it})"));
        }
        if traits.debug {
            let debug = match function {
                Some(it) => format!("{}::{it}({got})", self.lib()),
                None => format!("{got}.{}()", self.names.members(ty).debug),
            };
            self.check(format!("!{debug}.empty()"));
        }
        Ok(())
    }

    /// Keeps a value for later calls, by what they call it.
    fn keep(
        &mut self,
        ty: &Type,
        got: &str,
        value: &Value,
        shown: Option<Value>,
        borrow: Option<Mutability>,
    ) {
        let optional = self.fresh("kept");
        let of = self.names.owned(ty);
        let of = match borrow {
            Some(Mutability::Not) => format!("snek::ref<{of}>"),
            Some(Mutability::Mut) => format!("snek::ref_mut<{of}>"),
            None => of,
        };
        let _ = writeln!(self.globals, "static std::optional<{of}> {optional};");
        self.line(format!("{optional}.emplace(std::move({got}));"));
        let it = Named {
            variable: format!("(*{optional})"),
            ty: ty.clone(),
            shown,
            borrow,
        };
        self.named.insert(value.to_string(), it);
    }

    /// Checks that all that two objects or borrows tell of their values is the same.
    fn probe(&mut self, i: usize, one: &str, other: &str) -> Result<()> {
        let ty = Type::Object(i);
        for it in &self.abi.api.objects[i].methods {
            let is_plain =
                it.receiver == Some(Receiver::Ref) && it.params.is_empty() && it.err.is_none();
            if !is_plain || !(matches!(it.ok, Type::Int(_) | Type::Bool) || Abi::is_buf(&it.ok)) {
                continue;
            }
            let method = self.method(&ty, it)?;
            let copied = |of: &str| format!("copied({of}.{method}())");
            self.check(format!("({} == {})", copied(one), copied(other)));
        }
        Ok(())
    }

    // ---- Calls

    fn step(&mut self, call: &Value) -> Result<()> {
        if let Some(name) = call["drop"].as_str() {
            return self.end(&serde_json::json!({ "object": name }).to_string());
        }
        let name = call["call"].as_str().ok_or("no call")?;
        let abi = self.abi;
        let mut all = abi.api.all();
        let found = all.find(|(_, it)| it.path[1..].join("::") == name);
        let (owner, function) = found.ok_or_else(|| format!("C++ has no {name}"))?;
        self.line(format!("// {name}"));
        self.call(owner.as_ref(), function, call)
    }

    /// Drops what has a name.
    fn end(&mut self, key: &str) -> Result<()> {
        let it = (self.named.remove(key)).ok_or_else(|| format!("nothing is called {key}"))?;
        let (Type::Object(i), None) = (&it.ty, it.borrow) else {
            return Ok(());
        };
        let variable = &it.variable;
        if let Some(shown) = &it.shown {
            return self.open(*i, variable, shown);
        }
        if self.abi.api.objects[*i].traits.clone {
            let clone = self.bind("clone", &format!("{variable}.clone()"));
            self.probe(*i, &clone, variable)?;
        }
        self.dropped(*i, variable);
        Ok(())
    }

    fn dropped(&mut self, i: usize, variable: &str) {
        self.lendable(i, variable);
        if self.abi.checked[i] {
            self.line(format!("{variable}.drop();"));
        }
        self.reset(variable);
    }

    /// Checks that both borrows of an object lead to it.
    fn lendable(&mut self, i: usize, variable: &str) {
        if self.abi.refable(i) {
            let raw = |of: &str| format!("{variable}.{of}.raw");
            let (one, other) = (raw("as_ref().raw()"), raw("as_mut().raw().shared"));
            self.check(format!("{one}.ptr == {other}.ptr"));
        }
    }

    /// Ends a kept object.
    fn reset(&mut self, variable: &str) {
        let optional = variable.trim_start_matches("(*").trim_end_matches(')');
        self.line(format!("{optional}.reset();"));
    }

    /// Takes an object apart, and compares each field.
    fn open(&mut self, i: usize, variable: &str, shown_as: &Value) -> Result<()> {
        let (ty, it) = (Type::Object(i), &self.abi.api.objects[i]);
        if it.traits.eq {
            self.check(format!("({variable} == std::as_const({variable}))"));
        }
        if it.traits.debug {
            let debug = self.names.members(&ty).debug;
            self.check(format!("!{variable}.{debug}().empty()"));
        }
        if it.traits.clone {
            self.check(format!("{variable}.clone().raw() != nullptr"));
        }
        let (n, found, values) = shown(&it.variants, &it.methods, shown_as)?;
        if let Some(which) = it.methods.iter().find(|it| it.access == Access::Which) {
            let method = self.method(&ty, which)?;
            self.check(format!("{variable}.{method}() == {n}"));
            if self.abi.refable(i) {
                self.check(format!("{variable}.as_ref().{method}() == {n}"));
            }
        }
        let take = it.methods.iter().find(|it| match &it.access {
            Access::Take(Some(it)) => *it == found.name,
            Access::Take(None) => true,
            _ => false,
        });
        let Some(take) = take else {
            self.dropped(i, variable);
            return Ok(());
        };
        self.lendable(i, variable);
        let value = match values.as_slice() {
            [one] => (*one).clone(),
            all => Value::Array(all.iter().map(|it| (*it).clone()).collect()),
        };
        let call = format!("std::move({variable}).{}()", self.method(&ty, take)?);
        self.answered(take, None, &call, &value)?;
        match it.copy {
            true => self.dropped(i, variable),
            false => self.reset(variable),
        }
        Ok(())
    }

    fn call(&mut self, owner: Option<&Type>, function: &Function, call: &Value) -> Result<()> {
        let abi = self.abi;
        let all = call["args"].as_array().ok_or("no args")?;
        let is_borrow = (all.iter())
            .any(|it| (self.named.get(&it.to_string())).is_some_and(|it| it.borrow.is_some()));
        let is_lent = |it: &Twin| it.receiver.is_some();
        let has_plain = abi.export(function, owner).is_some();
        let twin = abi.twin(function, owner).filter(|it| {
            // What has no other form in C++, or an overload that says no more.
            let is_only = !has_plain || !is_lent(it) && it.returns.iter().all(Option::is_none);
            self.mode == Mode::Ref || is_borrow || is_only
        });
        let mut given = all.iter();
        let mut after = call["after"].as_array().into_iter().flatten();
        let mut args = Vec::new();
        // What to compare once it returned.
        let mut written = Vec::new();
        let mut moved = Vec::new();
        let mut counts = Vec::new();
        let lib = self.lib().to_string();
        let mut callee = match owner {
            Some(Type::Enum(i)) if abi.api.enums[*i].plain() => {
                format!("{lib}::{}", self.names.free(function))
            }
            Some(ty) => format!("{}::{}", self.names.owned(ty), self.method(ty, function)?),
            None => format!("{lib}::{}", self.names.free(function)),
        };
        if let Some(receiver) = function.receiver {
            let owner = owner.ok_or("a method of nothing")?;
            let value = given.next().ok_or("no self")?;
            let on = if let Type::Object(i) = owner {
                let known = self.named.get(&value.to_string());
                let known = known.map(|it| (it.variable.clone(), it.borrow));
                let (variable, borrow) = match known {
                    Some(it) => it,
                    None => {
                        let it = self.value(owner, value)?;
                        (self.bind("made", &it), None)
                    }
                };
                match receiver {
                    Receiver::Owned if !abi.api.objects[*i].copy => {
                        self.moves(owner, value, &mut moved);
                        format!("std::move({variable})")
                    }
                    Receiver::Ref | Receiver::Mut
                        if borrow.is_none() && twin.as_ref().is_some_and(is_lent) =>
                    {
                        self.lend(&variable, receiver == Receiver::Mut)
                    }
                    _ => variable,
                }
            } else {
                let it = self.value(owner, value)?;
                let it = self.bind("own", &it);
                if receiver == Receiver::Mut {
                    written.push((owner.clone(), it.clone(), after.next()));
                }
                it
            };
            if matches!(owner, Type::Enum(i) if abi.api.enums[*i].plain()) {
                args.push(on);
            } else {
                callee = format!("{on}.{}", self.method(owner, function)?);
            }
        }
        for (n, param) in function.params.iter().enumerate() {
            let value = given.next().ok_or("too few arguments")?;
            let ty = &param.ty;
            if let Type::Closure(closure) = ty.base() {
                let calls = value["callback"].as_array().ok_or("not a callback")?;
                let (function, count) = self.callback(closure, calls)?;
                args.push(function);
                counts.push((count, calls.len()));
                continue;
            }
            if let Type::Enum(i) = ty
                && (abi.api.enums[*i].traits.eq || abi.api.enums[*i].traits.debug)
            {
                let it = self.value(ty, value)?;
                let it = self.bind("given", &it);
                self.equal(ty, &it, value)?;
            }
            args.push(match twin.as_ref().and_then(|it| it.params[n]) {
                Some(Lent::Object(_)) => {
                    let Type::Ref(m, _) = ty else {
                        return Err("a borrow of no object".into());
                    };
                    match self.named.get(&value.to_string()) {
                        Some(it) if it.borrow.is_some() => it.variable.clone(),
                        Some(it) => {
                            let it = it.variable.clone();
                            self.lend(&it, *m == Mutability::Mut)
                        }
                        None => {
                            let it = self.value(ty, value)?;
                            let it = self.bind("made", &it);
                            self.lend(&it, *m == Mutability::Mut)
                        }
                    }
                }
                Some(lent) => {
                    let view = view(ty, value)?;
                    if abi.api.call_view(function, n) && n % 2 == 0 {
                        view
                    } else {
                        let copy = self.bind("copy", &format!("{lib}::buf_copy({view})"));
                        let is_text = matches!(lent, Lent::Str);
                        let lend = if is_text { "str_as_ref" } else { "buf_as_ref" };
                        format!("{lib}::{lend}({copy})")
                    }
                }
                None => self.argument(ty, value, n, &mut written, after.by_ref())?,
            });
            self.moves(ty, value, &mut moved);
        }
        let backs = twin.map(|it| it.returns);
        let call_ = format!("{callee}({})", args.join(", "));
        self.answered(function, backs, &call_, &call["result"])?;
        for (count, wanted) in counts {
            self.check(format!("{count} == {wanted}"));
        }
        for (ty, it, value) in written {
            // The interpreter shows no other.
            if let Some(value) = value {
                self.same(&ty, &it, value)?;
            } else if !matches!(ty, Type::List(..)) {
                return Err(format!("nothing shows what is left of a {ty:?}").into());
            }
        }
        for it in moved {
            self.reset(&it);
        }
        Ok(())
    }

    /// An argument that isn't lent.
    fn argument<'v>(
        &mut self,
        ty: &Type,
        value: &'v Value,
        n: usize,
        written: &mut Vec<(Type, String, Option<&'v Value>)>,
        mut after: impl Iterator<Item = &'v Value>,
    ) -> Result<String> {
        if ty.written() {
            let it = self.value(ty.base(), value)?;
            let it = self.bind("out", &it);
            written.push((ty.base().clone(), it.clone(), after.next()));
            return Ok(it);
        }
        let known = self.named.get(&value.to_string());
        let known = known.map(|it| it.variable.clone());
        Ok(match (ty, known) {
            (Type::Ref(_, it), Some(known)) if matches!(**it, Type::Object(_)) => known,
            (Type::Object(i), Some(known)) if self.abi.api.objects[*i].copy => known,
            (Type::Option(it), known) if matches!(&**it, Type::Ref(_, it) if matches!(**it, Type::Object(_))) => {
                match known {
                    _ if value.is_null() => "nullptr".into(),
                    Some(known) => format!("&{known}"),
                    None => {
                        let it = self.value(it, value)?;
                        format!("&{}", self.bind("made", &it))
                    }
                }
            }
            // One that Rust copies, and one that it takes over.
            (Type::String | Type::Vec, _) if n % 2 == 1 || self.mode == Mode::Ref => {
                format!("{}::buf_copy({})", self.lib(), view(ty, value)?)
            }
            (Type::String | Type::Vec, _) => view(ty, value)?,
            (Type::Ref(_, it), _) if Abi::is_buf(it) => view(ty, value)?,
            _ => self.value(ty, value)?,
        })
    }

    /// A checked borrow of an object.
    fn lend(&self, variable: &str, is_mut: bool) -> String {
        let part = if is_mut { "as_mut" } else { "as_ref" };
        format!("{variable}.{part}()")
    }

    /// Notes each object that a parameter of this type moves out, which then has no name anymore.
    fn moves(&mut self, ty: &Type, value: &Value, moved: &mut Vec<String>) {
        match ty {
            Type::Object(i) if !self.abi.api.objects[*i].copy => {
                if let Some(it) = self.named.remove(&value.to_string()) {
                    moved.push(it.variable);
                }
            }
            Type::Option(inner) if !value.is_null() => self.moves(inner, value, moved),
            Type::List(_, inner) => {
                for it in value.as_array().into_iter().flatten() {
                    self.moves(inner, it, moved);
                }
            }
            _ => {}
        }
    }

    /// Makes the call, and compares its answer.
    fn answered(
        &mut self,
        function: &Function,
        backs: Option<Vec<Option<Back>>>,
        call: &str,
        value: &Value,
    ) -> Result<()> {
        if function.ok == Type::Unit && function.err.is_none() {
            self.line(format!("{call};"));
            return Ok(());
        }
        let got = self.bind("got", call);
        let (got, value) = match &function.err {
            None => (got, value),
            Some(err) => {
                let (is_ok, held) = result(value)?;
                self.check(format!("{got}.has_value() == {is_ok}"));
                if !is_ok {
                    return self.same(err, &format!("{got}.error()"), held);
                }
                (format!("(*{got})"), held)
            }
        };
        let back = |n: usize| backs.as_ref().and_then(|it| it.get(n).copied().flatten());
        let mut slots = Vec::new();
        match &function.ok {
            Type::Tuple(all) => {
                for (n, ty) in all.iter().enumerate() {
                    let value = value.get(n).ok_or("too few elements")?;
                    slots.push((ty, back(n), format!("std::get<{n}>({got})"), value));
                }
            }
            ty => slots.push((ty, back(0), got, value)),
        }
        for (ty, back, got, value) in slots {
            match back {
                Some(back) => self.same_borrow(ty, back, &got, value)?,
                None => self.same(ty, &got, value)?,
            }
        }
        Ok(())
    }

    /// Compares a checked borrow, by asking for a copy of what it leads to.
    fn same_borrow(&mut self, ty: &Type, back: Back, got: &str, value: &Value) -> Result<()> {
        let mut got = got.to_string();
        let mut inner = ty;
        if let Type::Option(it) = ty {
            self.check(format!("{got}.has_value() == {}", !value.is_null()));
            if value.is_null() {
                return Ok(());
            }
            got = format!("(*{got})");
            inner = it;
        }
        let Lent::Object(i) = back.lent else {
            let view = view(inner, value)?;
            self.check(format!("same({}::ref_bytes({got}), {view})", self.lib()));
            self.check(format!("{got}.size() == {got}.unchecked().size()"));
            return Ok(());
        };
        let known = self.named.get(&value.to_string());
        match (known.map(|it| it.variable.clone()), back.m) {
            (Some(known), Mutability::Not) => self.probe(i, &got, &known),
            // It is what another one holds.
            _ => {
                self.keep(&Type::Object(i), &got, value, None, Some(back.m));
                Ok(())
            }
        }
    }

    /// A C++ function that answers each call as the recorded callback did, and what counts them.
    fn callback(&mut self, closure: &Closure, calls: &[Value]) -> Result<(String, String)> {
        let count = self.bind("count", "size_t(0)");
        let mut body = String::new();
        for (n, call) in calls.iter().enumerate() {
            let all = call.as_array().ok_or("not a call of the callback")?;
            let (returned, given) = all.split_last().ok_or("no result")?;
            let block = self.block(|it| {
                for (n, (ty, value)) in closure.params.iter().zip(given).enumerate() {
                    it.same(ty, &format!("a{n}"), value)?;
                }
                let ty = match &closure.err {
                    Some(err) => &Type::Result(Box::new(closure.ok.clone()), Box::new(err.clone())),
                    None => &closure.ok,
                };
                let value = match ty {
                    Type::Unit => String::new(),
                    // Rust takes a buffer of its own, and copies one of C++'s.
                    ty if Abi::is_buf(ty) && it.mode == Mode::Ref => {
                        format!("{}::buf_copy({})", it.lib(), view(ty, returned)?)
                    }
                    ty => it.value(ty, returned)?,
                };
                it.line(format!("return {value};"));
                Ok(())
            })?;
            write!(body, "\tif (call == {n}) {{\n{block}\t}}\n")?;
        }
        let params: Vec<String> = (0..closure.params.len())
            .map(|n| format!("[[maybe_unused]] auto a{n}"))
            .collect();
        let name = self.fresh("callback");
        self.line(format!(
            "auto {name} = [&]({}) -> {} {{\n\tsize_t call = {count}++;\n{body}\tCHECK(!\"another call of the callback\");\n\tstd::abort();\n}};",
            params.join(", "),
            self.names.returns(closure)
        ));
        Ok((name, count))
    }

    /// Takes apart or drops all that still has a name.
    fn finish(&mut self) -> Result<()> {
        while let Some(key) = self.named.keys().min().cloned() {
            self.end(&key)?;
        }
        Ok(())
    }
}
