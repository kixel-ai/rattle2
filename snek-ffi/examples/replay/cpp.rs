//! The C++ that replays the calls of one crate. Its plain values are C's.

use crate::c::{is, literal, part, quoted, status, steps};
use crate::walk::{
    Answer, Language, Misuse, Part, Recorded, Refused, Reply, Result, Shape, Text, Walk,
};
use snek_ffi::abi::Abi;
use snek_ffi::cpp::{Cpp as Names, Place};
use snek_ffi::ir::{Access, Closure, Function, Type};
use std::fmt::Write;

struct Cpp<'a>(Names<'a>);

/// `answered` has the functions whose cases and answers the interpreter wrote in `cases.txt`.
pub fn program(abi: &Abi, calls: &[Recorded], answered: &[&Function]) -> Result<String> {
    let lib = &abi.prefix;
    let names = Names(abi);
    let mut walk = Walk::new(abi.api, Cpp(names));
    let (functions, mut body) = steps(&mut walk, calls)?;
    for it in answered {
        let (name, call) = (it.name(), names.name(it, Place::Namespace));
        writeln!(
            body,
            "\tcases(folder, \"{name}\", [](const uint8_t *ptr, size_t len) -> uint64_t {{ return ::{lib}::{call}(::{lib}::Bytes::view({{ptr, len}})); }});"
        )?;
    }
    Ok(format!(
        "// Written by snek-ffi/examples/replay.\n#include \"{lib}.hpp\"\n#include \"test.h\"\n\n{functions}\n\
         int main(int argc, char **argv) {{\n\tCHECK(argc == 2);\n\tconst char *folder = argv[1];\n\t(void)folder;\n{body}}}\n"
    ))
}

impl Cpp<'_> {
    fn expression(&self, owner: Option<&Type>, function: &Function, args: &[String]) -> String {
        let place = self.0.place(function, owner);
        let name = self.0.name(function, place);
        let lib = &self.0.0.prefix;
        match (&function.access, place, args) {
            (Access::Eq, _, [one, other]) => format!("({one} == {other})"),
            (Access::Hash, _, [one]) => {
                format!("::std::hash<::std::decay_t<decltype({one})>>{{}}({one})")
            }
            (_, Place::Class(_) | Place::Ref(_), [this, args @ ..]) => {
                format!("{this}.{name}({})", args.join(", "))
            }
            (_, Place::Static(i), args) => {
                format!("{}::{name}({})", self.0.class(i), args.join(", "))
            }
            (_, _, args) => format!("::{lib}::{name}({})", args.join(", ")),
        }
    }

    /// A condition or a value of one slot of a tuple, or of all that a call gave.
    fn slots(function: &Function, got: &str) -> Vec<String> {
        let oks = function.oks();
        match oks.len() {
            1 if oks[0] == Type::Unit => Vec::new(),
            1 if !function.is_group() => vec![got.to_string()],
            len => (0..len)
                .map(|n| format!("::std::get<{n}>({got})"))
                .collect(),
        }
    }
}

impl Language for Cpp<'_> {
    fn literal(&self, ty: &Type, shape: &Shape) -> Result<String> {
        literal(self.0.0, ty, shape, &self.0.gives(ty))
    }

    fn is(&self, ty: &Type, got: &str, shape: &Shape) -> Result<String> {
        is(self.0.0, ty, got, shape)
    }

    fn part(&self, ty: &Type, got: &str, at: Part) -> String {
        part(self.0.0, ty, got, at)
    }

    fn check(&self, text: &mut Text, condition: &str) {
        text.line(format!("CHECK({condition});"));
    }

    fn bind(&self, text: &mut Text, ty: &Type, value: &str, is_global: bool) -> String {
        let value = match ty.is_object() {
            true => format!("::std::move({value})"),
            false => value.to_string(),
        };
        if !is_global {
            let name = text.fresh("own");
            // The name of a variant is of another type than its enum.
            let ty = match ty {
                Type::Enum(_) => self.0.gives(ty),
                _ => "auto".into(),
            };
            text.line(format!("[[maybe_unused]] {ty} {name} = {value};"));
            return name;
        }
        let name = text.fresh("kept");
        let ty = self.0.gives(ty);
        text.globals += &format!("static ::std::optional<{ty}> {name};\n");
        text.line(format!("{name}.emplace({value});"));
        format!("(*{name})")
    }

    fn is_none(&self, _: &Type, got: &str, is: bool) -> String {
        format!("{}{got}", if is { "!" } else { "" })
    }

    fn none(&self, _: &Type) -> String {
        "::std::nullopt".into()
    }

    fn some(&self, _: &Type, got: &str) -> String {
        format!("(*{got})")
    }

    fn lend(&self, _: usize, handle: &str) -> String {
        format!("{handle}.as_ref()")
    }

    fn lend_mut(&self, _: usize, handle: &str) -> String {
        format!("{handle}.as_mut()")
    }

    fn give(&self, handle: &str) -> String {
        format!("::std::move({handle})")
    }

    fn change_plain(&self, variable: &str) -> String {
        variable.into()
    }

    fn free(&self, text: &mut Text, object: usize, handle: &str) {
        let class = self.0.class(object);
        text.line(format!("(void){class}(::std::move({handle}));"));
    }

    fn view(&self, _: &mut Text, object: usize, bytes: &[u8]) -> String {
        let (class, len, all) = (self.0.class(object), bytes.len(), quoted(bytes));
        match self.0.0.api.objects[object].form.is_bytes() {
            true => format!("{class}::view({{(const uint8_t *){all}, {len}}})"),
            false => format!("{class}::view({{{all}, {len}}}).value()"),
        }
    }

    fn view_numbers(&self, text: &mut Text, object: usize, items: &[String]) -> String {
        let name = text.fresh("items");
        let item = self.0.0.api.objects[object].form.block();
        let item = item.map_or(String::new(), |it| self.0.gives(it));
        let (len, all) = (items.len(), items.join(", "));
        text.line(format!(
            "static const ::std::array<{item}, {len}> {name}{{{all}}};"
        ));
        format!("{}::view({name})", self.0.class(object))
    }

    fn view_mut(&self, text: &mut Text, object: usize, bytes: &[u8]) -> (String, String) {
        let name = text.fresh("bytes");
        let (class, len) = (self.0.class(object), bytes.len());
        text.line(format!("uint8_t {name}[] = {};", quoted(bytes)));
        (
            format!("{class}::view_mut({{{name}, {len}}})"),
            format!("{class}::view({{{name}, {len}}})"),
        )
    }

    fn is_bytes(&self, _: usize, got: &str, bytes: &[u8]) -> String {
        format!("HELD({got}, {}, {})", quoted(bytes), bytes.len())
    }

    fn len(&self, got: &str) -> String {
        format!("LEN({got})")
    }

    fn number(&self, _: usize, got: &str, at: usize) -> String {
        format!("held_number({got}, {at})")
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
        if answer == Answer::Whole && function.ok == Type::Unit {
            text.line(made + ";");
            return Ok(Vec::new());
        }
        let got = text.fresh("got");
        text.line(format!("[[maybe_unused]] auto {got} = {made};"));
        Ok(match answer {
            Answer::Whole => Self::slots(function, &got),
            Answer::Some | Answer::Ok => {
                self.check(text, &format!("{got}.has_value()"));
                Self::slots(function, &format!("(*{got})"))
            }
            Answer::None | Answer::Err => {
                self.check(text, &format!("!{got}.has_value()"));
                let err = function.err.iter().filter(|it| **it != Type::Unit);
                err.map(|_| format!("{got}.error()")).collect()
            }
        })
    }

    fn refused(&self, text: &mut Text, it: &Refused) -> Result<()> {
        let wrong = match (&it.ty, it.misuse) {
            (ty, Misuse::Tag) => format!("static_cast<{}>(77)", self.0.gives(ty)),
            (_, Misuse::Null | Misuse::Out | Misuse::Freed) => {
                return Err("C++ can't write that".into());
            }
            (_, Misuse::Outlived) => it.handle.clone(),
            (Type::Object(_), _) => self.give(&it.handle),
            (Type::Ref(..), _) if it.is_lent() => self.lend(0, &it.handle),
            _ => it.handle.clone(),
        };
        let call = self.expression(it.owner, it.function, &it.with(&wrong));
        match it.misuse {
            Misuse::Tag => text.line(format!("ABORTS(({call}));")),
            why => text.line(format!("THROWS(({call}), {});", status(why)?)),
        }
        Ok(())
    }

    /// A lambda that counts its calls.
    fn callback(
        &self,
        text: &mut Text,
        closure: &Closure,
        replies: Vec<Reply>,
    ) -> Result<(String, String)> {
        let (name, count) = (text.fresh("callback"), text.fresh("count"));
        let params: Vec<String> = (closure.params.iter().enumerate())
            .map(|(n, it)| format!("[[maybe_unused]] {} a{n}", self.0.gives(it)))
            .collect();
        text.line(format!("size_t {count} = 0;"));
        text.line(format!(
            "auto {name} = [&]({}) -> {} {{",
            params.join(", "),
            self.0.answers(closure)
        ));
        text.line(format!("\tconst size_t call = {count}++;"));
        for (n, it) in replies.iter().enumerate() {
            text.line(format!("\tif (call == {n}) {{"));
            it.lines
                .iter()
                .for_each(|it| text.line(format!("\t\t{it}")));
            text.line(match (it.answer, it.value.as_str()) {
                (Answer::Err, value) => format!("\t\treturn ::std::unexpected({value});"),
                (Answer::Ok, "") => "\t\treturn {};".into(),
                (_, value) => format!("\t\treturn {value};"),
            });
            text.line("\t}");
        }
        text.line("\tCHECK(!\"another call of the callback\");");
        text.line("\tabort();");
        text.line("};");
        Ok((name, format!("{count} == {}", replies.len())))
    }
}
