//! The Python that replays the calls of one crate. mypy checks it against the stub too.

use crate::walk::{
    Answer, Language, Misuse, Part, Recorded, Refused, Reply, Result, Shape, Text, Walk,
};
use snek_ffi::ir::{Access, Api, Closure, Function, Type};
use snek_ffi::python::{Python as Names, member, parameter};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write;

struct Python<'a> {
    names: Names<'a>,
    /// Whether each argument is by its name, or by its place.
    is_named: bool,
    /// The paths of the functions that have been called.
    called: &'a RefCell<BTreeSet<String>>,
}

/// `api` has the functions that Python's plain values have too. `answered` has the functions whose cases and
/// answers the interpreter wrote in `cases.txt`.
pub fn program(
    library: &str,
    api: &Api,
    left_out: &[&str],
    calls: &[Recorded],
    answered: &[&Function],
    is_named: bool,
) -> Result<String> {
    let names = Names { api, package: "m." };
    let called = RefCell::default();
    let python = Python {
        names,
        is_named,
        called: &called,
    };
    let blocks = Walk::new(api, python).blocks(calls)?;
    let (mut functions, mut steps) = (String::new(), String::new());
    for (n, it) in blocks.iter().enumerate() {
        let lines: String = it.lines.iter().map(|it| format!("    {it}\n")).collect();
        write!(
            functions,
            "{}\ndef step{n}() -> None:\n    pass\n{lines}\n",
            it.globals
        )?;
        writeln!(steps, "    ({:?}, step{n}),", it.at)?;
    }
    let mut cases = String::new();
    for it in answered {
        let (name, call) = (it.name(), names.name(it, None));
        called.borrow_mut().insert(it.path.join("::"));
        writeln!(
            cases,
            "    ({name:?}, lambda it: {call}(m.Bytes.view(it))),"
        )?;
    }
    let called = called.take();
    let all = api.all().map(|(_, it)| it.path.join("::"));
    let uncalled: String = all
        .filter(|it| !called.contains(it) && !left_out.contains(&&**it))
        .map(|it| format!("    {it:?},\n"))
        .collect();
    Ok(format!(
        "# Written by snek-ffi/examples/replay.\nimport {library} as m\nfrom replay import *\n\n{functions}\n\
         replay(m, [\n{steps}], [\n{cases}], [\n{uncalled}])\n"
    ))
}

/// A text as Python writes it, which `{:?}` does for all but what isn't ASCII.
fn quoted(text: &str) -> String {
    let inside: String = text
        .chars()
        .map(|it| match it {
            '"' | '\\' => format!("\\{it}"),
            ' '..='~' => it.to_string(),
            it => format!("\\U{:08x}", u32::from(it)),
        })
        .collect();
    format!("\"{inside}\"")
}

fn hexadecimal(bytes: &[u8]) -> String {
    let text: String = bytes.iter().map(|it| format!("{it:02x}")).collect();
    format!("bytes.fromhex(\"{text}\")")
}

impl Python<'_> {
    fn expression(&self, owner: Option<&Type>, function: &Function, args: &[String]) -> String {
        self.called.borrow_mut().insert(function.path.join("::"));
        let name = self.names.name(function, owner);
        let class = owner.map_or(String::new(), |it| self.names.class(it) + ".");
        let named = |args: &[String]| {
            let all = function.params.iter().zip(args);
            let all: Vec<String> = all
                .map(|(it, arg)| match self.is_named {
                    true => format!("{}={arg}", parameter(&it.name)),
                    false => arg.clone(),
                })
                .collect();
            all.join(", ")
        };
        match (&function.access, args) {
            (Access::Eq, [one, other]) => format!("({one} == {other})"),
            (Access::Hash, [one]) => format!("hash({one})"),
            (Access::Debug, [one]) => format!("m.String.view(repr({one})).clone()"),
            (_, [this, args @ ..]) if function.receiver.is_some() => {
                format!("{this}.{name}({})", named(args))
            }
            (_, args) => format!("{class}{name}({})", named(args)),
        }
    }

    fn methods(&self, ty: &Type) -> &[Function] {
        match ty {
            Type::Record(i) => &self.names.api.records[*i].methods,
            Type::Enum(i) => &self.names.api.enums[*i].methods,
            Type::Object(i) => &self.names.api.objects[*i].methods,
            _ => &[],
        }
    }

    /// The name of a plain value's method, which is called then.
    fn part_of(&self, ty: &Type, access: &Access) -> String {
        let method = self.methods(ty).iter().find(|it| it.access == *access);
        method.map_or(String::new(), |it| {
            self.called.borrow_mut().insert(it.path.join("::"));
            self.names.name(it, Some(ty))
        })
    }
}

impl Language for Python<'_> {
    fn literal(&self, ty: &Type, shape: &Shape) -> Result<String> {
        let make = |variant: Option<String>, all: &[String]| {
            let name = self.part_of(ty, &Access::Make(variant));
            format!("{}.{name}({})", self.names.class(ty), all.join(", "))
        };
        Ok(match (shape, ty) {
            (Shape::Bool(true), _) => "True".into(),
            (Shape::Bool(false), _) => "False".into(),
            (Shape::Number(it), Type::F32 | Type::MaybeNanF32) => format!("float32_of({it})"),
            (Shape::Number(it), Type::F64 | Type::MaybeNanF64) => format!("float64_of({it})"),
            (Shape::Number(it), _) => it.clone(),
            (Shape::None, _) => "None".into(),
            (Shape::Some(it), _) => it.clone(),
            (Shape::All(all), Type::Record(_)) => make(None, all),
            (Shape::All(all), _) => {
                let all = all.iter().map(|it| match it.is_empty() {
                    true => "None, ".into(),
                    false => format!("{it}, "),
                });
                format!("({})", all.collect::<String>())
            }
            (Shape::Variant(n, all), Type::Enum(i)) => {
                let it = &self.names.api.enums[*i];
                match it.is_bare() {
                    true => format!("{}.{}", self.names.class(ty), member(&it.variants[*n])),
                    false => make(Some(it.variants[*n].name.clone()), all),
                }
            }
            _ => return Err(format!("Python has no {ty:?}").into()),
        })
    }

    fn is(&self, ty: &Type, got: &str, shape: &Shape) -> Result<String> {
        Ok(match (shape, ty) {
            (Shape::Bool(_), _) => format!("{got} is {}", self.literal(ty, shape)?),
            (Shape::Number(it), Type::F32 | Type::MaybeNanF32) => {
                format!("bits_of_float32({got}) == {it}")
            }
            (Shape::Number(it), Type::F64 | Type::MaybeNanF64) => {
                format!("bits_of_float64({got}) == {it}")
            }
            (Shape::Number(it), _) => format!("is_number({got}, {it})"),
            (Shape::None, _) => format!("{got} is None"),
            (Shape::Some(_), _) => format!("{got} is not None"),
            (Shape::Variant(n, _), Type::Enum(i)) => {
                let it = &self.names.api.enums[*i];
                let name = member(&it.variants[*n]);
                match it.is_bare() {
                    true => format!("{got} is {}.{name}", self.names.class(ty)),
                    false => {
                        let which = self.part_of(ty, &Access::Which);
                        format!("{got}.{which}() is {}_Kind.{name}", self.names.class(ty))
                    }
                }
            }
            (Shape::All(_), _) => "True".into(),
            _ => return Err(format!("Python has no {ty:?}").into()),
        })
    }

    fn part(&self, ty: &Type, got: &str, part: Part) -> String {
        match (part, ty) {
            (Part::At(n), Type::Record(_)) => {
                format!("{got}.{}()", self.part_of(ty, &Access::Get(None, n)))
            }
            (Part::Of(at, n), Type::Enum(i)) => {
                let it = &self.names.api.enums[*i].variants[at];
                let get = self.part_of(ty, &Access::Get(Some(it.name.clone()), n));
                match it.fields[n].ty {
                    // `None` either way.
                    Type::Option(_) => format!("{got}.{get}()"),
                    _ => format!("some({got}.{get}())"),
                }
            }
            (Part::At(n) | Part::Of(_, n), _) => format!("{got}[{n}]"),
            _ => format!("some({got})"),
        }
    }

    fn check(&self, text: &mut Text, condition: &str) {
        text.line(format!("assert {condition}"));
    }

    fn bind(&self, text: &mut Text, ty: &Type, value: &str, is_global: bool) -> String {
        if !is_global {
            let name = text.fresh("own");
            text.line(format!("{name} = {value}"));
            return name;
        }
        let name = text.fresh("kept");
        text.globals += &format!("{name}: {}\n", self.names.annotation(ty));
        text.line(format!("global {name}"));
        text.line(format!("{name} = {value}"));
        name
    }

    fn is_none(&self, _: &Type, got: &str, is: bool) -> String {
        format!("{got} is {}", if is { "None" } else { "not None" })
    }

    fn none(&self, _: &Type) -> String {
        "None".into()
    }

    fn some(&self, _: &Type, got: &str) -> String {
        format!("some({got})")
    }

    fn lend(&self, _: usize, handle: &str) -> String {
        handle.into()
    }

    fn lend_mut(&self, _: usize, handle: &str) -> String {
        format!("{handle}.as_mut()")
    }

    fn change_plain(&self, variable: &str) -> String {
        variable.into()
    }

    fn free(&self, text: &mut Text, _: usize, handle: &str) {
        text.line(format!("{handle}.free()"));
    }

    fn view(&self, _: &mut Text, object: usize, bytes: &[u8]) -> String {
        let class = self.names.class(&Type::Object(object));
        match std::str::from_utf8(bytes) {
            Ok(it) if !self.names.api.objects[object].form.is_bytes() => {
                format!("{class}.view({})", quoted(it))
            }
            _ => format!("{class}.view({})", hexadecimal(bytes)),
        }
    }

    fn view_numbers(&self, _: &mut Text, object: usize, items: &[String]) -> String {
        let ty = Type::Object(object);
        let item = match self.names.api.objects[object].form.block() {
            Some(Type::Int(it)) => it.rust(),
            Some(Type::F32 | Type::MaybeNanF32) => "f32",
            _ => "f64",
        };
        let class = self.names.class(&ty);
        format!("{class}.view(numbers(\"{item}\", [{}]))", items.join(", "))
    }

    /// Rust never changes memory of Python's, so these are Rust's.
    fn view_mut(&self, text: &mut Text, object: usize, bytes: &[u8]) -> (String, String) {
        let own = format!("{}.clone()", self.view(text, object, bytes));
        let own = self.bind(text, &Type::Object(object), &own, false);
        (format!("{own}.as_mut()"), own)
    }

    fn is_bytes(&self, object: usize, got: &str, bytes: &[u8]) -> String {
        match std::str::from_utf8(bytes) {
            Ok(it) if !self.names.api.objects[object].form.is_bytes() => {
                format!("{got}.copy() == {}", quoted(it))
            }
            _ => format!("is_bytes({got}, {})", hexadecimal(bytes)),
        }
    }

    fn len(&self, got: &str) -> String {
        format!("len({got})")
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
        let oks = function.oks();
        if answer == Answer::Err {
            let error = text.fresh("error");
            let (kind, wanted) = match &function.err {
                Some(it) => (self.names.exception(it), it),
                None => return Err("it has no `Err`".into()),
            };
            text.line(format!("{error} = raises({kind}, lambda: {made})"));
            return Ok(match wanted {
                Type::Unit => Vec::new(),
                _ => vec![format!("{error}.error")],
            });
        }
        if matches!(oks, [Type::Unit]) && !function.is_group() {
            text.line(made);
            return Ok(Vec::new());
        }
        let got = self.bind(text, &Type::Unit, &made, false);
        Ok(match answer {
            Answer::None => {
                self.check(text, &format!("{got} is None"));
                Vec::new()
            }
            _ => {
                let whole = oks.len() == 1 && !function.is_group();
                if answer == Answer::Some {
                    self.check(text, &format!("{got} is not None"));
                }
                let all = oks.iter().enumerate().filter(|it| *it.1 != Type::Unit);
                all.map(|(n, _)| match whole {
                    true => got.clone(),
                    false => format!("{got}[{n}]"),
                })
                .collect()
            }
        })
    }

    fn refused(&self, text: &mut Text, it: &Refused) -> Result<()> {
        let (wrong, kind, why) = match it.misuse {
            Misuse::Moved | Misuse::Freed => (&*it.handle, "m.BorrowError", "moved out"),
            Misuse::Borrowed => (&*it.handle, "m.BorrowError", "already borrowed"),
            Misuse::Outlived => (&*it.handle, "m.BorrowError", "a borrow is invalid"),
            // A class finds its own method, and `None` has none.
            Misuse::Null if it.function.receiver.is_some() && it.at == 0 => {
                let class = it.owner.map_or(String::new(), |it| self.names.class(it));
                self.called.borrow_mut().insert(it.function.path.join("::"));
                let name = self.names.name(it.function, it.owner);
                let args = it.with("None").join(", ");
                text.line(format!(
                    "refused(TypeError, \"\", lambda: {class}.{name}({args}))"
                ));
                return Ok(());
            }
            Misuse::Null => ("None", "TypeError", ""),
            Misuse::Tag => ("77", "TypeError", ""),
            Misuse::Out => return Err("Python can't write that".into()),
        };
        if it.misuse == Misuse::Freed {
            // Which does nothing.
            text.line(format!("{}.free()", it.handle));
        }
        let call = self.expression(it.owner, it.function, &it.with(wrong));
        text.line(format!("refused({kind}, \"{why}\", lambda: {call})"));
        Ok(())
    }

    fn callback(&self, _: &mut Text, _: &Closure, _: Vec<Reply>) -> Result<(String, String)> {
        Err("Python has no callbacks yet".into())
    }
}
