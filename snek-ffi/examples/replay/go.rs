//! The Go that replays the calls of one crate.

use crate::walk::{
    Answer, Language, Misuse, Part, Recorded, Refused, Reply, Result, Shape, Text, Walk,
};
use snek_ffi::abi::{Abi, Ty};
use snek_ffi::go::{Go as Names, constant, field, package, pascal, variant};
use snek_ffi::ir::{Access, Closure, Function, Type};
use std::fmt::Write;

struct Go<'a>(Names<'a>);

/// `answered` has the functions whose cases and answers the interpreter wrote in `cases.txt`.
pub fn program(abi: &Abi, calls: &[Recorded], answered: &[&Function]) -> Result<String> {
    let (lib, package) = (&abi.prefix, package(abi));
    let of = format!("{package}.");
    let names = Names { abi, package: &of };
    let blocks = Walk::new(abi.api, Go(names)).blocks(calls)?;
    let (mut functions, mut steps) = (String::new(), String::new());
    for (n, it) in blocks.iter().enumerate() {
        let lines: String = it.lines.iter().map(|it| format!("\t{it}\n")).collect();
        write!(
            functions,
            "{}func step_{package}_{n}() {{\n{lines}}}\n",
            it.globals
        )?;
        writeln!(steps, "\t\t{{\"{}\", step_{package}_{n}}},", it.at)?;
    }
    let mut cases = String::new();
    for it in answered {
        let (name, call) = (it.name(), names.name(it, None));
        writeln!(
            cases,
            "\tcases(t, \"{lib}\", \"{name}\", func(it []byte) uint64 {{ return must({call}({of}Bytes_View(it))) }})"
        )?;
    }
    let title = pascal(std::slice::from_ref(&package));
    Ok(format!(
        "// Written by snek-ffi/examples/replay.\n\npackage replay\n\nimport (\n\t\"testing\"\n\n\t\"replay/go/{package}\"\n)\n\n{functions}\n\
         func TestReplay{title}(t *testing.T) {{\n\treplay(t, []step{{\n{steps}\t}})\n{cases}}}\n"
    ))
}

fn quoted(bytes: &[u8]) -> String {
    let text: String = bytes.iter().map(|it| format!("\\x{it:02x}")).collect();
    format!("\"{text}\"")
}

impl Go<'_> {
    fn expression(&self, owner: Option<&Type>, function: &Function, args: &[String]) -> String {
        let name = self.0.name(function, owner);
        let is_built_in = self.0.is_built_in(function, owner);
        match (&function.access, args) {
            (Access::Eq, [one, other]) if is_built_in => format!("({one} == {other})"),
            (Access::Hash, [one]) if is_built_in => format!("hash({one})"),
            (_, [this, args @ ..]) if function.receiver.is_some() => {
                format!("{this}.{name}({})", args.join(", "))
            }
            (_, args) => format!("{name}({})", args.join(", ")),
        }
    }

    fn number(&self, ty: &Type, digits: &str) -> Result<String> {
        let go = self.0.gives(ty);
        Ok(match ty {
            Type::F32 | Type::MaybeNanF32 => format!("float32_of({digits})"),
            Type::F64 | Type::MaybeNanF64 => format!("float64_of({digits})"),
            Type::U128 | Type::I128 => {
                let it: u128 = match digits.starts_with('-') {
                    true => digits.parse::<i128>()?.cast_unsigned(),
                    false => digits.parse()?,
                };
                let (low, high) = (it as u64, (it >> 64) as u64);
                match ty {
                    Type::U128 => format!("{go}{{{low}, {high}}}"),
                    _ => format!("{go}{{{low}, {}}}", high.cast_signed()),
                }
            }
            _ => format!("{go}({digits})"),
        })
    }

    fn is_handle(&self, ty: &Type) -> bool {
        matches!(self.0.abi.ty(ty), Ty::Handle { .. })
    }
}

impl Language for Go<'_> {
    fn literal(&self, ty: &Type, shape: &Shape) -> Result<String> {
        let go = self.0.gives(ty);
        let api = self.0.abi.api;
        let value = |name: &str, it: &str| match it.is_empty() {
            true => String::new(),
            false => format!("{name}: {it}"),
        };
        // A `()` has no expression here.
        let all = |all: &[String]| {
            let all = all.iter().map(|it| match it.is_empty() {
                true => "struct{}{}",
                false => it.as_str(),
            });
            all.collect::<Vec<_>>().join(", ")
        };
        Ok(match shape {
            Shape::Bool(it) => it.to_string(),
            Shape::Number(it) => self.number(ty, it)?,
            Shape::None => format!("{go}{{}}"),
            Shape::Some(it) => format!("{go}{{Some: true, {}}}", value("Value", it)),
            Shape::Ok(it) => format!("{go}{{Ok: true, {}}}", value("Value", it)),
            Shape::Err(it) => format!("{go}{{{}}}", value("Error", it)),
            Shape::All(parts) => match ty {
                Type::Record(i) => {
                    let fields = api.records[*i].fields.iter().zip(parts);
                    let fields: Vec<String> = fields
                        .filter(|it| !it.1.is_empty())
                        .map(|(it, value)| format!("{}: {value}", field(it)))
                        .collect();
                    format!("{go}{{{}}}", fields.join(", "))
                }
                _ => format!("{go}{{{}}}", all(parts)),
            },
            Shape::Variant(n, parts) => {
                let Type::Enum(i) = ty else {
                    return Err("a variant of no enum".into());
                };
                let it = &api.enums[*i].variants[*n];
                let tag = constant(&go, it);
                match (api.enums[*i].is_bare(), parts.is_empty()) {
                    (true, _) => tag,
                    (_, true) => format!("{go}{{Tag: {tag}}}"),
                    _ => format!(
                        "{go}{{Tag: {tag}, {}: {}{{{}}}}}",
                        variant(it),
                        self.0.payload(it),
                        all(parts)
                    ),
                }
            }
        })
    }

    fn is(&self, ty: &Type, got: &str, shape: &Shape) -> Result<String> {
        Ok(match shape {
            Shape::Bool(it) => format!("{got} == {it}"),
            Shape::Number(it) => match ty {
                Type::F32 | Type::MaybeNanF32 => format!("bits_of_float32({got}) == {it}"),
                Type::F64 | Type::MaybeNanF64 => format!("bits_of_float64({got}) == {it}"),
                _ => format!("{got} == ({})", self.number(ty, it)?),
            },
            Shape::None => format!("!{got}.Some"),
            Shape::Some(_) => format!("{got}.Some"),
            Shape::Ok(_) => format!("{got}.Ok"),
            Shape::Err(_) => format!("!{got}.Ok"),
            Shape::Variant(n, _) => {
                let Type::Enum(i) = ty else {
                    return Err("a variant of no enum".into());
                };
                let it = &self.0.abi.api.enums[*i];
                let tag = if it.is_bare() { "" } else { ".Tag" };
                let wanted = constant(&self.0.gives(ty), &it.variants[*n]);
                format!("{got}{tag} == {wanted}")
            }
            Shape::All(_) => "true".into(),
        })
    }

    fn part(&self, ty: &Type, got: &str, part: Part) -> String {
        let api = self.0.abi.api;
        match (part, ty) {
            (Part::Some | Part::Ok, _) => format!("{got}.Value"),
            (Part::Err, _) => format!("{got}.Error"),
            (Part::At(n), Type::Array(..)) => format!("{got}[{n}]"),
            (Part::At(n), Type::Record(i)) => {
                format!("{got}.{}", field(&api.records[*i].fields[n]))
            }
            (Part::Of(at, n), Type::Enum(i)) => {
                let it = &api.enums[*i].variants[at];
                format!("{got}.{}.{}", variant(it), field(&it.fields[n]))
            }
            (Part::At(n) | Part::Of(_, n), _) => format!("{got}.V{n}"),
        }
    }

    fn check(&self, text: &mut Text, condition: &str) {
        text.line(format!("check({condition}, `{condition}`)"));
    }

    fn bind(&self, text: &mut Text, ty: &Type, value: &str, is_global: bool) -> String {
        if !is_global {
            let name = text.fresh("own");
            text.line(format!("{name} := {value}"));
            text.line(format!("_ = {name}"));
            return name;
        }
        let name = text.fresh(&format!("kept_{}", self.0.abi.prefix));
        text.globals += &format!("var {name} {}\n", self.0.gives(ty));
        text.line(format!("{name} = {value}"));
        name
    }

    fn is_none(&self, ty: &Type, got: &str, is: bool) -> String {
        match (self.is_handle(ty), is) {
            (true, true) => format!("{got} == nil"),
            (true, false) => format!("{got} != nil"),
            (false, true) => format!("!{got}.Some"),
            (false, false) => format!("{got}.Some"),
        }
    }

    fn none(&self, ty: &Type) -> String {
        match self.is_handle(ty) {
            true => "nil".into(),
            false => format!("{}{{}}", self.0.gives(ty)),
        }
    }

    fn wrapped(&self, ty: &Type, it: String) -> String {
        match self.is_handle(ty) {
            true => it,
            false => format!("{}{{true, {it}}}", self.0.gives(ty)),
        }
    }

    fn some(&self, ty: &Type, got: &str) -> String {
        match self.is_handle(ty) {
            true => got.into(),
            false => format!("{got}.Value"),
        }
    }

    fn lend(&self, _: usize, handle: &str) -> String {
        format!("must({handle}.AsRef())")
    }

    fn lend_mut(&self, _: usize, handle: &str) -> String {
        format!("must({handle}.AsMut())")
    }

    fn change_plain(&self, variable: &str) -> String {
        format!("(&{variable})")
    }

    fn free(&self, text: &mut Text, _: usize, handle: &str) {
        text.line(format!("{handle}.Free()"));
    }

    fn view(&self, _: &mut Text, object: usize, bytes: &[u8]) -> String {
        let (class, all) = (self.0.class(object), quoted(bytes));
        match self.0.abi.api.objects[object].form.is_bytes() {
            true => format!("{class}_View([]byte({all}))"),
            false => format!("{class}_View({all}).Value"),
        }
    }

    fn view_numbers(&self, _: &mut Text, object: usize, items: &[String]) -> String {
        let item = self.0.abi.api.objects[object].form.block();
        let item = item.map_or(String::new(), |it| self.0.gives(it));
        let class = self.0.class(object);
        format!("{class}_View([]{item}{{{}}})", items.join(", "))
    }

    fn view_mut(&self, text: &mut Text, object: usize, bytes: &[u8]) -> (String, String) {
        let name = text.fresh("bytes");
        let class = self.0.class(object);
        text.line(format!("{name} := []byte({})", quoted(bytes)));
        (
            format!("{class}_ViewMut({name})"),
            format!("{class}_View({name})"),
        )
    }

    fn is_bytes(&self, _: usize, got: &str, bytes: &[u8]) -> String {
        format!("is_bytes({got}, {})", quoted(bytes))
    }

    fn len(&self, got: &str) -> String {
        format!("{got}.Len()")
    }

    fn number(&self, _: usize, got: &str, at: usize) -> String {
        format!("number({got}, {at})")
    }

    fn call(
        &self,
        text: &mut Text,
        owner: Option<&Type>,
        function: &Function,
        args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>> {
        let made = self.expression(owner, function, &args);
        let made = match (self.0.returns(function), self.0.abi.sig(function, owner)) {
            (None, sig) => {
                match sig.has_status() {
                    true => self.check(text, &format!("{made} == nil")),
                    false => text.line(made),
                }
                return Ok(Vec::new());
            }
            (_, sig) if sig.has_status() => format!("must({made})"),
            _ => made,
        };
        let got = self.bind(text, &Type::Unit, &made, false);
        let oks = function.oks();
        let slots = |of: &str| -> Vec<String> {
            let all = oks.iter().enumerate().filter(|it| *it.1 != Type::Unit);
            all.map(|(n, _)| match oks.len() == 1 && !function.is_group() {
                true => of.to_string(),
                false => format!("{of}.V{n}"),
            })
            .collect()
        };
        Ok(match answer {
            Answer::Whole => slots(&got),
            Answer::Some | Answer::Ok => {
                let flag = if answer == Answer::Ok { "Ok" } else { "Some" };
                self.check(text, &format!("{got}.{flag}"));
                slots(&format!("{got}.Value"))
            }
            Answer::None => {
                self.check(text, &format!("!{got}.Some"));
                Vec::new()
            }
            Answer::Err => {
                self.check(text, &format!("!{got}.Ok"));
                let err = function.err.iter().filter(|it| **it != Type::Unit);
                err.map(|_| format!("{got}.Error")).collect()
            }
        })
    }

    fn refused(&self, text: &mut Text, it: &Refused) -> Result<()> {
        let why = match it.misuse {
            Misuse::Moved | Misuse::Freed => "ErrFreed",
            Misuse::Borrowed => "ErrBorrowed",
            Misuse::Outlived => "ErrOutlived",
            _ => return Err("Go can't write that".into()),
        };
        let why = format!("{}{why}", self.0.package);
        if it.misuse == Misuse::Freed {
            // Which does nothing.
            text.line(format!("{}.Free()", it.handle));
        }
        let mut wrong = it.handle.clone();
        let error = text.fresh("err");
        let is_lent = it.is_lent();
        if is_lent {
            wrong = text.fresh("lent");
            text.line(format!("{wrong}, {error} := {}.AsRef()", it.handle));
            text.line(format!("if {error} == nil {{"));
        } else {
            text.line(format!("var {error} error"));
        }
        let call = self.expression(it.owner, it.function, &it.with(&wrong));
        let slot = if self.0.returns(it.function).is_some() {
            "_, "
        } else {
            ""
        };
        text.line(format!("{slot}{error} = {call}"));
        if is_lent {
            text.line("}");
        }
        self.check(text, &format!("{error} == {why}"));
        Ok(())
    }

    fn callback(&self, _: &mut Text, _: &Closure, _: Vec<Reply>) -> Result<(String, String)> {
        Err("Go has no callbacks yet".into())
    }
}
