//! Replay through just the public Kotlin API. No native declarations or pointer access.
use crate::walk::{
    Answer, Language, Misuse, Part, Recorded, Refused, Reply, Result, Shape, Text, Walk,
};
use snek_ffi::abi::Abi;
use snek_ffi::ir::{Closure, Function, Type};
use snek_ffi::kotlin::{Kotlin, field, method};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write;

struct Client<'a> {
    kt: Kotlin<'a>,
    called: RefCell<BTreeSet<String>>,
}

fn bytes(input: &[u8]) -> String {
    let hex: String = input.iter().map(|n| format!("{n:02x}")).collect();
    format!("bytes(\"{hex}\")")
}

pub fn program(
    abi: &Abi,
    calls: &[Recorded],
    answered: &[&Function],
    cases: &str,
) -> Result<String> {
    let mut walk = Walk::new(
        abi.api,
        Client {
            kt: Kotlin(abi),
            called: RefCell::default(),
        },
    );
    let mut out = format!(
        "import org.kixel.rattle.{}.*\n\nprivate fun bytes(s: String) = ByteArray(s.length / 2) {{ s.substring(2*it, 2*it+2).toInt(16).toByte() }}\n\
         private fun refused(status: Int, call: () -> Unit) {{ try {{ call() }} catch (it: BindingError) {{ return check(it.status == status) {{ it.status }} }}; error(\"accepted\") }}\n\
         private fun closed(call: () -> Unit) {{ try {{ call() }} catch (it: IllegalStateException) {{ return check(it.message == \"Closed handle\") {{ it }} }}; error(\"accepted\") }}\n",
        abi.prefix
    );
    let mut run = String::new();
    for (n, block) in walk.blocks(calls)?.iter().enumerate() {
        writeln!(
            out,
            "{}private fun step{n}() {{ // {}",
            block.globals, block.at
        )?;
        for line in &block.lines {
            writeln!(out, "    {line}")?;
        }
        out += "}\n";
        writeln!(run, "    step{n}()")?;
    }
    for f in answered {
        let name = f.name();
        walk.language.called.borrow_mut().insert(f.path.join("::"));
        writeln!(out, "private fun cases_{name}() {{")?;
        for row in cases.lines() {
            let mut row = row.split(' ');
            if row.next() != Some(name) {
                continue;
            }
            let input = row.next().ok_or("missing input")?;
            let expected = row.next().ok_or("missing answer")?.parse::<u64>()?;
            if !input.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("not hex".into());
            }
            writeln!(
                out,
                "    check(Bindings.{name}(BytesRef.copyOf(bytes(\"{input}\"))) == {expected}uL.toLong())"
            )?;
        }
        out += "}\n";
        writeln!(run, "    cases_{name}()")?;
    }
    let called = walk.language.called.into_inner();
    for (_, f) in abi.api.all() {
        let name = f.path.join("::");
        if !called.contains(&name) {
            return Err(format!("no Kotlin call of {name}").into());
        }
    }
    writeln!(
        out,
        "fun main() {{\n{run}    println(\"Kotlin agrees on {} functions of {}\")\n}}",
        called.len(),
        abi.prefix
    )?;
    Ok(out)
}

impl Client<'_> {
    fn variant(&self, i: usize, n: usize) -> String {
        let name = self.kt.ty(&Type::Enum(i)).expect("enum");
        format!(
            "{name}.`{name}_{}`",
            self.kt.0.api.enums[i].variants[n].name
        )
    }
}

impl Language for Client<'_> {
    fn literal(&self, t: &Type, s: &Shape) -> Result<String> {
        Ok(match s {
            // Its digits alone are too many for a `Long`.
            Shape::Number(n) if *n == i64::MIN.to_string() => "Long.MIN_VALUE".into(),
            Shape::Number(n) if n.starts_with('-') => format!("{n}L"),
            Shape::Number(n) => format!("{n}uL.toLong()"),
            Shape::Bool(v) => v.to_string(),
            Shape::None => "null".into(),
            Shape::Some(it) => it.clone(),
            Shape::All(values) => format!("{}({})", self.kt.ty(t)?, values.join(", ")),
            Shape::Variant(n, values) => {
                let Type::Enum(i) = t else {
                    return Err("not enum".into());
                };
                let mut v = self.variant(*i, *n);
                if !values.is_empty() {
                    v += &format!("({})", values.join(", "));
                }
                v
            }
            _ => return Err(format!("unsupported Kotlin literal {t:?}").into()),
        })
    }
    fn is(&self, t: &Type, got: &str, s: &Shape) -> Result<String> {
        Ok(match (t, s) {
            (_, Shape::Some(_)) => format!("{got} != null"),
            (Type::Enum(i), Shape::Variant(n, _)) => format!("{got} is {}", self.variant(*i, *n)),
            _ => format!("{got} == {}", self.literal(t, s)?),
        })
    }
    fn part(&self, t: &Type, got: &str, p: Part) -> String {
        let api = self.kt.0.api;
        match (p, t) {
            (Part::Some, _) => format!("{got}!!"),
            (Part::At(n), Type::Record(i)) => {
                format!("{got}.{}", field(&api.records[*i].fields[n]))
            }
            (Part::At(n), _) => format!("{got}.v{n}"),
            (Part::Of(n, k), Type::Enum(i)) => format!(
                "({got} as {}).{}",
                self.variant(*i, n),
                field(&api.enums[*i].variants[n].fields[k])
            ),
            _ => unreachable!(),
        }
    }
    fn check(&self, text: &mut Text, c: &str) {
        text.line(format!("check({c})"));
    }
    fn bind(&self, text: &mut Text, t: &Type, value: &str, global: bool) -> String {
        let name = text.fresh("item");
        let ty = self.kt.ty(t).expect("validated type");
        if global {
            text.globals += &format!("private var {name}: {}? = null\n", ty.trim_end_matches('?'));
            text.line(format!("{name} = {value}"));
            return format!("{name}!!");
        }
        text.line(format!("val {name}: {ty} = {value}"));
        name
    }
    fn is_none(&self, _: &Type, got: &str, is: bool) -> String {
        format!("{got} {} null", if is { "==" } else { "!=" })
    }
    fn none(&self, _: &Type) -> String {
        "null".into()
    }
    fn some(&self, _: &Type, got: &str) -> String {
        format!("{got}!!")
    }
    fn lend(&self, _: usize, h: &str) -> String {
        format!("{h}.asRef()")
    }
    fn lend_mut(&self, _: usize, h: &str) -> String {
        format!("{h}.asMut()")
    }
    fn change_plain(&self, v: &str) -> String {
        v.into()
    }
    fn free(&self, text: &mut Text, _: usize, h: &str) {
        text.line(format!("{h}.close()"));
    }
    fn view(&self, _: &mut Text, i: usize, v: &[u8]) -> String {
        format!("{}Ref.copyOf({})", self.kt.class(i), bytes(v))
    }
    fn view_numbers(&self, _: &mut Text, i: usize, items: &[String]) -> String {
        format!(
            "{}Ref.copyOf(longArrayOf({}))",
            self.kt.class(i),
            items.join(", ")
        )
    }
    fn view_mut(&self, text: &mut Text, _: usize, v: &[u8]) -> (String, String) {
        let name = text.fresh("buffer");
        text.line(format!(
            "val {name} = java.nio.ByteBuffer.allocateDirect({}).apply {{ put({}); flip() }}",
            v.len(),
            bytes(v)
        ));
        (
            format!("BytesMut.view({name})"),
            format!("BytesRef.view({name})"),
        )
    }
    fn is_bytes(&self, _: usize, got: &str, v: &[u8]) -> String {
        format!("{got}.copy().contentEquals({})", bytes(v))
    }
    fn len(&self, got: &str) -> String {
        format!("{got}.size.toInt()")
    }
    fn number(&self, _: usize, got: &str, n: usize) -> String {
        format!("{got}.get({n}L)")
    }
    fn call(
        &self,
        text: &mut Text,
        _: Option<&Type>,
        f: &Function,
        args: Vec<String>,
        answer: Answer,
    ) -> Result<Vec<String>> {
        self.called.borrow_mut().insert(f.path.join("::"));
        let call = format!("Bindings.{}({})", method(f), args.join(", "));
        if f.ok == Type::Unit && f.err.is_none() {
            text.line(call);
            return Ok(vec![]);
        }
        let v = text.fresh("v");
        text.line(format!("val {v} = {call}"));
        let got = match answer {
            Answer::None => {
                self.check(text, &format!("{v} == null"));
                return Ok(vec![]);
            }
            Answer::Some => format!("checkNotNull({v})"),
            Answer::Ok | Answer::Err => {
                let tag = if answer == Answer::Ok { "Ok" } else { "Err" };
                self.check(text, &format!("{v} is Outcome.{tag}"));
                if answer == Answer::Err {
                    return Ok(if f.err == Some(Type::Unit) {
                        vec![]
                    } else {
                        vec![format!("{v}.value")]
                    });
                }
                if f.ok == Type::Unit {
                    return Ok(vec![]);
                }
                format!("{v}.value")
            }
            Answer::Whole => v,
        };
        Ok(if f.is_group() || f.oks().len() > 1 {
            (0..f.oks().len()).map(|i| format!("{got}.v{i}")).collect()
        } else {
            vec![got]
        })
    }
    fn refused(&self, text: &mut Text, it: &Refused) -> Result<()> {
        let check = match it.misuse {
            Misuse::Moved => "refused(1)",
            Misuse::Borrowed => "refused(3)",
            Misuse::Outlived => "refused(6)",
            Misuse::Freed => "closed",
            _ => return Err("Kotlin can't write that".into()),
        };
        if it.misuse == Misuse::Freed {
            // Which does nothing.
            text.line(format!("{}.close()", it.handle));
        }
        self.called.borrow_mut().insert(it.function.path.join("::"));
        let wrong = match it.is_lent() {
            true => self.lend(0, &it.handle),
            false => it.handle.clone(),
        };
        let args = it.with(&wrong).join(", ");
        text.line(format!(
            "{check} {{ Bindings.{}({args}) }}",
            method(it.function)
        ));
        Ok(())
    }
    fn callback(&self, _: &mut Text, _: &Closure, _: Vec<Reply>) -> Result<(String, String)> {
        Err("no JNI callbacks".into())
    }
}
