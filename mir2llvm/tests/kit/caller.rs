//! Writes a C program that makes again the calls which Rattle's interpreter recorded, and compares what each gives.
//!
//! The declarations come from the crate's interface, as a person would write them for C. `rattle/record` says what a line has.

use mir2llvm::Binding;
use rattle_ir::interface::{Field, Interface, OPTION, SLICE, Shape, Type};
use rattle_ir::syntax::Format;
use serde_json::Value;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// A type of a signature or a field, and how C has it.
enum Ty<'t> {
    Number(&'static str),
    Float(&'static str),
    Slice(Box<Ty<'t>>),
    Optional(Box<Ty<'t>>),
    Struct(&'t str, &'t Shape),
    Enum(&'t str, &'t Shape),
}

struct Caller<'t> {
    interface: &'t Interface,
    /// The types that C has by now, and their declarations.
    known: Vec<&'t str>,
    types: String,
}

impl<'t> Caller<'t> {
    fn ty(&mut self, ty: &Type) -> Result<Ty<'t>> {
        let number = |it| Ok(Ty::Number(it));
        let path = match ty {
            Type::Scalar(it) => return self.scalar(it),
            Type::Float(Format::F32) => return Ok(Ty::Float("float")),
            Type::Float(Format::F64) => return Ok(Ty::Float("double")),
            // What it leads to is only C's.
            Type::Pointer {
                is_mutable: true, ..
            } => return number("void *"),
            Type::Pointer { .. } => return number("const void *"),
            // All that MIR has of a private one.
            Type::Other(it) if it == "a raw pointer" => return number("const void *"),
            Type::Named {
                arguments, path, ..
            } => match (path.as_str(), &arguments[..]) {
                (SLICE, [it]) => return Ok(Ty::Slice(Box::new(self.ty(it)?))),
                (OPTION, [Type::Reference { target, .. }]) => {
                    return Ok(Ty::Optional(Box::new(self.ty(target)?)));
                }
                _ => path,
            },
            _ => return Err(format!("the test has no type of C's for {ty}")),
        };
        let mut all = self.interface.types.iter();
        let (path, shape) = all
            .find(|it| it.0 == path)
            .ok_or(format!("the test has no type of C's for {ty}"))?;
        let name = path.rsplit("::").next().unwrap_or(path);
        if !self.known.contains(&name) {
            let mut own = String::new();
            match &shape.variants {
                Some(variants) => {
                    let number = self.scalar(&shape.reprs.join(" "))?;
                    let names = variants.iter().map(|it| format!("{name}_{}", it.name));
                    let _ = writeln!(
                        own,
                        "typedef enum : {} {{ {} }} {name};",
                        number.name(),
                        names.collect::<Vec<_>>().join(", ")
                    );
                }
                None => {
                    own += "typedef struct {\n";
                    let is_there = |it: &&Field| it.ty.path() != Some("core::marker::PhantomData");
                    for it in shape.fields.iter().filter(is_there) {
                        let _ = writeln!(own, "  {} {};", self.ty(&it.ty)?.name(), it.name);
                    }
                    let _ = writeln!(own, "}} {name};");
                }
            }
            // Those of its fields came first.
            self.types += &own;
            self.known.push(name);
        }
        Ok(match shape.variants {
            Some(_) => Ty::Enum(name, shape),
            None => Ty::Struct(name, shape),
        })
    }

    fn scalar(&self, name: &str) -> Result<Ty<'t>> {
        Ok(Ty::Number(match name {
            "bool" => "bool",
            "u8" => "uint8_t",
            "i8" => "int8_t",
            "u16" => "uint16_t",
            "i16" => "int16_t",
            "u32" => "uint32_t",
            "i32" => "int32_t",
            "u64" => "uint64_t",
            "i64" => "int64_t",
            "usize" => "uintptr_t",
            _ => return Err(format!("the test has no type of C's for {name}")),
        }))
    }

    /// The value as C writes it.
    fn literal(&mut self, ty: &Ty<'t>, value: &Value) -> Result<String> {
        Ok(match (ty, value) {
            (Ty::Number(name), _) => format!("({name}){}", digits(value)?),
            (Ty::Float(name), _) => format!("{name}_of({})", digits(value)?),
            (Ty::Optional(_), Value::Null) => "NULL".into(),
            (Ty::Optional(inner), _) => {
                format!("&({}){{{}}}", inner.name(), self.literal(inner, value)?)
            }
            (Ty::Slice(inner), Value::Array(items)) => {
                let items: Result<Vec<_>> =
                    items.iter().map(|it| self.literal(inner, it)).collect();
                let items = items?;
                match items.len() {
                    0 => "NULL, 0".into(),
                    len => format!("({}[]){{{}}}, {len}", inner.name(), items.join(", ")),
                }
            }
            (Ty::Struct(name, _), Value::Object(it)) if it.contains_key("callback") => {
                format!("({name}){{.function = (const void *)counted, .context = &calls}}")
            }
            (Ty::Struct(name, shape), Value::Object(own)) => {
                let mut fields = Vec::new();
                for it in &shape.fields {
                    let ty = self.ty(&it.ty)?;
                    let value = own
                        .get(&it.name)
                        .ok_or(format!("no {} in {value}", it.name))?;
                    fields.push(format!(".{} = {}", it.name, self.literal(&ty, value)?));
                }
                format!("({name}){{{}}}", fields.join(", "))
            }
            (Ty::Enum(name, _), Value::String(it)) => format!("{name}_{it}"),
            _ => return Err(format!("the test has no rule for {value}")),
        })
    }

    /// Adds a condition for each number that the value has.
    fn compare(
        &mut self,
        ty: &Ty<'t>,
        place: &str,
        value: &Value,
        into: &mut Vec<String>,
    ) -> Result<()> {
        match (ty, value) {
            (Ty::Float(name), _) => {
                into.push(format!("bits_of_{name}({place}) == {}", digits(value)?))
            }
            (Ty::Struct(_, shape), Value::Object(own)) => {
                for it in &shape.fields {
                    let ty = self.ty(&it.ty)?;
                    let value = own
                        .get(&it.name)
                        .ok_or(format!("no {} in {value}", it.name))?;
                    self.compare(&ty, &format!("{place}.{}", it.name), value, into)?;
                }
            }
            _ => into.push(format!("{place} == {}", self.literal(ty, value)?)),
        }
        Ok(())
    }
}

impl Ty<'_> {
    fn name(&self) -> String {
        match self {
            Ty::Number(it) | Ty::Float(it) => it.to_string(),
            Ty::Slice(it) => format!("const {} *, uintptr_t", it.name()),
            Ty::Optional(it) => format!("const {} *", it.name()),
            Ty::Struct(it, _) | Ty::Enum(it, _) => it.to_string(),
        }
    }
}

/// A number as C writes it. It is a string if it has 64 bits.
fn digits(value: &Value) -> Result<String> {
    match value {
        Value::Bool(it) => Ok(it.to_string()),
        Value::Number(it) if it.is_u64() => Ok(format!("{it}u")),
        Value::Number(it) => Ok(it.to_string()),
        Value::String(it) if !it.is_empty() && it.bytes().all(|it| it.is_ascii_digit()) => {
            Ok(format!("{it}u"))
        }
        _ => Err(format!("{value} isn't a number")),
    }
}

/// How many calls the callbacks among these values got.
fn callbacks(values: &[Value]) -> usize {
    let all = values
        .iter()
        .filter_map(|it| it.get("callback")?.as_array());
    all.map(Vec::len).sum()
}

/// The program for these lines, and how many calls it makes. It ends with 3 if any gives something else.
pub fn program(interface: &Interface, binding: &Binding, calls: &str) -> Result<(String, usize)> {
    let mut caller = Caller {
        interface,
        known: Vec::new(),
        types: String::new(),
    };
    let (mut declared, mut main) = (String::new(), String::new());
    for (path, symbol) in &binding.exports {
        let own = &interface.functions[path];
        let mut parameters = Vec::new();
        for it in &own.parameters {
            parameters.push(caller.ty(&it.ty)?.name());
        }
        let result = match &own.result {
            Type::Unit => "void".into(),
            it => caller.ty(it)?.name(),
        };
        let _ = writeln!(declared, "{result} {symbol}({});", parameters.join(", "));
    }
    let mut count = 0;
    for line in calls.lines() {
        count += 1;
        let call: Value = serde_json::from_str(line).map_err(|it| it.to_string())?;
        let name = call["call"].as_str().ok_or("a line without a call")?;
        let mut all = binding.exports.iter();
        let (path, symbol) = all
            .find(|it| it.0.rsplit("::").next() == Some(name))
            .ok_or(format!("C can't call {name}"))?;
        let own = &interface.functions[path];
        let values = call["args"].as_array().ok_or("a call without arguments")?;
        let mut given = Vec::new();
        for (it, value) in own.parameters.iter().zip(values) {
            let ty = caller.ty(&it.ty)?;
            given.push(caller.literal(&ty, value)?);
        }
        let mut conditions = vec![format!("calls == {}", callbacks(values))];
        let given = given.join(", ");
        let _ = writeln!(main, "  {{\n    calls = 0;");
        match &own.result {
            Type::Unit => {
                let _ = writeln!(main, "    {symbol}({given});");
            }
            it => {
                let ty = caller.ty(it)?;
                let _ = writeln!(main, "    {} result = {symbol}({given});", ty.name());
                caller.compare(&ty, "result", &call["result"], &mut conditions)?;
            }
        }
        for it in conditions {
            let _ = writeln!(
                main,
                "    check({it}, \"line {count} of calls.txt: {it} doesn't hold\");"
            );
        }
        main += "  }\n";
    }
    let types = &caller.types;
    let text = format!(
        "#include <stdbool.h>\n#include <stddef.h>\n#include <stdint.h>\n\nint puts(const char *text);\n\
         {types}\n{declared}
static float float_of(uint32_t bits) {{ float it; __builtin_memcpy(&it, &bits, sizeof it); return it; }}
static double double_of(uint64_t bits) {{ double it; __builtin_memcpy(&it, &bits, sizeof it); return it; }}
static uint32_t bits_of_float(float it) {{ uint32_t bits; __builtin_memcpy(&bits, &it, sizeof it); return bits; }}
static uint64_t bits_of_double(double it) {{ uint64_t bits; __builtin_memcpy(&bits, &it, sizeof it); return bits; }}

static int calls;
static void counted(void *context) {{ ++*(int *)context; }}

static int failures;
static void check(bool is_so, const char *what) {{
  if (!is_so) failures += 1, puts(what);
}}

int main(void) {{
{main}  // One that nobody uses is no mistake.
  (void)float_of, (void)double_of, (void)bits_of_float, (void)bits_of_double, (void)counted;
  return failures == 0 ? 0 : 3;
}}
"
    );
    Ok((text, count))
}
