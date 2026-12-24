//! The C that replays the calls of one crate.

use crate::Error;
use serde_json::Value;
use snek_ffi::abi::{Abi, Back, Export, Lent, Ty};
use snek_ffi::header::decl;
use snek_ffi::ir::{Access, Closure, Field, Function, Int, Mutability, Receiver, Type, Variant};
use snek_ffi::name::member;
use std::collections::HashMap;
use std::fmt::Write;

type Result<T> = std::result::Result<T, Error>;

/// Which C form of each function a replay calls, if there is one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Plain,
    Ref,
    Homed,
}

/// A value that later calls name, in a C variable of its own.
struct Named {
    variable: String,
    ty: Type,
    /// What the interpreter showed of it, if that isn't just its name.
    shown: Option<Value>,
    /// Whether it is a checked borrow, which nothing frees, and not a handle.
    borrow: Option<Mutability>,
}

struct Writer<'a> {
    abi: &'a Abi<'a>,
    mode: Mode,
    /// The statements of the block that is written.
    lines: Vec<String>,
    /// Callbacks and variables that outlive a call.
    globals: String,
    named: HashMap<String, Named>,
    /// The handles that only the call at hand needs, each with its type.
    made: Vec<(usize, String)>,
    /// So that no two C names are the same.
    count: usize,
}

/// `answered` has the names of the files in `mir/` with an answer for each line of `cases.txt`.
pub fn program(abi: &Abi, calls: &[Value], answered: &[String]) -> Result<String> {
    let lib = &abi.prefix;
    let mut out = format!(
        "// Written by snek-ffi/examples/replay.\n#include \"{lib}.h\"\n#include \"test.h\"\n\n"
    );
    let mut modes = vec![(Mode::Plain, "plain"), (Mode::Ref, "ref")];
    if abi.api.unsent() {
        modes.push((Mode::Homed, "homed"));
    }
    for &(mode, name) in &modes {
        let mut writer = Writer {
            abi,
            mode,
            lines: Vec::new(),
            globals: String::new(),
            named: HashMap::new(),
            made: Vec::new(),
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
            writeln!(functions, "static void {name}_{line}(void) {{\n{block}}}")?;
            writeln!(body, "\tat = \"{}, {name}\";\n\t{name}_{line}();", about())?;
        }
        let rest = writer.block(Writer::finish)?;
        writeln!(
            functions,
            "{}static void {name}_rest(void) {{\n{rest}}}",
            writer.globals
        )?;
        writeln!(
            body,
            "\tat = \"what is left of {lib}, {name}\";\n\t{name}_rest();"
        )?;
        if mode == Mode::Plain {
            let frees = writer.block(Writer::frees)?;
            writeln!(functions, "static void frees(void) {{\n{frees}}}")?;
            writeln!(body, "\tat = \"what {lib} frees\";\n\tfrees();")?;
        }
        for (_, function) in abi.api.all() {
            let takes_bytes = matches!(&function.params[..], [it] if matches!(&it.ty, Type::Ref(_, it) if **it == Type::Slice));
            let is_answered = answered.iter().any(|it| it == function.name());
            let is_plain = function.receiver.is_none() && function.ok == Type::Int(Int::U64);
            if !(takes_bytes && is_answered && is_plain) || mode == Mode::Homed {
                continue;
            }
            let (form, export) = match mode {
                Mode::Ref => ("cases_ref", abi.twin(function, None).map(|it| it.export)),
                _ => ("cases", abi.export(function, None)),
            };
            let export = export.ok_or("it has no such form")?;
            writeln!(
                body,
                "\t{form}(folder, \"{}\", {});",
                function.name(),
                export.call.name
            )?;
        }
        writeln!(
            out,
            "{functions}static void replay_{name}(const char *folder) {{\n\t(void)folder;\n{body}}}\n"
        )?;
    }
    // Some answers depend on all calls before, so a process makes the calls of one mode only.
    let runs: String = (modes.iter())
        .map(|it| {
            format!(
                "\tif (strcmp(argv[1], \"{0}\") == 0) replay_{0}(argv[2]);\n",
                it.1
            )
        })
        .collect();
    writeln!(
        out,
        "int main(int argc, char **argv) {{\n\tCHECK(argc == 3);\n\tCHECK({lib}_contract() == {});\n\tCHECK({lib}_std_abi() == SNEK_STD_ABI);\n\tLIBRARY({lib});\n{runs}}}",
        abi.rt("contract").to_uppercase()
    )?;
    Ok(out)
}

pub(super) fn is_name(value: &Value) -> bool {
    let fields = value.as_object().filter(|it| it.len() == 1);
    fields.is_some_and(|it| it.contains_key("object"))
}

/// The number in a value, which is a string if a float couldn't hold it.
pub(super) fn number(value: &Value) -> Result<String> {
    match value {
        Value::Number(it) => Ok(it.to_string()),
        Value::String(it)
            if it
                .trim_start_matches('-')
                .chars()
                .all(|it| it.is_ascii_digit()) =>
        {
            Ok(it.clone())
        }
        _ => Err(format!("{value} isn't a number").into()),
    }
}

pub(super) fn hex(value: &Value) -> Result<Vec<u8>> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("{value} isn't bytes"))?;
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

fn int(int: Int, digits: &str) -> String {
    let ty = snek_ffi::header::c_int(int);
    match digits {
        "-9223372036854775808" => "INT64_MIN".into(),
        it if it.starts_with('-') => format!("({ty})INT64_C({it})"),
        it => format!("({ty})UINT64_C({it})"),
    }
}

/// The bytes that Rattle shows a `[u8]`, a `Vec<u8>` or a text as.
fn bytes(ty: &Type, value: &Value) -> Result<Vec<u8>> {
    match ty.base() {
        Type::Str | Type::String => Ok(value
            .as_str()
            .ok_or_else(|| format!("{value} isn't text"))?
            .as_bytes()
            .to_vec()),
        _ => hex(value),
    }
}

fn view(bytes: &[u8]) -> String {
    let text: String = bytes.iter().map(|it| format!("\\{it:03o}")).collect();
    format!("view(\"{text}\", {})", bytes.len())
}

/// The value of each field of a variant or a struct.
pub(super) fn parts<'v>(
    fields: &[snek_ffi::ir::Field],
    is_tuple: bool,
    value: &'v Value,
) -> Result<Vec<&'v Value>> {
    let wrong = || format!("{value} doesn't have the fields");
    if fields.is_empty() {
        return Ok(Vec::new());
    }
    if !is_tuple {
        return (fields.iter())
            .map(|it| value.get(&it.name).ok_or_else(|| wrong().into()))
            .collect();
    }
    if let [_] = fields {
        return Ok(vec![value]);
    }
    let all = value.as_array().filter(|it| it.len() == fields.len());
    Ok(all.ok_or_else(wrong)?.iter().collect())
}

/// A variant's name and fields, as Rattle shows it.
pub(super) fn variant<'t, 'v>(
    variants: &'t [Variant],
    value: &'v Value,
) -> Result<(usize, &'t Variant, Vec<&'v Value>)> {
    let (name, held) = match value {
        Value::String(name) => (name, &Value::Null),
        Value::Object(it) if it.len() == 1 => it.iter().next().ok_or("empty")?,
        _ => return Err(format!("{value} isn't a variant").into()),
    };
    let found = variants.iter().enumerate().find(|it| it.1.name == *name);
    let (n, found) = found.ok_or_else(|| format!("no variant {name}"))?;
    Ok((n, found, parts(&found.fields, found.tuple, held)?))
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
            Mode::Homed => "h",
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
    fn bind(&mut self, ty: &Ty, stem: &str, value: &str) -> String {
        let name = self.fresh(stem);
        self.line(format!("{} = {value};", decl(ty, &name)));
        name
    }

    // ---- C values of what the interpreter was given or gave

    /// A literal of a struct with these fields.
    fn literal(&self, ty: &Ty, fields: &[(&str, String)]) -> String {
        let fields: Vec<String> = fields
            .iter()
            .map(|(name, it)| format!(".{name} = {it}"))
            .collect();
        format!("({}){{{}}}", decl(ty, "").trim_end(), fields.join(", "))
    }

    /// A C expression of the value, which lives as long as the block and which nothing frees.
    fn value(&mut self, ty: &Type, value: &Value) -> Result<String> {
        if let (Type::Object(_) | Type::Record(_), Some(it)) =
            (ty, self.named.get(&value.to_string()))
        {
            return Ok(it.variable.clone());
        }
        let c = self.abi.ty(ty);
        Ok(match ty {
            Type::Unit => return Err("a `()` is no C value".into()),
            Type::Bool => value.as_bool().ok_or("not a bool")?.to_string(),
            Type::Int(it) => int(*it, &number(value)?),
            Type::U128 => {
                let it: u128 = number(value)?.parse()?;
                let (low, high) = (it & u128::from(u64::MAX), it >> 64);
                format!("(snek_u128){{UINT64_C({low}), UINT64_C({high})}}")
            }
            Type::I128 => {
                let it: i128 = number(value)?.parse()?;
                let it = it.cast_unsigned();
                format!(
                    "(snek_u128){{UINT64_C({}), UINT64_C({})}}",
                    it & u128::from(u64::MAX),
                    it >> 64
                )
            }
            Type::F32 => format!("float_of({}u)", number(value)?),
            Type::F64 => format!("double_of(UINT64_C({}))", number(value)?),
            Type::Str | Type::String | Type::Slice | Type::Vec => view(&bytes(ty, value)?),
            Type::Array(_) => {
                let all: Vec<String> = hex(value)?.iter().map(u8::to_string).collect();
                format!("({}){{{{{}}}}}", decl(&c, "").trim_end(), all.join(", "))
            }
            Type::List(_, item) => {
                let all = value.as_array().ok_or("not a list")?;
                let items: Vec<String> = all
                    .iter()
                    .map(|it| self.value(item, it))
                    .collect::<Result<_>>()?;
                let name = self.fresh("items");
                // C has no empty array, and a null pointer is `None`.
                let items_or = if items.is_empty() {
                    "0".into()
                } else {
                    items.join(", ")
                };
                let of = decl(&self.abi.ty(item), &format!("{name}[]"));
                self.line(format!("{of} = {{{items_or}}};"));
                self.literal(&c, &[("ptr", name), ("len", all.len().to_string())])
            }
            Type::Option(inner) => match (value, Abi::nullable(inner)) {
                (Value::Null, true) if matches!(c, Ty::Handle { .. }) => "NULL".into(),
                (Value::Null, true) => self.literal(&c, &[("ptr", "NULL".into())]),
                (Value::Null, false) => self.literal(&c, &[("some", "false".into())]),
                (it, true) => self.value(inner, it)?,
                (it, false) => {
                    let it = self.value(inner, it)?;
                    self.literal(&c, &[("some", "true".into()), ("value", it)])
                }
            },
            Type::Result(ok, err) => {
                let (is_ok, held) = result(value)?;
                let (name, ty) = if is_ok { ("value", ok) } else { ("error", err) };
                let mut fields = vec![("ok", is_ok.to_string())];
                if **ty != Type::Unit {
                    fields.push((name, self.value(ty, held)?));
                }
                self.literal(&c, &fields)
            }
            Type::Ref(_, inner) => self.value(inner, value)?,
            Type::Tuple(types) => {
                let all = value
                    .as_array()
                    .filter(|it| it.len() == types.len())
                    .ok_or("not a tuple")?;
                let mut fields = Vec::new();
                for (n, (ty, it)) in types.iter().zip(all).enumerate() {
                    fields.push((format!("_{n}"), self.value(ty, it)?));
                }
                let fields: Vec<_> = fields
                    .iter()
                    .map(|(name, it)| (name.as_str(), it.clone()))
                    .collect();
                self.literal(&c, &fields)
            }
            Type::Record(i) => {
                let it = &self.abi.api.records[*i];
                if it.opaque.is_some() {
                    return self.converted(ty, &it.methods, value);
                }
                let values = parts(&it.fields, it.tuple, value)?;
                let fields = self.fields(&it.fields, &values)?;
                self.literal(&c, &named(&fields))
            }
            Type::Enum(i) => {
                let it = &self.abi.api.enums[*i];
                let (_, found, values) = variant(&it.variants, value)?;
                let tag = self.abi.constant(*i, &found.name);
                if it.plain() {
                    return Ok(tag);
                }
                let mut all = vec![("tag", tag)];
                let own = member(&found.name);
                if !found.fields.is_empty() {
                    let fields = self.fields(&found.fields, &values)?;
                    let fields: Vec<String> = fields
                        .iter()
                        .map(|(name, it)| format!(".{name} = {it}"))
                        .collect();
                    all.push((&own, format!("{{{}}}", fields.join(", "))));
                }
                self.literal(&c, &all)
            }
            Type::Object(i) => {
                let it = &self.abi.api.objects[*i];
                if is_name(value) || it.variants.is_empty() {
                    return Err(format!("nothing is called {value} yet").into());
                }
                let of = |access: &Access, name: &str| match access {
                    Access::Make(Some(it)) => it == name,
                    Access::Make(None) => true,
                    _ => false,
                };
                let (_, found, values) = shown(it.variants.as_slice(), &it.methods, value)?;
                let make = it.methods.iter().find(|it| of(&it.access, &found.name));
                let make = make.ok_or("nothing makes it")?;
                let made = self.make(ty, make, &values)?;
                let made = self.bind(&c, "made", &made);
                self.made.push((*i, made.clone()));
                made
            }
            Type::Closure(_) => return Err("a callback is no value".into()),
        })
    }

    /// A call of what makes an object of its fields, or an opaque value of another type.
    fn make(&mut self, owner: &Type, make: &Function, values: &[&Value]) -> Result<String> {
        let export = self
            .abi
            .export(make, Some(owner))
            .ok_or("it has no plain form")?;
        let mut args = Vec::new();
        for (param, it) in make.params.iter().zip(values) {
            args.push(self.value(&param.ty, it)?);
        }
        if export.call.has_status() {
            args.push("&status".into());
        }
        Ok(format!("{}({})", export.call.name, args.join(", ")))
    }

    /// An opaque value, made of what it converts from.
    fn converted(&mut self, ty: &Type, methods: &[Function], value: &Value) -> Result<String> {
        for it in methods {
            let from = it.params.first().map(|it| it.ty.base());
            let is_like = matches!(
                (value, from),
                (Value::Number(_), Some(Type::Int(_))) | (Value::String(_), Some(Type::Slice))
            );
            if !is_like || !matches!(it.access, Access::From { fallible: true }) {
                continue;
            }
            let export = self
                .abi
                .export(it, Some(ty))
                .ok_or("it has no plain form")?;
            let from = self.value(&it.params[0].ty, value)?;
            let out = self.fresh("opaque");
            self.line(format!("{};", decl(&self.abi.ty(ty), &out)));
            let mut args = vec![from, format!("&{out}")];
            if let Some(err) = &it.err {
                let error = self.fresh("error");
                if *err != Type::Unit {
                    self.line(format!("{};", decl(&self.abi.ty(err), &error)));
                    args.push(format!("&{error}"));
                }
            }
            self.check(format!("{}({})", export.call.name, args.join(", ")));
            return Ok(out);
        }
        Err(format!("nothing makes an opaque value of {value}").into())
    }

    fn fields(
        &mut self,
        fields: &[snek_ffi::ir::Field],
        values: &[&Value],
    ) -> Result<Vec<(String, String)>> {
        let mut all = Vec::new();
        for (field, it) in fields.iter().zip(values) {
            let name = match field.name.parse::<usize>() {
                Ok(n) => format!("_{n}"),
                Err(_) => snek_ffi::name::escape(&field.name),
            };
            all.push((name, self.value(&field.ty, it)?));
        }
        Ok(all)
    }

    // ---- Comparisons

    /// Compares what C got with what the interpreter gave. Gives whether later calls now own all of it.
    fn same(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        match ty {
            Type::Unit => {}
            Type::Bool | Type::Int(_) => {
                let it = self.value(ty, value)?;
                self.check(format!("{got} == {it}"));
            }
            Type::F32 => self.check(format!("bits_of_float({got}) == {}u", number(value)?)),
            Type::F64 => self.check(format!(
                "bits_of_double({got}) == UINT64_C({})",
                number(value)?
            )),
            Type::U128 | Type::I128 => {
                let it = self.value(ty, value)?;
                let it = self.bind(&Ty::U128, "number", &it);
                self.check(format!("{got}.lo == {it}.lo && {got}.hi == {it}.hi"));
            }
            Type::Str | Type::String | Type::Slice | Type::Vec => {
                let it = view(&bytes(ty, value)?);
                self.check(format!("same({got}, {it})"));
            }
            Type::Array(_) => {
                let it = view(&hex(value)?);
                self.check(format!(
                    "same(view((const char *){got}.items, sizeof {got}.items), {it})"
                ));
            }
            Type::List(_, item) => {
                let all = value.as_array().ok_or("not a list")?;
                self.check(format!("{got}.ptr && {got}.len == {}", all.len()));
                for (n, it) in all.iter().enumerate() {
                    self.same(item, &format!("{got}.ptr[{n}]"), it)?;
                }
            }
            Type::Option(inner) => match (value, Abi::nullable(inner)) {
                (it, true) => {
                    let is_handle = matches!(self.abi.ty(inner), Ty::Handle { .. });
                    let pointer = if is_handle {
                        got.to_string()
                    } else {
                        format!("{got}.ptr")
                    };
                    if it.is_null() {
                        self.check(format!("!{pointer}"));
                    } else {
                        self.check(pointer);
                        self.same(inner, got, it)?;
                    }
                }
                (Value::Null, false) => self.check(format!("!{got}.some")),
                (it, false) => {
                    self.check(format!("{got}.some"));
                    self.same(inner, &format!("{got}.value"), it)?;
                }
            },
            Type::Result(ok, err) => {
                let (is_ok, held) = result(value)?;
                self.check(format!("{got}.ok == {is_ok}"));
                let (name, ty) = if is_ok { ("value", ok) } else { ("error", err) };
                self.same(ty, &format!("{got}.{name}"), held)?;
            }
            Type::Ref(_, inner) => self.same(inner, got, value)?,
            Type::Tuple(types) => {
                let all = value.as_array().ok_or("not a tuple")?;
                for (n, (ty, it)) in types.iter().zip(all).enumerate() {
                    self.same(ty, &format!("{got}._{n}"), it)?;
                }
            }
            Type::Record(_) if is_name(value) => {
                let (key, c) = (value.to_string(), self.abi.ty(ty));
                self.keep(key, ty, &c, got, None);
            }
            Type::Record(i) => {
                let it = &self.abi.api.records[*i];
                if it.opaque.is_some() {
                    let wanted = self.value(ty, value)?;
                    self.check(format!("memcmp(&{got}, &{wanted}, sizeof {wanted}) == 0"));
                    return Ok(());
                }
                let values = parts(&it.fields, it.tuple, value)?;
                for (field, value) in it.fields.iter().zip(values) {
                    self.same(&field.ty, &format!("{got}.{}", c_field(&field.name)), value)?;
                }
                self.equal(ty, got, value)?;
            }
            Type::Enum(i) => {
                let it = &self.abi.api.enums[*i];
                let (_, found, values) = variant(&it.variants, value)?;
                let tag = self.abi.constant(*i, &found.name);
                if it.plain() {
                    self.check(format!("{got} == {tag}"));
                } else {
                    self.check(format!("{got}.tag == {tag}"));
                    for (field, value) in found.fields.iter().zip(values) {
                        let inside =
                            format!("{got}.{}.{}", member(&found.name), c_field(&field.name));
                        self.same(&field.ty, &inside, value)?;
                    }
                }
                self.equal(ty, got, value)?;
            }
            Type::Object(i) => self.same_object(*i, got, value)?,
            Type::Closure(_) => return Err("a callback is no value".into()),
        }
        Ok(())
    }

    /// Has Rust compare the same two values, and write one down, as far as the type can.
    fn equal(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        let functions = self.abi.type_functions(ty);
        if let Some(eq) = functions.iter().find(|it| it.name.ends_with("_eq")) {
            let it = self.value(ty, value)?;
            let it = self.bind(&self.abi.ty(ty), "wanted", &it);
            self.check(format!("{}(&{got}, &{it})", eq.name));
        }
        if let Some(debug) = functions.iter().find(|it| it.name.ends_with("_debug")) {
            self.line(format!(
                "shows({}(&{got}), {}_buf_free);",
                debug.name, self.abi.prefix
            ));
        }
        Ok(())
    }

    /// Keeps a value for later calls, by what they call it.
    fn keep(&mut self, key: String, ty: &Type, c: &Ty, got: &str, shown: Option<Value>) {
        let variable = self.fresh("kept");
        let _ = writeln!(self.globals, "static {};", decl(c, &variable));
        self.line(format!("{variable} = {got};"));
        let ty = ty.clone();
        self.named.insert(
            key,
            Named {
                variable,
                ty,
                shown,
                borrow: None,
            },
        );
    }

    /// Compares an object with one of the same name, or gives it the name. It has the handle from then on.
    fn same_object(&mut self, i: usize, got: &str, value: &Value) -> Result<()> {
        let (ty, key) = (Type::Object(i), value.to_string());
        self.check(got.to_string());
        // A checked borrow of what had this name gives way.
        if let Some(known) = self.named.get(&key).filter(|it| it.borrow.is_none()) {
            let variable = known.variable.clone();
            self.probe(i, got, &variable)?;
            self.line(format!("{}_free((void *){got});", self.abi.object(i)));
            return Ok(());
        }
        let shown = (!is_name(value)).then(|| value.clone());
        // It can't be opened while others may still use it, such as by the name of the whole.
        let c = self.abi.ty(&ty);
        self.keep(key, &ty, &c, got, shown);
        Ok(())
    }

    /// Checks that all that two handles tell of their values is the same.
    fn probe(&mut self, i: usize, one: &str, other: &str) -> Result<()> {
        let ty = Type::Object(i);
        for it in &self.abi.api.objects[i].methods {
            let is_plain =
                it.receiver == Some(Receiver::Ref) && it.params.is_empty() && it.err.is_none();
            let (true, Some(export)) = (is_plain, self.abi.export(it, Some(&ty))) else {
                continue;
            };
            let name = &export.call.name;
            let (one, other) = (
                format!("{name}({one}, &status)"),
                format!("{name}({other}, &status)"),
            );
            if matches!(it.ok, Type::Int(_) | Type::Bool) {
                self.check(format!("{one} == {other}"));
            } else if Abi::is_buf(&it.ok) {
                self.line(format!(
                    "both({one}, {other}, {}_buf_free);",
                    self.abi.prefix
                ));
            }
        }
        Ok(())
    }

    /// Frees what a call returned by value, but for the objects in it, which have names by now. Of the `_ref` twins it frees
    /// each part on its own, as C may keep some of them.
    fn release(&mut self, ty: &Type, got: &str, value: &Value) -> Result<()> {
        let free = |name: String| format!("{name}_free");
        match ty.base() {
            Type::Str | Type::String | Type::Slice | Type::Vec => {
                self.line(format!("{}_buf_free({got});", self.abi.prefix));
            }
            Type::List(_, item) => {
                let mut objects = false;
                snek_ffi::ir::each(item, &mut |it| objects |= matches!(it, Type::Object(_)));
                if self.mode == Mode::Ref && !objects {
                    for (n, it) in value.as_array().into_iter().flatten().enumerate() {
                        self.release(item, &format!("{got}.ptr[{n}]"), it)?;
                    }
                }
                if objects || self.mode == Mode::Ref {
                    self.line(format!("{got}.len = 0;"));
                }
                self.line(format!("{}({got});", free(self.abi.list(item))));
            }
            Type::Option(_) if value.is_null() => {}
            Type::Option(inner) if Abi::nullable(inner) => self.release(inner, got, value)?,
            Type::Option(inner) => self.release(inner, &format!("{got}.value"), value)?,
            Type::Result(ok, err) => {
                let (is_ok, held) = result(value)?;
                match is_ok {
                    true => self.release(ok, &format!("{got}.value"), held)?,
                    false => self.release(err, &format!("{got}.error"), held)?,
                }
            }
            Type::Tuple(types) => {
                for (n, ty) in types.iter().enumerate() {
                    self.release(
                        ty,
                        &format!("{got}._{n}"),
                        value.get(n).unwrap_or(&Value::Null),
                    )?;
                }
            }
            Type::Record(i) if self.mode == Mode::Ref => {
                let it = &self.abi.api.records[*i];
                if it.opaque.is_none() {
                    for (it, value) in it.fields.iter().zip(parts(&it.fields, it.tuple, value)?) {
                        self.release(&it.ty, &format!("{got}.{}", c_field(&it.name)), value)?;
                    }
                }
            }
            Type::Enum(i) if self.mode == Mode::Ref => {
                let (_, found, values) = variant(&self.abi.api.enums[*i].variants, value)?;
                for (it, value) in found.fields.iter().zip(values) {
                    let inside = format!("{got}.{}.{}", member(&found.name), c_field(&it.name));
                    self.release(&it.ty, &inside, value)?;
                }
            }
            ty @ (Type::Record(_) | Type::Enum(_)) if self.abi.owns(ty) => {
                let functions = self.abi.type_functions(ty);
                let it = functions
                    .iter()
                    .find(|it| it.name.ends_with("_free"))
                    .ok_or("no free")?;
                // Of a list's items, C may only read any but those that it frees.
                self.line(format!(
                    "{}(({} *)&{got});",
                    it.name,
                    decl(&self.abi.ty(ty), "").trim_end()
                ));
            }
            _ => {}
        }
        Ok(())
    }

    /// A value of a type, with a buffer of Rust's in each place that has one, for C to free. Only Rust makes a list or a handle.
    fn owned(&self, ty: &Type) -> String {
        let abi = self.abi;
        let c = abi.ty(ty);
        let nothing = || format!("({}){{0}}", decl(&c, "").trim_end());
        match ty {
            Type::Record(i) if abi.api.records[*i].opaque.is_none() => {
                self.owned_fields(&abi.api.records[*i].fields, &decl(&c, ""))
            }
            ty if !abi.owns(ty) => nothing(),
            ty if Abi::is_buf(ty) => format!("{}_buf_copy(view(\"owned\", 5))", abi.prefix),
            Type::Option(inner) if Abi::nullable(inner) => self.owned(inner),
            Type::Option(inner) => {
                self.literal(&c, &[("some", "true".into()), ("value", self.owned(inner))])
            }
            Type::Tuple(types) => {
                let fields = types.iter().enumerate();
                let fields: Vec<_> = fields
                    .map(|(n, it)| (format!("_{n}"), self.owned(it)))
                    .collect();
                self.literal(&c, &named(&fields))
            }
            Type::Enum(i) => {
                let variants = &abi.api.enums[*i].variants;
                let owns = |it: &&Variant| it.fields.iter().any(|it| abi.owns(&it.ty));
                (variants.iter().find(owns)).map_or_else(nothing, |it| self.owned_variant(*i, it))
            }
            _ => nothing(),
        }
    }

    fn owned_fields(&self, fields: &[Field], name: &str) -> String {
        let fields: Vec<String> = (fields.iter())
            .map(|it| format!(".{} = {}", c_field(&it.name), self.owned(&it.ty)))
            .collect();
        format!("({}){{{}}}", name.trim_end(), fields.join(", "))
    }

    fn owned_variant(&self, i: usize, it: &Variant) -> String {
        let tag = self.abi.constant(i, &it.name);
        let mut fields = vec![("tag", tag)];
        let inside = member(&it.name);
        if !it.fields.is_empty() {
            let name = self.abi.payload(i, &it.name);
            fields.push((&inside, self.owned_fields(&it.fields, &name)));
        }
        self.literal(&self.abi.ty(&Type::Enum(i)), &fields)
    }

    /// Frees a value of each type that has a function for it, of an enum one for each variant. No recorded call returns most.
    fn frees(&mut self) -> Result<()> {
        let abi = self.abi;
        let records = (0..abi.api.records.len()).map(Type::Record);
        let enums = (0..abi.api.enums.len()).map(Type::Enum);
        for ty in records.chain(enums).filter(|it| abi.owns(it)) {
            let functions = abi.type_functions(&ty);
            let free = functions.iter().find(|it| it.name.ends_with("_free"));
            let free = free.ok_or("no free")?;
            let values = match &ty {
                Type::Enum(i) => (abi.api.enums[*i].variants.iter())
                    .map(|it| self.owned_variant(*i, it))
                    .collect(),
                ty => vec![self.owned(ty)],
            };
            for it in values {
                self.line(format!("{}(&{it});", free.name));
            }
        }
        let lists = format!("{}_vec_", abi.prefix);
        for free in abi.names().keys().filter(|it| it.starts_with(&lists)) {
            if let Some(list) = free.strip_suffix("_free") {
                self.line(format!("{free}(({list}){{0}});"));
            }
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
        let (owner, function) = found.ok_or_else(|| format!("C has no {name}"))?;
        self.line(format!("// {name}"));
        self.call(owner.as_ref(), function, call)
    }

    /// Frees what has a name.
    fn end(&mut self, key: &str) -> Result<()> {
        let it = self
            .named
            .remove(key)
            .ok_or_else(|| format!("nothing is called {key}"))?;
        let (Type::Object(i), None) = (&it.ty, it.borrow) else {
            return Ok(());
        };
        let variable = &it.variable;
        if let Some(shown) = &it.shown {
            return self.open(*i, variable, shown);
        }
        let functions = self.abi.type_functions(&it.ty);
        if let Some(clone) = functions.iter().find(|it| it.name.ends_with("_clone")) {
            let clone = format!("{}({variable}, &status)", clone.name);
            let clone = self.bind(&self.abi.ty(&it.ty), "clone", &clone);
            self.probe(*i, &clone, variable)?;
            self.line(format!("{}_free({clone});", self.abi.object(*i)));
        }
        if let Some(drop) = functions.iter().find(|it| it.name.ends_with("_drop")) {
            self.line(format!("{}({variable}, &status);", drop.name));
        }
        self.line(format!("{}_free({variable});", self.abi.object(*i)));
        Ok(())
    }

    /// Takes an object apart, and compares each field.
    fn open(&mut self, i: usize, variable: &str, shown_as: &Value) -> Result<()> {
        let (ty, it) = (Type::Object(i), &self.abi.api.objects[i]);
        for name in ["_eq", "_debug", "_clone"] {
            let functions = self.abi.type_functions(&ty);
            let Some(it) = functions.iter().find(|it| it.name.ends_with(name)) else {
                continue;
            };
            let call = &it.name;
            match name {
                "_eq" => self.check(format!("{call}({variable}, {variable}, &status)")),
                "_debug" => self.line(format!(
                    "shows({call}({variable}, &status), {}_buf_free);",
                    self.abi.prefix
                )),
                _ => self.line(format!(
                    "{}_free({call}({variable}, &status));",
                    self.abi.object(i)
                )),
            }
        }
        let (n, found, values) = shown(&it.variants, &it.methods, shown_as)?;
        if let Some(which) = it.methods.iter().find(|it| it.access == Access::Which) {
            for export in self.exports(which, &ty) {
                let own = self.receiver(which, &ty, &export, variable);
                self.check(format!("{}({own}, &status) == {n}", export.call.name));
            }
        }
        let take = it.methods.iter().find(|it| match &it.access {
            Access::Take(Some(it)) => *it == found.name,
            Access::Take(None) => true,
            _ => false,
        });
        if let Some(take) = take {
            let export = self
                .abi
                .export(take, Some(&ty))
                .ok_or("it has no plain form")?;
            let value = match (values.as_slice(), &take.access) {
                ([one], _) => (*one).clone(),
                (all, _) => Value::Array(all.iter().map(|it| (*it).clone()).collect()),
            };
            self.answered(take, &export, None, vec![variable.to_string()], &value)?;
        }
        let functions = self.abi.type_functions(&ty);
        if let Some(drop) = functions.iter().find(|it| it.name.ends_with("_drop")) {
            self.line(format!("{}({variable}, &status);", drop.name));
        }
        self.line(format!("{}_free({variable});", self.abi.object(i)));
        Ok(())
    }

    /// The plain form and the twin, as far as there are.
    fn exports(&self, function: &Function, owner: &Type) -> Vec<Export> {
        let twin = self.abi.twin(function, Some(owner)).map(|it| it.export);
        self.abi
            .export(function, Some(owner))
            .into_iter()
            .chain(twin)
            .collect()
    }

    /// How a method of an object takes a handle in this C form.
    fn receiver(
        &self,
        function: &Function,
        owner: &Type,
        export: &Export,
        variable: &str,
    ) -> String {
        let (Type::Object(i), Some((_, Ty::Ref(_)))) = (owner, export.call.params.first()) else {
            return variable.to_string();
        };
        self.lend(*i, function.receiver == Some(Receiver::Mut), variable)
    }

    /// A checked borrow of what a variable has, which may be one itself.
    fn lend(&self, i: usize, is_mut: bool, variable: &str) -> String {
        let borrow = self
            .named
            .values()
            .find(|it| it.variable == variable)
            .and_then(|it| it.borrow);
        match (borrow, is_mut) {
            (Some(Mutability::Mut), false) => format!("{variable}.shared"),
            (Some(_), _) => variable.to_string(),
            (None, true) => format!("{}_as_mut({variable})", self.abi.object(i)),
            (None, false) => format!("{}_as_ref({variable})", self.abi.object(i)),
        }
    }

    fn call(&mut self, owner: Option<&Type>, function: &Function, call: &Value) -> Result<()> {
        let abi = self.abi;
        let twin = abi.twin(function, owner);
        let plain = abi.export(function, owner);
        let mut names = call["args"]
            .as_array()
            .into_iter()
            .flatten()
            .map(Value::to_string);
        let is_borrow = names.any(|it| self.named.get(&it).is_some_and(|it| it.borrow.is_some()));
        let is_twin = self.mode != Mode::Plain || is_borrow;
        let (export, twin) = match (plain, twin) {
            (Some(plain), twin) if !is_twin || twin.is_none() => (plain, None),
            (_, Some(twin)) => (twin.export.clone(), Some(twin)),
            _ => return Err("it has no C form".into()),
        };
        let mut given = call["args"].as_array().ok_or("no args")?.iter();
        let mut after = call["after"].as_array().into_iter().flatten();
        let mut args = Vec::new();
        // What to compare and free once it returned.
        let mut written = Vec::new();
        let mut moved = Vec::new();
        let mut views = Vec::new();
        let mut counts = Vec::new();
        if let Some(receiver) = function.receiver {
            let owner = owner.ok_or("a method of nothing")?;
            let value = given.next().ok_or("no self")?;
            if let Type::Object(i) = owner {
                let variable = self.value(owner, value)?;
                args.push(self.receiver(function, owner, &export, &variable));
                if receiver == Receiver::Owned && !abi.api.objects[*i].copy {
                    self.named.remove(&value.to_string());
                    moved.push((*i, variable));
                }
            } else {
                let it = self.value(owner, value)?;
                let it = self.bind(&abi.ty(owner), "own", &it);
                args.push(format!("&{it}"));
                if receiver == Receiver::Mut {
                    written.push((owner.clone(), it, after.next()));
                }
            }
        }
        let mut outs = Vec::new();
        for (n, param) in function.params.iter().enumerate() {
            let value = given.next().ok_or("too few arguments")?;
            let ty = &param.ty;
            if let Type::Closure(closure) = ty.base() {
                let calls = value["callback"].as_array().ok_or("not a callback")?;
                let function = self.callback(closure, calls)?;
                let count = self.bind(&Ty::Int(Int::Usize), "count", "0");
                args.extend([function, format!("&{count}")]);
                counts.push((count, calls.len()));
                continue;
            }
            if let Type::Enum(i) = ty
                && (abi.api.enums[*i].traits.eq || abi.api.enums[*i].traits.debug)
            {
                let it = self.value(ty, value)?;
                let it = self.bind(&abi.ty(ty), "given", &it);
                self.equal(ty, &it, value)?;
            }
            // Borrows may name bytes of Rust's, or of C's own.
            let c = export
                .call
                .params
                .get(args.len())
                .ok_or("too few parameters")?
                .1
                .clone();
            let made = self.value(ty, value)?;
            args.push(match &c {
                Ty::BytesArg | Ty::StrArg if n % 2 == 0 => {
                    self.literal(&c, &[("is_view", "true".into()), ("view", made)])
                }
                Ty::BytesArg | Ty::StrArg | Ty::BytesRef | Ty::StrRef => {
                    let copy = format!("{}_buf_copy({made})", abi.prefix);
                    let copy = self.bind(&Ty::Buf, "copy", &copy);
                    let is_text = matches!(c, Ty::StrArg | Ty::StrRef);
                    let lend = if is_text { "str_as_ref" } else { "buf_as_ref" };
                    let lent = format!("{}_{lend}({copy})", abi.prefix);
                    views.push(copy);
                    match c {
                        Ty::BytesArg | Ty::StrArg => {
                            self.literal(&c, &[("is_view", "false".into()), ("loan", lent)])
                        }
                        _ => lent,
                    }
                }
                Ty::Ref(name) => {
                    let Type::Object(i) = ty.base() else {
                        return Err("a borrow of no object".into());
                    };
                    self.lend(*i, name.ends_with("_mut"), &made)
                }
                _ => made.clone(),
            });
            self.moves(ty, value, &mut moved);
            if ty.written() {
                let c = abi.ty(ty.base());
                let out = self.fresh("out");
                self.line(format!("{};", decl(&c, &out)));
                outs.push(format!("&{out}"));
                written.push((ty.base().clone(), out, after.next()));
            }
        }
        args.append(&mut outs);
        let twin = twin.map(|it| it.returns);
        // A value that isn't `Send` drops on its home, some time after it was freed here. Only such a function tells when.
        if self.mode == Mode::Homed
            && function.receiver.is_none()
            && function.params.is_empty()
            && export.call.ret != Ty::Void
            && !abi.has_handles(&function.ok)
        {
            self.line(format!("{}();", export.call.name));
            return Ok(());
        }
        self.answered(function, &export, twin, args, &call["result"])?;
        for (count, wanted) in counts {
            self.check(format!("{count} == {wanted}"));
        }
        for (ty, it, value) in written {
            match value {
                Some(value) => {
                    self.same(&ty, &it, value)?;
                    self.release(&ty, &it, value)?;
                }
                // The interpreter didn't show it.
                None => match &ty {
                    Type::List(_, item) => self.line(format!("{}_free({it});", abi.list(item))),
                    _ => return Err(format!("nothing shows what is left of a {ty:?}").into()),
                },
            }
        }
        moved.append(&mut self.made);
        for (i, variable) in moved {
            self.line(format!("{}_free({variable});", abi.object(i)));
        }
        for it in views {
            self.line(format!("{}_buf_free({it});", abi.prefix));
        }
        Ok(())
    }

    /// Notes each handle whose value a parameter of this type moves out, which then has no name anymore.
    fn moves(&mut self, ty: &Type, value: &Value, moved: &mut Vec<(usize, String)>) {
        match ty {
            Type::Object(i) if !self.abi.api.objects[*i].copy => {
                if let Some(it) = self.named.remove(&value.to_string()) {
                    moved.push((*i, it.variable));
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

    /// Makes the call with these arguments and those that it writes its answer through, and compares that.
    fn answered(
        &mut self,
        function: &Function,
        export: &Export,
        backs: Option<Vec<Option<Back>>>,
        mut args: Vec<String>,
        value: &Value,
    ) -> Result<()> {
        let abi = self.abi;
        let back = |n: usize| backs.as_ref().and_then(|it| it.get(n).copied().flatten());
        // Each slot of the answer, with what C reads it from.
        let mut slots = Vec::new();
        let mut out = |it: &mut Self, ty: &Type, back: Option<Back>| {
            let c = match back {
                Some(it) => abi.ref_ty(it.m, it.lent),
                None => abi.ty(ty),
            };
            let name = it.fresh("out");
            it.line(format!("{};", decl(&c, &name)));
            args.push(format!("&{name}"));
            slots.push((ty.clone(), back, name));
        };
        let is_whole = !matches!(function.ok, Type::Tuple(_)) && function.err.is_none();
        match &function.ok {
            Type::Tuple(all) => (all.iter().enumerate()).for_each(|(n, ty)| out(self, ty, back(n))),
            Type::Unit => {}
            ty if function.err.is_some() => out(self, ty, back(0)),
            _ => {}
        }
        let oks = slots.len();
        if let Some(err) = &function.err {
            // It is the last slot.
            if *err != Type::Unit {
                let name = self.fresh("error");
                self.line(format!("{};", decl(&abi.ty(err), &name)));
                args.push(format!("&{name}"));
                slots.push((err.clone(), None, name));
            }
        }
        if export.call.has_status() {
            args.push("&status".into());
        }
        let name = match self.mode == Mode::Homed && export.homed {
            true => export.call.homed().name,
            false => export.call.name.clone(),
        };
        let made = format!("{name}({})", args.join(", "));
        if let Some(err) = &function.err {
            let (is_ok, held) = result(value)?;
            self.check(format!("{made} == {is_ok}"));
            self.check("status == 0".into());
            if !is_ok {
                if let (true, Some((_, _, it))) = (*err != Type::Unit, slots.last()) {
                    let it = it.clone();
                    self.same(err, &it, held)?;
                    self.release(err, &it, held)?;
                }
                return Ok(());
            }
            slots.truncate(oks);
            return self.slots(function, &slots, held);
        }
        if is_whole && function.ok != Type::Unit {
            let back = back(0);
            let c = match back {
                Some(it) => abi.ref_ty(it.m, it.lent),
                None => abi.ty(&function.ok),
            };
            let got = self.bind(&c, "got", &made);
            slots.push((function.ok.clone(), back, got));
        } else {
            self.line(format!("{made};"));
        }
        self.check("status == 0".into());
        self.slots(function, &slots, value)
    }

    fn slots(
        &mut self,
        function: &Function,
        slots: &[(Type, Option<Back>, String)],
        value: &Value,
    ) -> Result<()> {
        let is_tuple = matches!(function.ok, Type::Tuple(_));
        for (n, (ty, back, got)) in slots.iter().enumerate() {
            let value = match is_tuple {
                true => value.get(n).ok_or("too few elements")?,
                false => value,
            };
            match back {
                Some(back) => self.same_borrow(ty, *back, got, value)?,
                None => {
                    self.same(ty, got, value)?;
                    self.release(ty, got, value)?;
                }
            }
        }
        Ok(())
    }

    /// Compares a checked borrow, by asking for a copy of what it leads to.
    fn same_borrow(&mut self, ty: &Type, back: Back, got: &str, value: &Value) -> Result<()> {
        let inner = match ty {
            Type::Option(inner) => inner,
            ty => ty,
        };
        let raw = match (back.lent, back.m) {
            (Lent::Bytes, Mutability::Not) => format!("{got}.raw"),
            (Lent::Str, _) => format!("{got}.bytes.raw"),
            (Lent::Bytes, Mutability::Mut) => format!("{got}.shared.raw"),
            (Lent::Object(_), Mutability::Not) => format!("{got}.raw"),
            (Lent::Object(_), Mutability::Mut) => format!("{got}.shared.raw"),
        };
        if value.is_null() {
            self.check(format!("!{raw}.ptr"));
            return Ok(());
        }
        self.check(format!("{raw}.ptr"));
        let Lent::Object(i) = back.lent else {
            let bytes = match (back.lent, back.m) {
                (Lent::Str, _) => format!("{got}.bytes"),
                (_, Mutability::Mut) => format!("{got}.shared"),
                _ => got.to_string(),
            };
            let copy = format!("{}_ref_bytes({bytes}, &status)", self.abi.prefix);
            let copy = self.bind(&Ty::Buf, "copy", &copy);
            self.same(inner, &copy, value)?;
            return self.release(inner, &copy, value);
        };
        let (key, owner) = (value.to_string(), Type::Object(i));
        let known = self.named.get(&key).map(|it| it.variable.clone());
        let (Some(known), Mutability::Not) = (known, back.m) else {
            // It is what another one holds.
            self.keep(
                key.clone(),
                &owner,
                &self.abi.ref_ty(back.m, back.lent),
                got,
                None,
            );
            if let Some(it) = self.named.get_mut(&key) {
                it.borrow = Some(back.m);
            }
            return Ok(());
        };
        for it in &self.abi.api.objects[i].methods {
            let is_plain = it.receiver == Some(Receiver::Ref) && it.params.is_empty();
            let (true, Type::Int(_) | Type::Bool | Type::Ref(..)) = (is_plain, &it.ok) else {
                continue;
            };
            let (Some(twin), Some(plain)) = (
                self.abi.twin(it, Some(&owner)),
                self.abi.export(it, Some(&owner)),
            ) else {
                continue;
            };
            let one = format!("{}({got}, &status)", twin.export.call.name);
            let other = format!("{}({known}, &status)", plain.call.name);
            if Abi::is_buf(&it.ok) {
                let prefix = &self.abi.prefix;
                self.line(format!(
                    "both({prefix}_ref_bytes({one}, &status), {other}, {prefix}_buf_free);"
                ));
            } else {
                self.check(format!("{one} == {other}"));
            }
        }
        Ok(())
    }

    /// A C function that answers each call as the recorded callback did. Its data counts them.
    fn callback(&mut self, closure: &Closure, calls: &[Value]) -> Result<String> {
        let name = self.fresh("callback");
        let abi = self.abi;
        let output = abi.closure_output(closure);
        let mut params = vec!["void *data".to_string()];
        for (n, ty) in closure.params.iter().enumerate() {
            params.push(decl(&abi.ty(ty), &format!("a{n}")));
        }
        let ret = match &output {
            Some(it) => {
                params.push(format!("{}_slot *slot", abi.output(it)));
                Ty::Void
            }
            None => abi.ty(&closure.ok),
        };
        let mut body = String::new();
        for (n, call) in calls.iter().enumerate() {
            let all = call.as_array().ok_or("not a call of the callback")?;
            let (result_value, given) = all.split_last().ok_or("no result")?;
            let block = self.block(|it| {
                for (n, (ty, value)) in closure.params.iter().zip(given).enumerate() {
                    it.same(ty, &format!("a{n}"), value)?;
                }
                let Some(output) = &output else {
                    if closure.ok == Type::Unit {
                        it.line("return;".into());
                        return Ok(());
                    }
                    let value = it.value(&closure.ok, result_value)?;
                    // Rust takes a buffer that it gets, so it has to be one of Rust's.
                    let value = match Abi::is_buf(&closure.ok) {
                        true => format!("{}_buf_copy({value})", abi.prefix),
                        false => value,
                    };
                    it.line(format!("return {value};"));
                    return Ok(());
                };
                let (sig, ty, value) = match (&output.err, abi.slot_fail(output)) {
                    (Some(err), Some(fail)) => match result(result_value)? {
                        (true, held) => (abi.slot_set(output), &output.ok, held),
                        (false, held) => (fail, err, held),
                    },
                    _ => (abi.slot_set(output), &output.ok, result_value),
                };
                let value = match ty {
                    Type::Unit => String::new(),
                    ty => format!(", {}", it.value(ty, value)?),
                };
                it.line(format!("{}(slot{value});", sig.name));
                it.line("return;".into());
                Ok(())
            })?;
            write!(body, "\tif (call == {n}) {{\n{block}\t}}\n")?;
        }
        writeln!(
            self.globals,
            "static {} {{\n\tsize_t call = (*(size_t *)data)++;\n{body}\tCHECK(!\"another call of the callback\");\n\tabort();\n}}",
            decl(&ret, &format!("{name}({})", params.join(", ")))
        )?;
        Ok(name)
    }

    /// Takes apart or frees all that still has a name, and has Rust drop what waits for this thread.
    fn finish(&mut self) -> Result<()> {
        while let Some(key) = self.named.keys().min().cloned() {
            self.end(&key)?;
        }
        self.check("status == 0".into());
        Ok(())
    }
}

/// The name of a field in C.
fn c_field(name: &str) -> String {
    match name.parse::<usize>() {
        Ok(n) => format!("_{n}"),
        Err(_) => snek_ffi::name::escape(name),
    }
}

fn named(fields: &[(String, String)]) -> Vec<(&str, String)> {
    fields
        .iter()
        .map(|(name, it)| (name.as_str(), it.clone()))
        .collect()
}

/// The variant and fields that an object was shown as: of a struct, it has the only one.
fn shown<'t, 'v>(
    variants: &'t [Variant],
    methods: &[Function],
    value: &'v Value,
) -> Result<(usize, &'t Variant, Vec<&'v Value>)> {
    let is_struct = methods.iter().any(|it| it.access == Access::Make(None));
    match variants {
        [one] if is_struct => Ok((0, one, parts(&one.fields, one.tuple, value)?)),
        all => variant(all, value),
    }
}

/// Whether a `Result` is `Ok`, and what is in it.
pub(super) fn result(value: &Value) -> Result<(bool, &Value)> {
    match (value.get("Ok"), value.get("Err")) {
        (Some(ok), None) => Ok((true, ok)),
        (None, Some(err)) => Ok((false, err)),
        _ => Err(format!("{value} isn't a Result").into()),
    }
}
