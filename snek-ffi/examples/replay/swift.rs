//! A client of the public Swift module, with no access to its raw pointers.
use crate::walk::{Answer, Language, Part, Recorded, Reply, Result, Shape, Text, Walk};
use snek_ffi::abi::Abi;
use snek_ffi::ir::{Closure, Function, Type};
use snek_ffi::swift::{Names, field};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write;

struct Swift<'a> {
    names: Names<'a>,
    called: RefCell<BTreeSet<String>>,
}

pub fn program(
    abi: &Abi,
    calls: &[Recorded],
    answered: &[&Function],
    cases: &str,
) -> Result<String> {
    let swift = Swift {
        names: Names(abi),
        called: RefCell::default(),
    };
    let mut walk = Walk::new(abi.api, swift);
    let mut out = String::from(
        r#"import Bindings

func bytes(_ hex: String) -> [UInt8] {
    var input = hex[...]
    var values = [UInt8]()
    while !input.isEmpty {
        values.append(UInt8(input.prefix(2), radix: 16)!)
        input = input.dropFirst(2)
    }
    return values
}

func same(_ value: BytesRef, _ expected: [UInt8]) -> Bool {
    try! value.withSpan { $0.withUnsafeBufferPointer { $0.elementsEqual(expected) } }
}
func same(_ value: BytesMut, _ expected: [UInt8]) -> Bool {
    try! value.withMutableSpan { $0.span.withUnsafeBufferPointer { $0.elementsEqual(expected) } }
}

"#,
    );
    if abi
        .api
        .objects
        .iter()
        .any(|it| it.form == snek_ffi::ir::Form::String)
    {
        out += "func same(_ value: SnekStringRef, _ expected: [UInt8]) -> Bool { try! value.withSpan { $0.withUnsafeBufferPointer { $0.elementsEqual(expected) } } }\n";
    }
    out += "@main @MainActor struct Replay {\n";
    let mut run = String::new();
    for (n, b) in walk.blocks(calls)?.iter().enumerate() {
        writeln!(out, "{}static func step{n}() {{ // {}", b.globals, b.at)?;
        for line in &b.lines {
            writeln!(out, "    {line}")?;
        }
        out += "}\n";
        writeln!(run, "    step{n}()")?;
    }
    for f in answered {
        let name = f.name();
        walk.language.called.borrow_mut().insert(f.path.join("::"));
        writeln!(out, "static func cases_{name}() {{")?;
        for line in cases.lines() {
            let mut row = line.split(' ');
            if row.next() != Some(name) {
                continue;
            }
            let input = row.next().ok_or("missing input")?;
            let expected = row.next().ok_or("missing answer")?.parse::<u64>()?;
            if !input.bytes().all(|it| it.is_ascii_hexdigit()) {
                return Err("not hex".into());
            }
            writeln!(
                out,
                "    precondition(try! Bindings.{name}(BytesRef(bytes(\"{input}\").span)) == {expected})"
            )?;
        }
        out += "}\n";
        writeln!(run, "    cases_{name}()")?;
    }
    let called = walk.language.called.into_inner();
    for (_, f) in abi.api.all() {
        let name = f.path.join("::");
        if !called.contains(&name) {
            return Err(format!("no Swift call of {name}").into());
        }
    }
    writeln!(
        out,
        "static func main() {{\n{run}    print(\"Swift agrees on {} functions of {}\")\n}}\n}}",
        called.len(),
        abi.prefix
    )?;
    Ok(out)
}

impl Language for Swift<'_> {
    fn literal(&self, t: &Type, s: &Shape) -> Result<String> {
        let name = self.names.ty(t)?;
        let api = self.names.0.api;
        Ok(match s {
            Shape::Number(v) => format!("{name}({v})"),
            Shape::Bool(v) => v.to_string(),
            Shape::None => "nil".into(),
            Shape::Some(it) => format!(".some({it})"),
            Shape::All(all) => match t {
                Type::Record(i) => {
                    let args = api.records[*i]
                        .fields
                        .iter()
                        .zip(all)
                        .map(|(f, v)| format!("{}: {v}", snek_ffi::name::escape(&f.name)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{name}({args})")
                }
                _ => format!("({})", all.join(", ")),
            },
            Shape::Variant(n, all) => {
                let Type::Enum(i) = t else {
                    return Err("not an enum".into());
                };
                let v = &api.enums[*i].variants[*n];
                let mut value = format!("{name}.`{}`", v.name);
                if !all.is_empty() {
                    value += &format!("({})", all.join(", "));
                }
                value
            }
            _ => return Err("unsupported Swift literal".into()),
        })
    }
    fn is(&self, t: &Type, got: &str, s: &Shape) -> Result<String> {
        Ok(match s {
            Shape::None => format!("{got} == nil"),
            Shape::Some(_) => format!("{got} != nil"),
            Shape::Variant(_, _) => format!("case {} = {got}", self.literal(t, s)?),
            _ => format!("{got} == {}", self.literal(t, s)?),
        })
    }
    fn part(&self, t: &Type, got: &str, p: Part) -> String {
        let api = self.names.0.api;
        match (p, t) {
            (Part::Some, _) => format!("{got}!"),
            (Part::At(n), Type::Record(i)) => {
                format!("{got}.{}", field(&api.records[*i].fields[n]))
            }
            (Part::At(n), _) => format!("{got}.{n}"),
            (Part::Of(n, k), Type::Enum(i)) => {
                let v = &api.enums[*i].variants[n];
                let mut args = vec!["_"; v.fields.len()];
                args[k] = "let part";
                format!(
                    "({{ guard case .`{}`({}) = {got} else {{ fatalError() }}; return part }}())",
                    v.name,
                    args.join(", ")
                )
            }
            _ => unreachable!(),
        }
    }
    fn check(&self, text: &mut Text, c: &str) {
        text.line(format!("guard {c} else {{ fatalError() }}"));
    }
    fn bind(&self, text: &mut Text, t: &Type, value: &str, global: bool) -> String {
        if global {
            let name = text.fresh("kept");
            let ty = self.names.ty(t).expect("validated Swift type");
            text.globals += &format!("static var {name}: {ty}?\n");
            text.line(format!("{name} = .some({value})"));
            return name + "!";
        }
        let name = text.fresh("it");
        text.line(format!("let {name} = {value}"));
        name
    }
    fn is_none(&self, _: &Type, got: &str, is: bool) -> String {
        format!("{got} {} nil", if is { "==" } else { "!=" })
    }
    fn none(&self, _: &Type) -> String {
        "nil".into()
    }
    fn some(&self, _: &Type, got: &str) -> String {
        format!("{got}!")
    }
    fn lend(&self, i: usize, h: &str) -> String {
        let make = format!("{h}.asRef()");
        if self.names.0.api.objects[i].form.is_sliced() {
            format!("(try! {make})")
        } else {
            make
        }
    }
    fn lend_mut(&self, _: usize, h: &str) -> String {
        format!("(try! {h}.asMut())")
    }
    fn wrapped(&self, _: &Type, it: String) -> String {
        format!(".some({it})")
    }
    fn give(&self, h: &str) -> String {
        if h.starts_with("kept") {
            format!("{}.take()!", h.trim_end_matches('!'))
        } else {
            h.into()
        }
    }
    fn change_plain(&self, v: &str) -> String {
        format!("&{v}")
    }
    fn free(&self, text: &mut Text, _: usize, h: &str) {
        if h.starts_with("kept") {
            text.line(format!("{} = nil", h.trim_end_matches('!')));
        }
    }
    fn view(&self, _: &mut Text, i: usize, bytes: &[u8]) -> String {
        format!("{}Ref([UInt8]({bytes:?}).span)", self.names.class(i))
    }
    fn view_numbers(&self, _: &mut Text, i: usize, items: &[String]) -> String {
        format!("{}Ref([{}].span)", self.names.class(i), items.join(", "))
    }
    fn view_mut(&self, _: &mut Text, _: usize, bytes: &[u8]) -> (String, String) {
        (format!("[UInt8]({bytes:?})"), String::new())
    }
    fn is_bytes(&self, _: usize, got: &str, bytes: &[u8]) -> String {
        format!("same({got}, {bytes:?})")
    }
    fn len(&self, got: &str) -> String {
        format!("{got}.count")
    }
    fn number(&self, got: &str, at: usize) -> String {
        format!("(try! {got}.withSpan {{ $0[{at}] }})")
    }
    fn call(
        &self,
        text: &mut Text,
        owner: Option<&Type>,
        f: &Function,
        mut args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>> {
        self.called.borrow_mut().insert(f.path.join("::"));
        let scope = match (f.receiver, owner) {
            (Some(_), _) => args.remove(0),
            (_, Some(t)) => self.names.ty(t)?,
            _ => "Bindings".into(),
        };
        let attempt = if self.names.0.sig(f, owner).has_status() {
            "try! "
        } else {
            ""
        };
        let call = format!("{attempt}{scope}.`{}`({})", f.name(), args.join(", "));
        if f.ok == Type::Unit && f.err.is_none() {
            text.line(call);
            return Ok(vec![]);
        }
        let got = text.fresh("v");
        match answer {
            Answer::Whole => text.line(format!("let {got} = {call}")),
            Answer::None => {
                self.check(text, &format!("{call} == nil"));
                return Ok(vec![]);
            }
            _ => {
                let tag = match answer {
                    Answer::Some => "some",
                    Answer::Ok => "ok",
                    _ => "err",
                };
                let empty = if answer == Answer::Err {
                    f.err == Some(Type::Unit)
                } else {
                    f.ok == Type::Unit
                };
                let bind = if empty {
                    "_".into()
                } else {
                    format!("let {got}")
                };
                self.check(text, &format!("case .{tag}({bind}) = {call}"));
                if empty {
                    return Ok(vec![]);
                }
                if answer == Answer::Err {
                    return Ok(vec![got]);
                }
            }
        }
        if f.is_group() || f.oks().len() > 1 {
            Ok((0..f.oks().len()).map(|n| format!("{got}.v{n}")).collect())
        } else {
            Ok(vec![got])
        }
    }
    fn callback(&self, _: &mut Text, _: &Closure, _: Vec<Reply>) -> Result<(String, String)> {
        Err("no Swift callbacks".into())
    }
}
