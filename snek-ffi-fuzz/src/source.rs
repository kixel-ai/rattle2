//! Writes a case as the Rattle of a crate, and as the script of calls that its interpreter runs.

use crate::model::{
    Api, Arg, Call, Callee, Case, Class, Field, Function, Gives, Items, Misuse, Named, Op, Param,
    Refused, Shape, Ty, Value, Wrap, bits,
};
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// The texts that a function makes. C ends one at the zero, and others count something else than bytes.
pub const TEXTS: [&str; 6] = ["", "plain", "é", "a\0b", "日本 \u{1f600}", "\"\\\n"];

struct Writer<'a> {
    api: &'a Api,
    /// The helpers by name, so that each is there once.
    helpers: BTreeMap<String, String>,
}

/// Rattle's literal of a text.
fn quoted(text: &str) -> String {
    let inside: String = (text.chars())
        .map(|it| match it {
            '"' | '\\' => format!("\\{it}"),
            '\n' => "\\n".into(),
            '\0' => "\\0".into(),
            it => it.to_string(),
        })
        .collect();
    format!("\"{inside}\"")
}

fn list(all: impl IntoIterator<Item = String>) -> String {
    all.into_iter().collect::<Vec<_>>().join(", ")
}

impl Api {
    pub fn ty(&self, ty: &Ty) -> String {
        match ty {
            Ty::Unit => "()".into(),
            Ty::Bool => "bool".into(),
            Ty::Number(it) => (*it).into(),
            Ty::Float(it) => format!("MaybeNan<{it}>"),
            Ty::String => "String".into(),
            Ty::Option(it) => format!("Option<{}>", self.ty(it)),
            Ty::Tuple(all) => format!("({})", list(all.iter().map(|it| self.ty(it)))),
            Ty::Vec(it) => format!("Vec<{}>", self.ty(it)),
            Ty::Named(i) => self.types[*i].name.clone(),
            Ty::Object(it @ Class::Reader(_)) => format!("{}<'_>", it.name()),
            Ty::Object(it) => it.name(),
        }
    }

    fn param(&self, it: &Param) -> String {
        match it {
            Param::Own(it) => self.ty(it),
            Param::Ref(it) => format!("&{}", self.ty(it)),
            Param::Mut(it) => format!("&mut {}", self.ty(it)),
            Param::Str => "&str".into(),
            Param::OptionStr => "Option<&str>".into(),
            Param::Slice(it) => format!("&[{}]", self.ty(it)),
            Param::OptionSlice(it) => format!("Option<&[{}]>", self.ty(it)),
            Param::Bytes => "&mut [u8]".into(),
        }
    }

    /// The name of a type in that of a helper.
    fn key(&self, ty: &Ty) -> String {
        let text = self.ty(ty);
        let parts = text.split(|it: char| !it.is_ascii_alphanumeric());
        // `(u8, (u8, u8))` isn't `((u8, u8), u8)`.
        let depth: String = text
            .chars()
            .filter(|it| "()<>,".contains(*it))
            .map(|it| format!("{}", it as u32 % 10))
            .collect();
        let name = parts
            .filter(|it| !it.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        if depth.is_empty() {
            name
        } else {
            format!("{name}_{depth}")
        }
    }
}

impl Writer<'_> {
    /// An expression of the hash `h` and this value, which is behind a borrow.
    fn fold(&mut self, ty: &Ty, it: &str) -> String {
        let key = format!("fold_{}", self.api.key(ty));
        if !self.helpers.contains_key(&key) {
            self.helpers.insert(key.clone(), String::new());
            let body = self.fold_body(ty);
            let of = self.api.ty(ty);
            let text = format!("fn {key}(h: u64, it: &{of}) -> u64 {{\n{body}}}\n");
            self.helpers.insert(key.clone(), text);
        }
        format!("{key}(h, {it})")
    }

    fn fold_body(&mut self, ty: &Ty) -> String {
        match ty {
            Ty::Unit => "    mix(h, 1)\n".into(),
            Ty::Bool => "    mix(h, if *it { 2 } else { 3 })\n".into(),
            Ty::Number(it) => match bits(it) {
                (128, true) => "    let n = if *it < 0 { (-(*it + 1)) as u128 } else { *it as u128 };\n    mix(mix(mix(h, if *it < 0 { 1 } else { 0 }), (n & 0xffff_ffff_ffff_ffff) as u64), (n >> 64) as u64)\n".into(),
                (128, false) => "    mix(mix(h, (*it & 0xffff_ffff_ffff_ffff) as u64), (*it >> 64) as u64)\n".into(),
                (_, true) => "    if *it < 0 { mix(mix(h, 1), (-(*it + 1)) as u64) } else { mix(mix(h, 0), *it as u64) }\n".into(),
                (_, false) => "    mix(h, *it as u64)\n".into(),
            },
            Ty::Float(_) => "    mix(h, it.to_bits() as u64)\n".into(),
            Ty::String => "    fold_text(h, it.as_str())\n".into(),
            Ty::Option(inner) => {
                let some = self.fold(inner, "it");
                format!("    match it {{\n        None => mix(h, 4),\n        Some(it) => mix({some}, 5),\n    }}\n")
            }
            Ty::Vec(inner) => {
                let one = self.fold(inner, "it");
                format!("    let mut h = mix(h, it.len() as u64);\n    for it in it.iter() {{ h = {one}; }}\n    h\n")
            }
            Ty::Tuple(all) => {
                let mut out = String::from("    let mut h = h;\n");
                for (n, ty) in all.iter().enumerate() {
                    let _ = writeln!(out, "    h = {};", self.fold(ty, &format!("&it.{n}")));
                }
                out + "    h\n"
            }
            Ty::Object(Class::Cell) => "    mix(h, it.n.get())\n".into(),
            Ty::Object(_) => "    mix(h, it.digest())\n".into(),
            Ty::Named(i) => {
                let api = self.api;
                match &api.types[*i].shape {
                    Shape::Struct(all) => {
                        let mut out = String::from("    let mut h = h;\n");
                        for it in all {
                            let _ = writeln!(out, "    h = {};", self.fold(&it.ty, &format!("&it.{}", it.name)));
                        }
                        out + "    h\n"
                    }
                    Shape::Enum(all) => {
                        let name = &api.types[*i].name;
                        let mut out = String::from("    match it {\n");
                        for (n, (variant, fields)) in all.iter().enumerate() {
                            let names: Vec<String> = (0..fields.len()).map(|it| format!("v{it}")).collect();
                            let _ = write!(out, "        {name}::{variant}{} => {{ let mut h = mix(h, {n}); ", pattern(fields, &names));
                            for (it, value) in fields.iter().zip(&names) {
                                let _ = write!(out, "h = {}; ", self.fold(&it.ty, value));
                            }
                            out += "h }\n";
                        }
                        out + "    }\n"
                    }
                }
            }
        }
    }

    /// An expression that makes a value of the number that this is.
    fn make(&mut self, ty: &Ty, from: &str) -> String {
        let key = format!("make_{}", self.api.key(ty));
        if !self.helpers.contains_key(&key) {
            self.helpers.insert(key.clone(), String::new());
            let body = self.make_body(ty);
            let of = self.api.ty(ty);
            let text = format!("fn {key}(h: u64) -> {of} {{\n{body}}}\n");
            self.helpers.insert(key.clone(), text);
        }
        format!("{key}({from})")
    }

    fn make_body(&mut self, ty: &Ty) -> String {
        let nth = |n: usize| format!("mix(h, {})", n + 11);
        match ty {
            Ty::Unit => "    ()\n".into(),
            Ty::Bool => "    h & 1 == 1\n".into(),
            Ty::Number(it) => match self.api.used_bits(it) {
                (128, false) => "    ((h as u128) << 64) | (mix(h, 9) as u128)\n".into(),
                (128, true) => "    let n = ((h >> 1) as i128) * 0x1_0000_0000_0000_0000 + (mix(h, 9) as i128);\n    if h & 1 == 1 { -n - 1 } else { n }\n".into(),
                (bits, false) => format!("    (h & {}) as {it}\n", u64::MAX >> (64 - bits)),
                (bits, true) => format!("    let n = ((h >> 1) & {}) as {it};\n    if h & 1 == 1 {{ -n - 1 }} else {{ n }}\n", (u64::MAX >> 1) >> (64 - bits)),
            },
            Ty::Float(it @ "f32") => format!("    MaybeNan::<{it}>::new(((h & 0xffff) as i32 - 40000) as {it} / 8.0)\n"),
            Ty::Float(it) => format!("    MaybeNan::<{it}>::new(((h & 0xffff_ffff) as i64 - 3000000000) as {it} / 8.0)\n"),
            Ty::String => {
                let arms: String = (TEXTS.iter().enumerate().skip(1)).map(|(n, it)| format!("        {n} => {},\n", quoted(it))).collect();
                format!("    String::from(match h % {} {{\n{arms}        _ => \"\",\n    }})\n", TEXTS.len())
            }
            Ty::Option(inner) => format!("    if h & 1 == 0 {{ None }} else {{ Some({}) }}\n", self.make(inner, "mix(h, 7)")),
            Ty::Vec(inner) => {
                let one = self.make(inner, "mix(h, all.len() as u64)");
                format!("    let mut all = Vec::new();\n    while (all.len() as u64) < h % 4 {{ let it = {one}; all.push(it); }}\n    all\n")
            }
            Ty::Tuple(all) => {
                let all = all.iter().enumerate().map(|(n, it)| self.make(it, &nth(n)));
                format!("    ({})\n", list(all.collect::<Vec<_>>()))
            }
            Ty::Object(it @ Class::Handle(_)) => format!("    {}::made(h)\n", it.name()),
            Ty::Object(_) => "    C0::new(h)\n".into(),
            Ty::Named(i) => {
                let api = self.api;
                let name = &api.types[*i].name;
                let mut fields = |all: &[Field]| -> Vec<String> {
                    all.iter().enumerate().map(|(n, it)| self.make(&it.ty, &nth(n))).collect()
                };
                match &api.types[*i].shape {
                    Shape::Struct(all) => format!("    {name}{}\n", filled(all, &fields(all))),
                    Shape::Enum(all) => {
                        let mut out = format!("    match h % {} {{\n", all.len());
                        for (n, (variant, of)) in all.iter().enumerate() {
                            let at = if n + 1 == all.len() { "_".into() } else { n.to_string() };
                            let _ = writeln!(out, "        {at} => {name}::{variant}{},", filled(of, &fields(of)));
                        }
                        out + "    }\n"
                    }
                }
            }
        }
    }

    fn function(&mut self, i: usize, it: &Function) -> String {
        let params = list(
            it.params
                .iter()
                .map(|(name, ty)| format!("{name}: {}", self.api.param(ty))),
        );
        let ok = self.api.ty(&it.ok);
        let gives = match it.wrap {
            Wrap::Whole => ok,
            Wrap::Option => format!("Option<{ok}>"),
            Wrap::Result => format!("Result<{ok}, {}>", self.api.ty(&it.err)),
            Wrap::Pair => format!("({ok}, u64)"),
        };
        let mut out = format!(
            "pub fn f{i}({params}) -> {gives} {{\n    let mut h: u64 = {};\n",
            i + 1
        );
        for (name, param) in &it.params {
            let fold = match param {
                Param::Own(ty) => self.fold(ty, &format!("&{name}")),
                Param::Ref(ty) => self.fold(ty, name),
                Param::Mut(ty) => self.fold(ty, &format!("&*{name}")),
                Param::Str => format!("fold_text(h, {name})"),
                Param::OptionStr => format!(
                    "match {name} {{ None => mix(h, 4), Some(it) => mix(fold_text(h, it), 5) }}"
                ),
                Param::Slice(ty) => {
                    let one = self.fold(ty, "it");
                    let _ = writeln!(
                        out,
                        "    h = mix(h, {name}.len() as u64);\n    for it in {name}.iter() {{ h = {one}; }}"
                    );
                    continue;
                }
                Param::OptionSlice(ty) => {
                    let one = self.fold(ty, "it");
                    let _ = writeln!(
                        out,
                        "    if let Some(all) = {name} {{\n        h = mix(h, all.len() as u64);\n        for it in all.iter() {{ h = {one}; }}\n    }}"
                    );
                    continue;
                }
                Param::Bytes => {
                    let _ = writeln!(
                        out,
                        "    h = mix(h, {name}.len() as u64);\n    for it in {name}.iter() {{ h = mix(h, *it as u64); }}"
                    );
                    continue;
                }
            };
            let _ = writeln!(out, "    h = {fold};");
        }
        // After all are read, so that a change of one that goes to another shows.
        for (n, (name, param)) in it.params.iter().enumerate() {
            match param {
                Param::Bytes => {
                    let _ = writeln!(
                        out,
                        "    for i in 0..{name}.len() {{ {name}[i] = {name}[i] ^ (mix(h, i as u64 + {n}) & 255) as u8; }}"
                    );
                }
                Param::Mut(Ty::Object(Class::Handle(_))) => {
                    let _ = writeln!(out, "    {name}.changed(h);");
                }
                Param::Mut(ty) => {
                    let made = self.make(ty, &format!("mix(h, {})", n + 40));
                    let _ = writeln!(out, "    *{name} = {made};");
                }
                _ => {}
            }
        }
        let ok = match it.echo {
            Some(at) => it.params[at].0.clone(),
            None => self.make(&it.ok, "mix(h, 21)"),
        };
        let done = match it.wrap {
            Wrap::Whole => ok,
            Wrap::Option => format!("if h & 6 == 0 {{ None }} else {{ Some({ok}) }}"),
            Wrap::Result => format!(
                "if h & 6 == 0 {{ Err({}) }} else {{ Ok({ok}) }}",
                self.make(&it.err, "mix(h, 22)")
            ),
            Wrap::Pair => format!("({ok}, h)"),
        };
        out + &format!("    {done}\n}}\n\n")
    }
}

/// The fields of a struct or a variant in a pattern, each with a name.
fn pattern(fields: &[Field], names: &[String]) -> String {
    match fields.first() {
        None => String::new(),
        Some(it) if it.name.is_empty() => format!("({})", names.join(", ")),
        Some(_) => format!(
            " {{ {} }}",
            list(
                fields
                    .iter()
                    .zip(names)
                    .map(|(it, name)| format!("{}: {name}", it.name))
            )
        ),
    }
}

/// The same with a value of each.
fn filled(fields: &[Field], values: &[String]) -> String {
    pattern(fields, values)
}

fn definition(api: &Api, it: &Named) -> String {
    let own: &[&str] = if it.is_copy {
        &["Clone", "Copy"]
    } else {
        &["Drop", "Clone"]
    };
    let derives = list(own.iter().chain(&it.derives).map(|it| it.to_string()));
    let name = &it.name;
    let fields = |all: &[Field], access: &str| match all.first() {
        None => String::new(),
        Some(it) if it.name.is_empty() => {
            format!("({})", list(all.iter().map(|it| api.ty(&it.ty))))
        }
        Some(_) => format!(
            " {{ {} }}",
            list(
                all.iter()
                    .map(|it| format!("{access}{}: {}", it.name, api.ty(&it.ty)))
            )
        ),
    };
    match &it.shape {
        Shape::Struct(all) => format!(
            "#[derive({derives})]\npub struct {name}{}\n\n",
            fields(all, "pub ")
        ),
        Shape::Enum(all) => {
            let all: String = all
                .iter()
                .map(|(name, of)| format!("    {name}{},\n", fields(of, "")))
                .collect();
            format!("#[derive({derives})]\npub enum {name} {{\n{all}}}\n\n")
        }
    }
}

/// A handle and its reader, with the methods that some call uses.
fn handle(i: usize, api: &Api, uses: &BTreeSet<Callee>) -> String {
    let (name, reader) = (Class::Handle(i).name(), Class::Reader(i).name());
    let has = |it: fn(usize) -> Callee| uses.contains(&it(i));
    let items = api.handles[i];
    let (own, lent, one) = match items {
        Items::Number(it) => (format!("Vec<{it}>"), format!("[{it}]"), it.to_string()),
        Items::Text => ("String".into(), "str".into(), "&str".into()),
    };
    let (to_owned, as_lent, append, digest) = match items {
        Items::Number("u8") => (
            "items.to_vec()",
            "as_slice()",
            "self.items.extend_from_slice(items.as_slice());",
            "for it in self.items.iter() { h = mix(h, *it as u64); }",
        ),
        Items::Number(_) => (
            "items.to_vec()",
            "as_slice()",
            "for it in items.iter() { self.items.push(*it); }",
            "for it in self.items.iter() { h = mix(h, *it as u64); }",
        ),
        Items::Text => (
            "String::from(items)",
            "as_str()",
            "self.items.push_str(items.as_str());",
            "h = fold_text(h, self.items.as_str());",
        ),
    };
    let push = if items == Items::Text {
        "push_str"
    } else {
        "push"
    };
    let made = match items {
        Items::Number(it) => format!(
            "let mut items = Vec::new();\n        while (items.len() as u64) < h % 5 {{ let it = (mix(h, items.len() as u64) & {}) as {it}; items.push(it); }}",
            u64::MAX >> (64 - api.used_bits(it).0)
        ),
        Items::Text => "let items = String::from(if h & 1 == 0 { \"\" } else { \"é\" });".into(),
    };
    let mut out = format!(
        "#[derive(Drop)]\npub struct {name} {{\n    items: {own},\n    n: u64,\n}}\n\nimpl {name} {{\n    \
         fn digest(&self) -> u64 {{\n        let mut h = mix(self.n, 77);\n        {digest}\n        h\n    }}\n    \
         fn changed(&mut self, h: u64) {{ self.n = h; }}\n    \
         fn made(h: u64) -> {name} {{\n        {made}\n        {name} {{ items, n: h }}\n    }}\n"
    );
    let mut method = |is_there: bool, text: String| {
        if is_there {
            out += &format!("    pub fn {text}\n");
        }
    };
    method(
        has(Callee::New),
        format!("new(items: &{lent}, n: u64) -> {name} {{ {name} {{ items: {to_owned}, n }} }}"),
    );
    method(
        has(Callee::Len),
        "len(&self) -> u64 { self.digest() }".into(),
    );
    method(
        has(Callee::Push),
        format!("push(&mut self, item: {one}) {{ self.items.{push}(item); }}"),
    );
    method(
        has(Callee::Items),
        format!("items(&self) -> &{lent} {{ self.items.{as_lent} }}"),
    );
    method(
        has(Callee::Find),
        format!(
            "find(&self, is_there: bool) -> Option<&{lent}> {{ if is_there {{ Some(self.items.{as_lent}) }} else {{ None }} }}"
        ),
    );
    method(
        has(Callee::Fork),
        format!(
            "fork(&self, is_there: bool) -> Option<{name}> {{ if is_there {{ Some({name}::made(self.digest())) }} else {{ None }} }}"
        ),
    );
    method(
        has(Callee::Append),
        format!(
            "append(&mut self, other: {name}) {{ let {name} {{ items, n }} = other; {append} self.n = mix(self.n, n); }}"
        ),
    );
    method(
        has(Callee::Finish),
        format!("finish(self) -> {own} {{ let {name} {{ items, .. }} = self; items }}"),
    );
    method(
        has(Callee::Reader),
        format!("reader(&self) -> {reader}<'_> {{ {reader} {{ rest: self.items.{as_lent} }} }}"),
    );
    out += "}\n\n";
    if !has(Callee::Reader) {
        return out;
    }
    let _ = write!(
        out,
        "#[derive(Drop)]\npub struct {reader}<'a> {{ rest: &'a {lent} }}\n\nimpl<'a> {reader}<'a> {{\n    \
         pub fn from_parts(rest: &'a {lent}) -> {reader}<'a> {{ {reader} {{ rest }} }}\n    \
         pub fn into_parts(self) -> &'a {lent} {{ self.rest }}\n"
    );
    if has(Callee::Next) {
        let _ = writeln!(
            out,
            "    pub fn next(&mut self) -> Option<{one}> {{ let (first, rest) = self.rest.split_first()?; self.rest = rest; Some(*first) }}"
        );
    }
    if has(Callee::Rest) {
        let _ = writeln!(out, "    pub fn rest(&self) -> &'a {lent} {{ self.rest }}");
    }
    out += "}\n\n";
    if has(Callee::Sum) {
        let _ = writeln!(
            out,
            "pub fn sum{i}(reader: {reader}<'_>, n: u8) -> u64 {{ let mut h = mix(n as u64, 5); for it in reader.rest.iter() {{ h = mix(h, *it as u64); }} h }}\n"
        );
    }
    out
}

impl Case {
    /// The types, handles and functions that some call uses.
    fn used(&self) -> (BTreeSet<usize>, BTreeSet<Class>, BTreeSet<Callee>) {
        let callees = self.callees();
        let (mut types, mut classes) = (BTreeSet::new(), BTreeSet::new());
        let mut see = |it: &Ty| match it {
            Ty::Named(i) => {
                types.insert(*i);
            }
            Ty::Object(it) => {
                classes.insert(*it);
            }
            _ => {}
        };
        for it in &callees {
            let own = self.api.signature(*it);
            for (_, param) in &own.params {
                param
                    .item()
                    .into_iter()
                    .for_each(|it| self.api.visit(it, &mut see));
            }
            if let Gives::Value(it) = &own.ok {
                self.api.visit(it, &mut see);
            }
            self.api.visit(&own.err, &mut see);
        }
        (types, classes, callees)
    }

    /// The files of the crate, by their paths in it.
    pub fn files(&self) -> Vec<(String, String)> {
        let (types, classes, callees) = self.used();
        let mut writer = Writer {
            api: &self.api,
            helpers: BTreeMap::new(),
        };
        let mut own = String::from(
            "//! Written by snek-ffi-fuzz.\n#![allow(unused)]\n\nuse std::cell::Cell;\nuse std::num::MaybeNan;\n\n",
        );
        for i in &types {
            own += &definition(&self.api, &self.api.types[*i]);
        }
        let mut handles: BTreeSet<usize> = BTreeSet::new();
        for it in &classes {
            match it {
                Class::Handle(i) | Class::Reader(i) => {
                    handles.insert(*i);
                }
                Class::Cell => {
                    own += "#[derive(Drop)]\npub struct C0 { n: Cell<u64> }\n\nimpl C0 {\n    pub fn new(n: u64) -> C0 { C0 { n: Cell::new(n) } }\n";
                    if callees.contains(&Callee::CellAdd) {
                        own += "    pub fn add(&self, by: u32) -> u64 { let n = mix(self.n.get(), by as u64); self.n.set(n); n }\n";
                    }
                    own += "}\n\n";
                }
            }
        }
        for i in &handles {
            own += &handle(*i, &self.api, &callees);
        }
        for it in &callees {
            if let Callee::Free(i) = it {
                own += &writer.function(*i, &self.api.functions[*i]);
            }
        }
        own += "fn mix(h: u64, it: u64) -> u64 {\n    let h = (h ^ it).wrapping_mul(0x9e37_79b9_7f4a_7c15);\n    h ^ (h >> 29)\n}\n\
                fn fold_text(h: u64, it: &str) -> u64 {\n    let mut h = mix(h, it.len() as u64);\n    for it in it.as_bytes().iter() { h = mix(h, *it as u64); }\n    h\n}\n";
        own.extend(writer.helpers.into_values());

        let head = "#![targets(\"x86_64-linux\")]\n";
        vec![
            ("snek.toml".into(), self.manifest(&callees)),
            ("src/lib.rt".into(), format!("{head}\npub mod api;\n")),
            (
                "src/main.rt".into(),
                format!(
                    "{head}\npub mod api;\nmod calls;\n\n#[partial]\n#[unconfined]\nfn {}() {{\n    record::print(&calls::script());\n}}\n\nfn main() {{}}\n",
                    crate::rattle::RECORDED
                ),
            ),
            ("src/api.rt".into(), own),
            ("src/calls.rt".into(), self.calls(&types, &classes)),
        ]
    }

    /// The script that records every call.
    fn calls(&self, types: &BTreeSet<usize>, classes: &BTreeSet<Class>) -> String {
        let mut out = String::from(
            "#![allow(unused)]\n\nuse crate::api::*;\nuse record::{Log, Show, call, shown};\nuse std::num::MaybeNan;\n\nstruct Here;\n\n",
        );
        for it in ["f32", "f64"] {
            let _ = writeln!(
                out,
                "impl Show<Here> for MaybeNan<{it}> {{\n    fn show(&self, log: &mut Log<Here>) {{ self.to_bits().show(log); }}\n}}"
            );
        }
        for it in classes {
            let life = if matches!(it, Class::Reader(_)) {
                "<'a>"
            } else {
                ""
            };
            let _ = writeln!(out, "shown! {{ hidden {}{life} }}", it.name());
        }
        for i in types {
            let it = &self.api.types[*i];
            let fields = |all: &[Field]| match all {
                [] => String::new(),
                [one] if one.name.is_empty() => "(it)".into(),
                all if all[0].name.is_empty() => {
                    format!("[{}]", list((0..all.len()).map(|n| format!("v{n}"))))
                }
                all => format!(" {{ {} }}", list(all.iter().map(|it| it.name.clone()))),
            };
            let (kind, all) = match &it.shape {
                Shape::Struct(all) => ("struct", format!("{}{}", it.name, fields(all))),
                Shape::Enum(all) => {
                    let all = all.iter().map(|(name, of)| format!("{name}{}", fields(of)));
                    ("enum", format!("{} {{ {} }}", it.name, list(all)))
                }
            };
            let _ = writeln!(out, "shown! {{ {kind} {all} }}");
        }
        out += "\n#[partial]\npub fn script() -> String {\n    let mut log: Log<Here> = Log::empty();\n    run(&mut log);\n    log.into_text()\n}\n\n#[partial]\nfn run(log: &mut Log<Here>) {\n";
        for op in self.whole() {
            match op {
                Op::Call { id, call, .. } => out += &self.call(id, &call),
                Op::Drop { id, .. } => {
                    let _ = writeln!(out, "    log.drops(\"o{id}\");\n    drop(o{id});");
                }
                Op::Refused(_) => {}
            }
        }
        out + "}\n"
    }

    fn call(&self, id: usize, call: &Call) -> String {
        let (mut out, mut args, mut after) = (String::new(), Vec::new(), Vec::new());
        let signature = self.api.signature(call.callee);
        for (n, ((_, param), arg)) in signature.params.iter().zip(&call.args).enumerate() {
            let access = match param {
                Param::Ref(_) => "&",
                Param::Mut(_) | Param::Bytes => "&mut ",
                _ => "",
            };
            match arg {
                Arg::Object(it) => {
                    let own = match param {
                        Param::Own(Ty::Option(_)) => format!("Some(o{it})"),
                        _ => format!("{access}o{it}"),
                    };
                    args.push(format!("log.object(\"o{it}\", {own})"));
                }
                Arg::Value(value) => {
                    let own = self.api.argument(param, value);
                    if matches!(param, Param::Mut(_) | Param::Bytes) {
                        let _ = writeln!(out, "    let mut c{id}_{n} = {own};");
                        args.push(format!("&mut c{id}_{n}"));
                        after.push(format!("c{id}_{n}"));
                    } else {
                        args.push(own);
                    }
                }
            }
        }
        let after = if after.is_empty() {
            String::new()
        } else {
            format!("; {}", after.join(", "))
        };
        let made = format!(
            "call!(log, {}({}){after})",
            call.callee.name(),
            args.join(", ")
        );
        let Some(class) = self.api.gives(call) else {
            return out + &format!("    let _ = {made};\n");
        };
        let _ = writeln!(out, "    log.gives(\"o{id}\");");
        let pattern = match signature.wrap {
            Wrap::Whole => format!("let mut o{id} = {made};"),
            Wrap::Option => {
                format!("let mut o{id} = match {made} {{ Some(it) => it, None => return }};")
            }
            Wrap::Pair => format!("let (mut o{id}, _) = {made};"),
            // Which of the two it is isn't known here.
            Wrap::Result => format!("let _ = {made};"),
        };
        let _ = class;
        out + &format!("    {pattern}\n")
    }

    /// The `snek.toml` of a crate that exports these.
    pub fn manifest(&self, callees: &BTreeSet<Callee>) -> String {
        let exports = callees.iter().map(|it| format!("{:?}", it.path()));
        // Of each value that borrows, what it is made of.
        let mut readers = BTreeSet::new();
        for it in callees {
            let signature = self.api.signature(*it);
            let given = signature.params.iter().filter_map(|it| it.1.class());
            let gives = match signature.ok {
                Gives::Value(Ty::Object(it)) => Some(it),
                _ => None,
            };
            readers.extend(
                given
                    .chain(gives)
                    .filter(|it| matches!(it, Class::Reader(_))),
            );
        }
        let parts = readers.iter().filter_map(|it| match it {
            Class::Reader(i) => match self.api.handles[*i] {
                Items::Number(of) => Some(format!("\"fuzzed::api::{}\" = \"{of}\"", it.name())),
                Items::Text => None,
            },
            _ => None,
        });
        format!(
            "deps = []\n\n[rs]\nexports = [{}]\n\n[ffi]\nparts = {{ {} }}\n",
            list(exports),
            list(parts)
        )
    }

    /// What every language replays: the lines that the interpreter wrote, with the calls between them that have to be refused.
    pub fn replayed(&self, answers: &str) -> Result<Vec<Json>, crate::Error> {
        let mut lines = answers.lines();
        let mut next = || -> Result<Json, crate::Error> {
            let line = lines.next().ok_or("the interpreter wrote too few lines")?;
            let mut it: Json = serde_json::from_str(line)
                .map_err(|it| format!("{it} in what the interpreter wrote: {line}"))?;
            // JavaScript compares the text, with its fields in this order.
            it["line"] = json!(line);
            Ok(it)
        };
        let kept = self.kept();
        let mut all = Vec::new();
        for op in self.whole() {
            let then =
                |all: &[Refused]| Json::Array(all.iter().map(|it| self.refused(it)).collect());
            all.push(match &op {
                Op::Call {
                    id, then: refused, ..
                } => {
                    let mut line = next()?;
                    if kept.contains(id) {
                        line["keep"] = json!(format!("o{id}"));
                    }
                    if !refused.is_empty() {
                        line["then"] = then(refused);
                    }
                    line
                }
                Op::Drop { then: refused, .. } => {
                    let mut line = next()?;
                    if !refused.is_empty() {
                        line["then"] = then(refused);
                    }
                    line
                }
                Op::Refused(it) => self.refused(it),
            });
        }
        match lines.next() {
            Some(it) => Err(format!("the interpreter wrote one line too many: {it}").into()),
            None => Ok(all),
        }
    }

    fn refused(&self, it: &Refused) -> Json {
        let params = self.api.signature(it.call.callee).params;
        let args = params
            .iter()
            .zip(&it.call.args)
            .enumerate()
            .map(|(n, ((_, param), arg))| match arg {
                _ if n == it.at && matches!(it.misuse, Misuse::Null | Misuse::Tag) => Json::Null,
                Arg::Object(it) => json!({ "object": format!("o{it}") }),
                Arg::Value(value) => match param {
                    Param::Slice(ty) | Param::OptionSlice(ty) => {
                        self.api.json(&Ty::Vec(Box::new(ty.clone())), value)
                    }
                    Param::Bytes => self.api.json(&Ty::Vec(Box::new(Ty::Number("u8"))), value),
                    Param::Str | Param::OptionStr => self.api.json(&Ty::String, value),
                    it => it.ty().map_or(Json::Null, |ty| self.api.json(ty, value)),
                },
            });
        json!({ "misuse": it.misuse.word(), "call": it.call.callee.name(), "at": it.at, "args": args.collect::<Vec<_>>() })
    }
}

impl Api {
    /// The expression of an argument that is a value, without the `&mut` of one.
    fn argument(&self, param: &Param, value: &Value) -> String {
        let slice = |ty: &Ty, value: &Value| match value {
            Value::All(all) if all.is_empty() => format!("(&[] as &[{}])", self.ty(ty)),
            Value::All(all) => format!(
                "(&[{}] as &[{}])",
                list(all.iter().map(|it| self.value(ty, it))),
                self.ty(ty)
            ),
            _ => "None".into(),
        };
        match (param, value) {
            (Param::Ref(ty), _) => format!("&{}", self.value(ty, value)),
            (Param::Own(ty) | Param::Mut(ty), _) => self.value(ty, value),
            (Param::Str, Value::Text(it)) => quoted(it),
            (Param::OptionStr, Value::Text(it)) => format!("Some({})", quoted(it)),
            (Param::Str | Param::OptionStr, _) => "None::<&str>".into(),
            (Param::Slice(ty), _) => slice(ty, value),
            (Param::OptionSlice(ty), Value::All(_)) => format!("Some({})", slice(ty, value)),
            (Param::OptionSlice(ty), _) => format!("None::<&[{}]>", self.ty(ty)),
            (Param::Bytes, Value::All(all)) if !all.is_empty() => {
                format!(
                    "[{}]",
                    list(all.iter().map(|it| self.value(&Ty::Number("u8"), it)))
                )
            }
            (Param::Bytes, _) => "[0u8; 0]".into(),
        }
    }

    /// Rattle's expression of a value.
    fn value(&self, ty: &Ty, value: &Value) -> String {
        let fields = |all: &[Field], values: &[Value]| {
            let values: Vec<String> = all
                .iter()
                .zip(values)
                .map(|(it, value)| self.value(&it.ty, value))
                .collect();
            filled(all, &values)
        };
        match (ty, value) {
            (Ty::Bool, Value::Bool(it)) => it.to_string(),
            // The least one has no positive.
            (Ty::Number(of), Value::Number(it)) => match it.strip_prefix('-') {
                Some(_)
                    if it
                        .parse::<i128>()
                        .is_ok_and(|it| it == i128::MIN >> (128 - bits(of).0)) =>
                {
                    format!("{of}::MIN")
                }
                Some(digits) => format!("(-{digits}{of})"),
                None => format!("{it}{of}"),
            },
            (Ty::Float(of), Value::Number(it)) => {
                format!("MaybeNan::<{of}>::new({of}::from_bits({it}))")
            }
            (Ty::String, Value::Text(it)) => format!("String::from({})", quoted(it)),
            (Ty::Option(of), Value::None) => format!("None::<{}>", self.ty(of)),
            (Ty::Option(of), Value::Some(it)) => format!("Some({})", self.value(of, it)),
            (Ty::Tuple(types), Value::All(all)) => format!(
                "({})",
                list(types.iter().zip(all).map(|(ty, it)| self.value(ty, it)))
            ),
            (Ty::Vec(of), Value::All(all)) if all.is_empty() => {
                format!("Vec::<{}>::new()", self.ty(of))
            }
            (Ty::Vec(of), Value::All(all)) => {
                format!("vec![{}]", list(all.iter().map(|it| self.value(of, it))))
            }
            (Ty::Named(i), _) => {
                let it = &self.types[*i];
                match (&it.shape, value) {
                    (Shape::Struct(all), Value::All(values)) => {
                        format!("{}{}", it.name, fields(all, values))
                    }
                    (Shape::Enum(all), Value::Variant(n, values)) => {
                        format!("{}::{}{}", it.name, all[*n].0, fields(&all[*n].1, values))
                    }
                    _ => "()".into(),
                }
            }
            _ => "()".into(),
        }
    }

    /// The same as the recorder writes it.
    fn json(&self, ty: &Ty, value: &Value) -> Json {
        let named = |all: &[Field], values: &[Value]| {
            let each = all
                .iter()
                .zip(values)
                .map(|(it, value)| (it.name.clone(), self.json(&it.ty, value)));
            match all {
                [one] if one.name.is_empty() => self.json(&one.ty, &values[0]),
                [one, ..] if one.name.is_empty() => Json::Array(each.map(|it| it.1).collect()),
                _ => Json::Object(each.collect()),
            }
        };
        match (ty, value) {
            (Ty::Bool, Value::Bool(it)) => json!(it),
            (Ty::Number(of), Value::Number(it)) if bits(of).0 < 64 => {
                serde_json::from_str(it).unwrap_or(Json::Null)
            }
            (Ty::Float("f32"), Value::Number(it)) => serde_json::from_str(it).unwrap_or(Json::Null),
            (_, Value::Number(it) | Value::Text(it)) => json!(it),
            (Ty::Option(of), Value::Some(it)) => match self.json(of, it) {
                it if matches!(**of, Ty::Option(_) | Ty::Unit) => json!({ "Some": it }),
                it => it,
            },
            (Ty::Vec(of), Value::All(all)) if **of == Ty::Number("u8") => {
                let digits = all.iter().map(|it| match it {
                    Value::Number(it) => format!("{:02x}", it.parse::<u8>().unwrap_or(0)),
                    _ => String::new(),
                });
                json!(digits.collect::<String>())
            }
            (Ty::Vec(of), Value::All(all)) => all.iter().map(|it| self.json(of, it)).collect(),
            (Ty::Tuple(types), Value::All(all)) => types
                .iter()
                .zip(all)
                .map(|(ty, it)| self.json(ty, it))
                .collect(),
            (Ty::Named(i), Value::All(values)) => match &self.types[*i].shape {
                Shape::Struct(all) => named(all, values),
                Shape::Enum(_) => Json::Null,
            },
            (Ty::Named(i), Value::Variant(n, values)) => match &self.types[*i].shape {
                Shape::Enum(all) if values.is_empty() => json!(all[*n].0),
                Shape::Enum(all) => json!({ all[*n].0.as_str(): named(&all[*n].1, values) }),
                Shape::Struct(_) => Json::Null,
            },
            _ => Json::Null,
        }
    }
}
