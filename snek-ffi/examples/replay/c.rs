//! The C that replays the calls of one crate.

use crate::walk::{
    Answer, Language, Misuse, Part, Recorded, Refused, Reply, Result, Shape, Text, Walk,
};
use snek_ffi::abi::{Abi, Ty};
use snek_ffi::header::{c_int, declare};
use snek_ffi::ir::{Closure, Function, Type};
use snek_ffi::name::{escape, member};
use std::fmt::Write;

struct C<'a>(&'a Abi<'a>);

/// `answered` has the functions whose cases and answers the interpreter wrote in `cases.txt`.
pub fn program(abi: &Abi, calls: &[Recorded], answered: &[&Function]) -> Result<String> {
    let lib = &abi.prefix;
    let mut walk = Walk::new(abi.api, C(abi));
    let (mut functions, mut body) = steps(&mut walk, calls)?;
    for it in answered {
        let (name, call) = (it.name(), abi.name(&it.path));
        writeln!(functions, "ANSWERS({call}, {lib})")?;
        writeln!(body, "\tcases(folder, \"{name}\", {call}_of);")?;
    }
    Ok(format!(
        "// Written by snek-ffi/examples/replay.\n#include \"{lib}.h\"\n#include \"test.h\"\n\n{functions}\n\
         int main(int argc, char **argv) {{\n\tCHECK(argc == 2);\n\tconst char *folder = argv[1];\n\t(void)folder;\n\t\
         RUNTIME({lib}, {});\n{body}}}\n",
        abi.rt("contract").to_uppercase()
    ))
}

/// A function for each call, and for each value that no call has, and what calls all of them. C++ shares it.
pub fn steps<L: Language>(walk: &mut Walk<L>, calls: &[Recorded]) -> Result<(String, String)> {
    // Each is a function of its own, as compilers take long for a large one.
    let (mut functions, mut body) = (String::new(), String::new());
    for (n, it) in walk.blocks(calls)?.iter().enumerate() {
        let lines: String = it.lines.iter().map(|it| format!("\t{it}\n")).collect();
        write!(
            functions,
            "{}static void step_{n}(void) {{\n{lines}}}\n",
            it.globals
        )?;
        writeln!(body, "\tat = \"{}\";\n\tstep_{n}();", it.at)?;
    }
    Ok((functions, body))
}

/// The digits of a number that C takes, of this type.
pub fn number(ty: &Type, digits: &str) -> Result<String> {
    Ok(match ty {
        Type::Int(it) => match digits {
            "-9223372036854775808" => "INT64_MIN".into(),
            it if it.starts_with('-') => format!("INT64_C({it})"),
            digits => format!("({})UINT64_C({digits})", c_int(*it)),
        },
        Type::F32 | Type::MaybeNanF32 => format!("float_of({digits}u)"),
        Type::F64 | Type::MaybeNanF64 => format!("double_of(UINT64_C({digits}))"),
        _ => {
            let it: u128 = match digits.starts_with('-') {
                true => digits.parse::<i128>()?.cast_unsigned(),
                false => digits.parse()?,
            };
            let (low, high) = (it & u128::from(u64::MAX), it >> 64);
            format!("{{UINT64_C({low}), UINT64_C({high})}}")
        }
    })
}

/// A C literal of bytes.
pub fn quoted(bytes: &[u8]) -> String {
    let text: String = bytes.iter().map(|it| format!("\\{it:03o}")).collect();
    format!("\"{text}\"")
}

/// The status of a call that is refused.
pub fn status(misuse: Misuse) -> Result<&'static str> {
    Ok(match misuse {
        Misuse::Moved => "SNEK_STATUS_MOVED",
        Misuse::Borrowed => "SNEK_STATUS_BORROWED",
        Misuse::Outlived => "SNEK_STATUS_OUTLIVED",
        Misuse::Out => "SNEK_STATUS_NULL_OUT",
        Misuse::Freed | Misuse::Null | Misuse::Tag => return Err("no call returns then".into()),
    })
}

/// How C names a part of a plain value, which C++ shares.
pub fn part(abi: &Abi, ty: &Type, got: &str, part: Part) -> String {
    match (part, ty) {
        (Part::Some | Part::Ok, _) => format!("{got}.value"),
        (Part::Err, _) => format!("{got}.error"),
        (Part::At(n), Type::Array(..)) => format!("{got}.items[{n}]"),
        (Part::At(n), Type::Record(i)) => {
            format!("{got}.{}", escape(&abi.api.records[*i].fields[n].name))
        }
        (Part::Of(variant, n), Type::Enum(i)) => {
            let it = &abi.api.enums[*i].variants[variant];
            format!("{got}.{}.{}", member(&it.name), escape(&it.fields[n].name))
        }
        (Part::At(n) | Part::Of(_, n), _) => format!("{got}._{n}"),
    }
}

/// A condition on a plain value, which C++ shares.
pub fn is(abi: &Abi, ty: &Type, got: &str, shape: &Shape) -> Result<String> {
    Ok(match shape {
        Shape::Bool(it) => format!("{got} == {it}"),
        Shape::Number(it) => match ty {
            Type::F32 | Type::MaybeNanF32 => format!("bits_of_float({got}) == {it}u"),
            Type::F64 | Type::MaybeNanF64 => format!("bits_of_double({got}) == UINT64_C({it})"),
            Type::Int(_) => format!("{got} == {}", number(ty, it)?),
            _ => format!("same_wide({got}, (snek_u128){})", number(ty, it)?),
        },
        Shape::None => format!("!{got}.some"),
        Shape::Some(_) => format!("{got}.some"),
        Shape::Ok(_) => format!("{got}.ok"),
        Shape::Err(_) => format!("!{got}.ok"),
        Shape::Variant(n, _) => {
            let Type::Enum(i) = ty else {
                return Err("a variant of no enum".into());
            };
            let it = &abi.api.enums[*i];
            let tag = if it.is_bare() { "" } else { ".tag" };
            format!("{got}{tag} == {}", abi.constant(*i, &it.variants[*n].name))
        }
        Shape::All(_) => "true".into(),
    })
}

/// A literal of a plain value, whose struct starts with `open`, such as `(slab_Frame)`. C++ shares it.
pub fn literal(abi: &Abi, ty: &Type, shape: &Shape, open: &str) -> Result<String> {
    let of = |all: &[String]| {
        let all: Vec<&str> = all
            .iter()
            .filter(|it| !it.is_empty())
            .map(String::as_str)
            .collect();
        all.join(", ")
    };
    // Of the two parts of a union or a result, only one has a value.
    let named = |flag: &str, name: &str, it: &str| match it.is_empty() {
        true => format!("{open}{{{flag}}}"),
        false => format!("{open}{{{flag}, .{name} = {it}}}"),
    };
    Ok(match shape {
        Shape::Bool(it) => it.to_string(),
        Shape::Number(it) => match ty {
            Type::U128 | Type::I128 => format!("{open}{}", number(ty, it)?),
            _ => number(ty, it)?,
        },
        Shape::None => format!("{open}{{.some = false}}"),
        Shape::Some(it) => named(".some = true", "value", it),
        Shape::Ok(it) => named(".ok = true", "value", it),
        Shape::Err(it) => named(".ok = false", "error", it),
        Shape::All(all) => match ty {
            Type::Array(..) => format!("{open}{{{{{}}}}}", of(all)),
            _ => format!("{open}{{{}}}", of(all)),
        },
        Shape::Variant(n, all) => {
            let Type::Enum(i) = ty else {
                return Err("a variant of no enum".into());
            };
            let it = &abi.api.enums[*i];
            let variant = &it.variants[*n];
            let constant = abi.constant(*i, &variant.name);
            match it.is_bare() {
                true => constant,
                false if all.is_empty() => format!("{open}{{.tag = {constant}}}"),
                false => format!(
                    "{open}{{.tag = {constant}, .{} = {{{}}}}}",
                    member(&variant.name),
                    of(all)
                ),
            }
        }
    })
}

impl C<'_> {
    fn declare(&self, ty: &Ty, name: &str) -> String {
        declare(ty, name, self.0)
    }

    fn local(&self, text: &mut Text, ty: &Ty, stem: &str, value: &str) -> String {
        let name = text.fresh(stem);
        text.line(format!("{} = {value};", self.declare(ty, &name)));
        name
    }

    fn own(&self, object: usize, part: &str, args: &str) -> String {
        format!("{}_{part}({args})", self.0.object(object))
    }
}

impl Language for C<'_> {
    fn literal(&self, ty: &Type, shape: &Shape) -> Result<String> {
        let open = format!("({})", self.declare(&self.0.ty(ty), "").trim_end());
        literal(self.0, ty, shape, &open)
    }

    fn is(&self, ty: &Type, got: &str, shape: &Shape) -> Result<String> {
        is(self.0, ty, got, shape)
    }

    fn part(&self, ty: &Type, got: &str, part: Part) -> String {
        self::part(self.0, ty, got, part)
    }

    fn check(&self, text: &mut Text, condition: &str) {
        text.line(format!("CHECK({condition});"));
    }

    fn bind(&self, text: &mut Text, ty: &Type, value: &str, is_global: bool) -> String {
        let c = self.0.ty(ty);
        if !is_global {
            let name = self.local(text, &c, "own", value);
            text.line(format!("(void){name};"));
            return name;
        }
        let name = text.fresh("kept");
        text.globals += &format!("static {};\n", self.declare(&c, &name));
        text.line(format!("{name} = {value};"));
        name
    }

    fn is_none(&self, ty: &Type, got: &str, is: bool) -> String {
        let not = if is { "!" } else { "" };
        match ty.some().is_object() {
            true => format!("{not}{got}"),
            false => {
                let c = self.declare(&self.0.ty(ty), "");
                format!("{not}{}_is_some({got})", c.trim_end())
            }
        }
    }

    fn none(&self, ty: &Type) -> String {
        match ty.some().is_object() {
            true => "NULL".into(),
            false => format!("({}){{0}}", self.declare(&self.0.ty(ty), "").trim_end()),
        }
    }

    fn lend(&self, object: usize, handle: &str) -> String {
        let name = self.0.object(object);
        format!("VALUE({name}_ref, {name}_as_ref, {handle})")
    }

    fn lend_mut(&self, object: usize, handle: &str) -> String {
        {
            let name = self.0.object(object);
            format!("VALUE({name}_mut, {name}_as_mut, {handle})")
        }
    }

    fn change_plain(&self, variable: &str) -> String {
        format!("&{variable}")
    }

    fn free(&self, text: &mut Text, object: usize, handle: &str) {
        text.line(self.own(object, "free", handle) + ";");
    }

    fn view(&self, text: &mut Text, object: usize, bytes: &[u8]) -> String {
        let (len, bytes) = (bytes.len(), quoted(bytes));
        if self.0.api.objects[object].form.is_bytes() {
            return self.own(object, "view", &format!("(const uint8_t *){bytes}, {len}"));
        }
        let name = text.fresh("view");
        text.line(format!("{};", self.declare(&Ty::Ref(object), &name)));
        let made = self.own(object, "view", &format!("{bytes}, {len}, &{name}"));
        self.check(text, &made);
        name
    }

    fn view_numbers(&self, text: &mut Text, object: usize, items: &[String]) -> String {
        let name = text.fresh("items");
        let item = self.0.api.objects[object].form.block();
        let c = item.map_or(Ty::Void, |it| self.0.ty(it));
        // C has no empty array.
        let all = if items.is_empty() {
            "0".into()
        } else {
            items.join(", ")
        };
        text.line(format!(
            "{} = {{{all}}};",
            self.declare(&c, &format!("{name}[]"))
        ));
        self.own(object, "view", &format!("{name}, {}", items.len()))
    }

    fn view_mut(&self, text: &mut Text, object: usize, bytes: &[u8]) -> (String, String) {
        let name = text.fresh("bytes");
        text.line(format!("uint8_t {name}[] = {};", quoted(bytes)));
        let args = format!("{name}, {}", bytes.len());
        (
            self.own(object, "view_mut", &args),
            self.own(object, "view", &args),
        )
    }

    fn is_bytes(&self, object: usize, got: &str, bytes: &[u8]) -> String {
        let name = self.0.object(object);
        // A `T_ref` or a `T_mut`, which each have their own.
        let hold = match self.0.api.objects[object].form.is_bytes() {
            true => {
                format!("_Generic(({got}), {name}_mut: {name}_mut_hold, default: {name}_ref_hold)")
            }
            false => format!("{name}_ref_hold"),
        };
        let (lib, all) = (&self.0.prefix, quoted(bytes));
        format!("HELD({lib}, {hold}, {got}, {all}, {})", bytes.len())
    }

    fn len(&self, got: &str) -> String {
        format!("LEN({got})")
    }

    fn number(&self, object: usize, got: &str, at: usize) -> String {
        let item = self.0.api.objects[object].form.block();
        let item = item.map_or(String::new(), |it| self.declare(&self.0.ty(it), ""));
        format!(
            "NUMBER({}, {}_ref_hold, {}, {got}, {at})",
            self.0.prefix,
            self.0.object(object),
            item.trim_end()
        )
    }

    fn call(
        &self,
        text: &mut Text,
        owner: Option<&Type>,
        function: &Function,
        mut args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>> {
        let sig = self.0.sig(function, owner);
        let mut outs = Vec::new();
        // Each goes through a pointer, but for one value alone.
        let is_alone = function.oks().len() == 1 && function.err.is_none() && !function.is_group();
        if !is_alone {
            let slots = function.slots().filter(|it| *it.0 != Type::Unit);
            for (ty, _) in slots {
                let name = text.fresh("out");
                text.line(format!("{};", self.declare(&self.0.ty(ty), &name)));
                args.push(format!("&{name}"));
                outs.push(name);
            }
        }
        let mut made = format!("{}({})", sig.name, args.join(", "));
        if sig.has_status() {
            if *sig.value() == Ty::Void {
                self.check(text, &format!("{made} == SNEK_STATUS_OK"));
                return Ok(outs);
            }
            made = format!(
                "VALUE({}, {}, {})",
                self.declare(sig.value(), "").trim(),
                sig.name,
                args.join(", ")
            );
        }
        match answer {
            Answer::Whole if *sig.value() == Ty::Void => text.line(made + ";"),
            Answer::Whole => outs = vec![self.local(text, sig.value(), "got", &made)],
            Answer::Some | Answer::Ok => self.check(text, &made),
            Answer::None | Answer::Err => self.check(text, &format!("!{made}")),
        }
        let has_error = function.err.as_ref().is_some_and(|it| *it != Type::Unit);
        match answer {
            Answer::None => outs.clear(),
            Answer::Err => outs = outs.pop().filter(|_| has_error).into_iter().collect(),
            _ if has_error => drop(outs.pop()),
            _ => {}
        }
        Ok(outs)
    }

    fn refused(&self, text: &mut Text, it: &Refused) -> Result<()> {
        let sig = self.0.sig(it.function, it.owner);
        let ty = self.0.ty(&it.ty);
        // Before C has a borrow, it asks for one, and that may say so already.
        let lend = match (&it.ty, it.is_lent()) {
            (Type::Ref(_, own), true) => match **own {
                Type::Object(i) => Some(self.0.object(i)),
                _ => None,
            },
            _ => None,
        };
        let wrong = match it.misuse {
            Misuse::Null => "NULL".into(),
            Misuse::Tag => format!("({})77", self.declare(&ty, "").trim_end()),
            Misuse::Out => it.args[it.at].clone(),
            _ => it.handle.clone(),
        };
        let borrow = text.fresh("lent");
        let mut args = match &lend {
            Some(_) => it.with(&borrow),
            None => it.with(&wrong),
        };
        for (_, ty) in &sig.params[args.len()..] {
            let Ty::Out(ty) = ty else {
                return Err("a callback".into());
            };
            let name = text.fresh("out");
            text.line(format!("{}; (void){name};", self.declare(ty, &name)));
            args.push(match it.misuse {
                Misuse::Out => "NULL".into(),
                _ => format!("&{name}"),
            });
        }
        let call = format!("{}({})", sig.name, args.join(", "));
        let is_checked = matches!(it.misuse, Misuse::Null | Misuse::Tag);
        if let Some(object) = lend {
            text.line(format!("{object}_ref {borrow} = {{0}};"));
            let ask = format!("{object}_as_ref({wrong}, &{borrow})");
            if is_checked {
                text.line(format!("ABORTS(status = {ask});"));
                return Ok(());
            }
            text.line(format!("status = {ask};"));
            text.line(format!("if (status == SNEK_STATUS_OK) status = {call};"));
            text.line(format!("CHECK(status == {});", status(it.misuse)?));
            text.line("status = 0;");
            return Ok(());
        }
        match is_checked {
            true if *sig.value() == Ty::Void && !sig.has_status() => {
                text.line(format!("ABORTS({call});"))
            }
            // Some say that a caller has to use what they give.
            true => text.line(format!(
                "ABORTS(__extension__ ({{ __auto_type got = {call}; (void)got; }}));"
            )),
            false => text.line(format!("FAILS({call}, {});", status(it.misuse)?)),
        }
        Ok(())
    }

    /// Its data counts the calls.
    fn callback(
        &self,
        text: &mut Text,
        closure: &Closure,
        replies: Vec<Reply>,
    ) -> Result<(String, String)> {
        let (name, count) = (text.fresh("callback"), text.fresh("count"));
        text.line(format!("size_t {count} = 0;"));
        let Ty::Fn(types, ret) = self.0.ty(&Type::Closure(Box::new(closure.clone()))) else {
            return Err("a callback is no function".into());
        };
        let mut params = vec!["void *data".to_string()];
        let inputs = closure.params.len();
        for (n, ty) in types.iter().enumerate() {
            let name = if n < inputs {
                format!("a{n}")
            } else {
                format!("out{}", n - inputs)
            };
            params.push(self.declare(ty, &name));
        }
        let mut body = String::new();
        for (n, it) in replies.iter().enumerate() {
            let lines: String = it.lines.iter().map(|it| format!("\t\t{it}\n")).collect();
            let err = usize::from(closure.ok != Type::Unit);
            let is_ok = it.answer == Answer::Ok;
            let reply = match (&it.answer, it.value.as_str()) {
                (Answer::Whole, value) => format!("return {value};"),
                (_, "") => format!("return {is_ok};"),
                (_, value) => {
                    let out = if is_ok { 0 } else { err };
                    format!("*out{out} = {value};\n\t\treturn {is_ok};")
                }
            };
            write!(body, "\tif (call == {n}) {{\n{lines}\t\t{reply}\n\t}}\n")?;
        }
        for n in 0..types.len() {
            let name = if n < inputs {
                format!("a{n}")
            } else {
                format!("out{}", n - inputs)
            };
            writeln!(body, "\t(void){name};")?;
        }
        write!(
            text.globals,
            "static {} {{\n\tsize_t call = (*(size_t *)data)++;\n{body}\tCHECK(!\"another call of the callback\");\n\tabort();\n}}\n",
            self.declare(&ret, &format!("{name}({})", params.join(", ")))
        )?;
        Ok((
            format!("{name}, &{count}"),
            format!("{count} == {}", replies.len()),
        ))
    }
}
