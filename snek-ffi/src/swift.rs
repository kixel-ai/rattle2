//! Swift over the C ABI. As in rust2, each owner is noncopyable. The C ABI checks
//! each borrow, and only a hold lets Swift open one as a Span. Only tested.

use crate::abi::{Abi, Ty};
use crate::ir::{Access, Arg, Field, Form, Function, Int, Type};
use crate::name::{escape, member};
use std::collections::BTreeSet;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// The Swift source and the Clang module for the header in [`crate::files`].
pub fn files(lib: &crate::Library) -> Result<crate::Files> {
    if lib.api.crates.len() > 1 {
        return Err("Swift does not yet support a library of several crates".into());
    }
    let abi = Abi::new(&lib.api, &lib.name)?;
    let p = &abi.prefix;
    let contract = crate::header::header(&abi).contract;
    let mut out = include_str!("swift/runtime.swift")
        .replace("PREFIX", p)
        .replace("UPPER", &p.to_uppercase())
        .replace("CONTRACT_VALUE", &format!("0x{contract:016x}"));
    Names(&abi).write(&mut out)?;
    Ok(vec![
        (format!("swift/{p}.swift"), out),
        (
            "swift/module.modulemap".into(),
            format!("module C_{p} {{\n    header \"../include/{p}.h\"\n    export *\n}}\n"),
        ),
    ])
}

#[derive(Clone, Copy)]
pub struct Names<'a>(pub &'a Abi<'a>);

fn list(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

fn named(path: &[String]) -> String {
    match path[1..].join("_").as_str() {
        "String" => "SnekString".into(),
        name => name.into(),
    }
}

pub fn field(f: &Field) -> String {
    format!("`{}`", escape(&f.name))
}

impl Names<'_> {
    pub fn class(self, i: usize) -> String {
        named(&self.0.api.objects[i].path)
    }

    fn span(self, i: usize) -> bool {
        let form = &self.0.api.objects[i].form;
        *form == Form::String || form.block().is_some()
    }

    pub fn ty(self, t: &Type) -> Result<String> {
        let abi = self.0;
        Ok(match t {
            Type::Unit => "Void".into(),
            Type::Int(Int::Usize) => "UInt".into(),
            Type::Int(Int::Isize) => "Int".into(),
            Type::Int(i) => format!(
                "{}Int{}",
                if i.rust().starts_with('u') { "U" } else { "" },
                &i.rust()[1..]
            ),
            Type::Bool => "Bool".into(),
            Type::Record(i) => named(&abi.api.records[*i].path),
            Type::Enum(i) => named(&abi.api.enums[*i].path),
            Type::Object(i) | Type::Slice(i) => self.class(*i),
            Type::Option(it) if **it == Type::Unit => return Err("Swift has no Option<()>".into()),
            Type::Option(it) => format!("{}?", self.ty(it)?),
            Type::Ref(_, it) => match abi.ty(t) {
                Ty::Ref(i) => self.class(i) + "Ref",
                Ty::Mut(i) => self.class(i) + "Mut",
                Ty::InOut(_) => return Err("Swift has no mutable borrow of a plain value".into()),
                _ => self.ty(it)?,
            },
            Type::Tuple(all) if t.is_plain() && (all.len() < 2 || all.contains(&Type::Unit)) => {
                return Err(format!("unsupported Swift tuple {t:?}"));
            }
            Type::Tuple(all) => {
                let parts = all
                    .iter()
                    .map(|it| self.ty(it))
                    .collect::<Result<Vec<_>>>()?
                    .join(", ");
                if t.is_plain() {
                    format!("({parts})")
                } else {
                    format!("Parts{}<{parts}>", all.len())
                }
            }
            Type::Closure(_) => return Err("Swift does not support callbacks".into()),
            _ => return Err(format!("Swift has no binding for {t:?}")),
        })
    }

    fn lower(self, t: &Type, v: &str) -> String {
        match self.0.ty(t) {
            Ty::Int(Int::Usize) => format!("Int(bitPattern: {v})"),
            Ty::Struct(c) if matches!(t.base(), Type::Tuple(_) | Type::Option(_)) => {
                format!("lower_{c}({v})")
            }
            Ty::Struct(_) | Ty::Enum(_) => format!("{v}._raw"),
            _ => v.into(),
        }
    }

    fn lift(self, t: &Type, v: &str) -> Result<String> {
        self.ty(t)?;
        Ok(match self.0.ty(t) {
            Ty::Int(Int::Usize) => format!("UInt(bitPattern: {v})"),
            Ty::Struct(c) if matches!(t, Type::Tuple(_) | Type::Option(_)) => {
                format!("lift_{c}({v})")
            }
            Ty::Struct(_) | Ty::Enum(_) => format!(".init(_raw: {v})"),
            _ => v.into(),
        })
    }

    fn write(self, out: &mut String) -> Result<()> {
        let abi = self.0;
        let api = abi.api;
        let mut names = BTreeSet::new();
        let mut claim = |name: String| {
            if names.insert(name.clone()) {
                Ok(())
            } else {
                Err(format!("two declarations of `{name}` in Swift"))
            }
        };
        for name in [
            "Handle",
            "BindingError",
            "Outcome",
            "Swift",
            "Bool",
            "Int",
            "UInt",
            "Span",
            "MutableSpan",
            "Void",
            "OpaquePointer",
            "CChar",
            "Sendable",
            "Int8",
            "Int16",
            "Int32",
            "Int64",
            "UInt8",
            "UInt16",
            "UInt32",
            "UInt64",
            "UnsafeBufferPointer",
            "UnsafeMutableBufferPointer",
            "UnsafeRawPointer",
            "checked",
            "check",
        ] {
            claim(name.into())?;
        }
        for (i, r) in api.records.iter().enumerate() {
            let name = named(&r.path);
            claim(name.clone())?;
            let c = abi.record(i);
            *out += &format!(
                "\npublic struct {name}: Sendable {{\n    fileprivate let _raw: {c}\n    fileprivate init(_raw: {c}) {{ self._raw = _raw }}\n"
            );
            if r.opaque.is_none() {
                let mut params = vec![];
                let mut args = vec![];
                for f in &r.fields {
                    if f.ty == Type::Unit || f.name == "_raw" {
                        return Err(format!("unsupported Swift field {name}.{}", f.name));
                    }
                    let k = field(f);
                    let ty = self.ty(&f.ty).map_err(|e| format!("{name}.{k}: {e}"))?;
                    let get = self.lift(&f.ty, &format!("_raw.{k}"))?;
                    *out += &format!("    public var {k}: {ty} {{ {get} }}\n");
                    params.push(format!("{k}: {ty}"));
                    args.push(format!("{}: {}", escape(&f.name), self.lower(&f.ty, &k)));
                }
                *out += &format!(
                    "    public init({}) {{ _raw = {c}({}) }}\n",
                    params.join(", "),
                    args.join(", ")
                );
            }
            *out += "}\n";
        }
        for (i, e) in api.enums.iter().enumerate() {
            let name = named(&e.path);
            claim(name.clone())?;
            let c = abi.enumeration(i);
            let mut lower = String::new();
            let mut lift = String::new();
            *out += &format!("\npublic enum {name}: Sendable {{\n");
            for v in &e.variants {
                let tag = abi.constant(i, &v.name);
                let k = format!("`{}`", v.name);
                let member = member(&v.name);
                let mut types = vec![];
                let mut params = vec![];
                let mut fields = String::new();
                let mut lifted = vec![];
                for (n, f) in v.fields.iter().enumerate() {
                    if f.ty == Type::Unit {
                        return Err(format!("Swift has no unit field in {name}.{k}"));
                    }
                    types.push(self.ty(&f.ty).map_err(|e| format!("{name}.{k}: {e}"))?);
                    params.push(format!("let a{n}"));
                    let key = format!("`{member}`.{}", field(f));
                    fields += &format!(
                        "            value.{key} = {}\n",
                        self.lower(&f.ty, &format!("a{n}"))
                    );
                    lifted.push(self.lift(&f.ty, &format!("_raw.{key}"))?);
                }
                let args = |all: Vec<String>| {
                    if all.is_empty() {
                        String::new()
                    } else {
                        format!("({})", all.join(", "))
                    }
                };
                *out += &format!("    case {k}{}\n", args(types));
                lift += &format!("        case {tag}: self = .{k}{}\n", args(lifted));
                lower += &format!("        case .{k}{}:\n", args(params));
                if e.is_bare() {
                    lower += &format!("            return {tag}\n");
                } else {
                    lower += &format!(
                        "            var value = {c}()\n            value.tag = {tag}\n{fields}            return value\n"
                    );
                }
            }
            let tag = if e.is_bare() { "_raw" } else { "_raw.tag" };
            *out += &format!(
                "    fileprivate init(_raw: {c}) {{\n        switch {tag} {{\n{lift}        default: fatalError(\"unknown {name} tag\")\n        }}\n    }}\n    fileprivate var _raw: {c} {{\n        switch self {{\n{lower}        }}\n    }}\n}}\n"
            );
        }
        for (c, t) in &abi.structs {
            let ty = self.ty(t)?;
            let (lower, lift) = match t {
                Type::Option(it) => (
                    format!(
                        "if let item = item {{ value.some = true; value.value = {} }}",
                        self.lower(it, "item")
                    ),
                    format!("value.some ? {} : nil", self.lift(it, "value.value")?),
                ),
                Type::Tuple(all) => {
                    let mut set = String::new();
                    let mut get = vec![];
                    for (n, it) in all.iter().enumerate() {
                        set += &format!(
                            "    value._{n} = {}\n",
                            self.lower(it, &format!("item.{n}"))
                        );
                        get.push(self.lift(it, &format!("value._{n}"))?);
                    }
                    (set, format!("({})", get.join(", ")))
                }
                _ => return Err(format!("no Swift representation for {c}")),
            };
            *out += &format!(
                "\nprivate func lower_{c}(_ item: {ty}) -> {c} {{\n    var value = {c}()\n    {lower}\n    return value\n}}\nprivate func lift_{c}(_ value: {c}) -> {ty} {{ {lift} }}\n"
            );
        }
        for (i, it) in api.objects.iter().enumerate() {
            let name = self.class(i);
            claim(name.clone())?;
            claim(format!("{name}Ref"))?;
            if it.form.is_bytes() {
                claim(format!("{name}Mut"))?;
            }
            if it.lifetimes != 0 {
                return Err(format!("Swift cannot own a borrowing {name}"));
            }
            self.object(i, out)?;
        }
        let mut parts = BTreeSet::new();
        for (owner, f) in api.all() {
            if owner.is_none() {
                claim(f.name().into())?;
            }
            let n = f.oks().len();
            if (n > 1 || f.is_group()) && parts.insert(n) {
                claim(format!("Parts{n}"))?;
                let types = list((0..n).map(|i| format!("T{i}: ~Copyable")));
                *out += &format!("\n@frozen public struct Parts{n}<{types}>: ~Copyable {{\n");
                for i in 0..n {
                    *out += &format!("    public let v{i}: T{i}\n");
                }
                *out += "}\n";
            }
            self.function(owner.as_ref(), f, out)
                .map_err(|e| format!("{}: {e}", f.path.join("::")))?;
        }
        Ok(())
    }

    // A checked borrow stores its root owner. A view of Swift's own bytes
    // instead carries their lifetime, and opens a pointer only during a call.
    fn object(self, i: usize, out: &mut String) -> Result<()> {
        let name = self.class(i);
        let c = self.0.object(i);
        let p = &self.0.prefix;
        let form = &self.0.api.objects[i].form;
        *out += &format!(
            "
public struct {name}: ~Copyable, Sendable {{
    fileprivate let owner: Handle
    fileprivate init(_ ptr: OpaquePointer) {{ owner = Handle(ptr, {c}_free) }}
"
        );
        if form.is_sliced() {
            let attr = if self.span(i) {
                "@_lifetime(immortal) "
            } else {
                ""
            };
            *out += &format!(
                "    {attr}public func asRef() throws -> {name}Ref {{
        var status: Int32 = 0
        let value = {c}_as_ref(owner.ptr, &status)
        try check(status)
        return {name}Ref(value, owner)
    }}
"
            );
        } else {
            *out += &format!(
                "    public func asRef() -> {name}Ref {{ {name}Ref({c}_as_ref(owner.ptr), owner) }}\n"
            );
        }
        if form.is_bytes() {
            *out += &format!(
                "    public func asMut() throws -> {name}Mut {{
        var status: Int32 = 0
        let value = {c}_as_mut(owner.ptr, &status)
        try check(status)
        return {name}Mut(raw: value, owner: owner)
    }}
"
            );
        }
        *out += "}\n";
        if self.span(i) {
            let text = *form == Form::String;
            let item = match form.block() {
                Some(t @ Type::Int(Int::Usize)) => {
                    return Err(format!("{name}: Swift imports a Span of {t:?} as signed"));
                }
                Some(t) => self.ty(t).map_err(|e| format!("{name}: {e}"))?,
                None => "UInt8".into(),
            };
            let (view, ptr) = if text {
                (
                    format!(
                        "return try buffer.withMemoryRebound(to: CChar.self) {{
                var ref = {c}_ref()
                guard {c}_view($0.baseAddress, $0.count, &ref) else {{ throw BindingError.invalidUTF8 }}
                return try body(ref)
            }}"
                    ),
                    "UnsafeRawPointer(raw.ptr!).assumingMemoryBound(to: UInt8.self)",
                )
            } else {
                (
                    format!("return try body({c}_view(buffer.baseAddress, buffer.count))"),
                    "raw.ptr",
                )
            };
            *out += &include_str!("swift/span.swift")
                .replace("VIEW", &view)
                .replace("POINTER", ptr)
                .replace("ITEM", &item)
                .replace("CTYPE", &c)
                .replace("NAME", &name)
                .replace("PREFIX", p);
            if form.is_bytes() {
                *out += &include_str!("swift/mutable.swift")
                    .replace("NAME", &name)
                    .replace("CTYPE", &c)
                    .replace("PREFIX", p);
            }
        } else {
            let count = if form.is_sliced() {
                "    public var count: Int { raw.len }\n"
            } else {
                ""
            };
            *out += &format!(
                "public struct {name}Ref: @unchecked Sendable {{
    fileprivate let raw: {c}_ref
    fileprivate let owner: Handle
    fileprivate init(_ raw: {c}_ref, _ owner: Handle) {{ self.raw = raw; self.owner = owner }}
{count}}}
"
            );
        }
        Ok(())
    }

    fn function(self, owner: Option<&Type>, f: &Function, out: &mut String) -> Result<()> {
        let abi = self.0;
        let sig = abi.sig(f, owner);
        let receiver = f.receiver.zip(owner).map(|(r, t)| r.of(abi.api, t));
        let mut params = vec![];
        let mut args = vec![];
        let mut keep = String::new();
        let mut views = vec![];
        let mut all = vec![];
        if let Some(t) = &receiver {
            all.push(("self".into(), t));
        }
        let local = |name: &str| format!("arg_{name}");
        all.extend(f.params.iter().map(|p| (local(&p.name), &p.ty)));
        for ((v, t), (_, c)) in all.iter().zip(&sig.params) {
            let ty = self.ty(t)?;
            if v != "self" {
                // Only the C call can commit a move. A refused call leaves
                // every handle available to retry, including the receiver.
                let mode = if matches!(c, Ty::Handle { .. }) {
                    "borrowing "
                } else {
                    ""
                };
                params.push(format!("_ {v}: {mode}{ty}"));
            }
            let arg = match c {
                Ty::Handle { .. } if t.some() != *t => {
                    // Swift's optional chaining consumes a noncopyable optional.
                    // A switch can borrow it and copy just the ARC reference.
                    let h = format!("handle{}", args.len());
                    keep += &format!(
                        "    let {h}: Handle?
    switch {v} {{
    case .some(let value): {h} = value.owner
    case .none: {h} = nil
    }}
    defer {{ withExtendedLifetime({h}) {{}} }}
"
                    );
                    format!("{h}?.ptr")
                }
                Ty::Handle { .. } => {
                    keep += &format!("    defer {{ withExtendedLifetime({v}.owner) {{}} }}\n");
                    format!("{v}.owner.ptr")
                }
                Ty::Ref(i) if self.span(*i) => {
                    if t.some() != *t {
                        return Err("optional Span argument".into());
                    }
                    views.push(v);
                    format!("{v}Raw")
                }
                Ty::Ref(_) => {
                    if t.some() != *t {
                        return Err("optional borrow argument".into());
                    }
                    keep += &format!("    defer {{ withExtendedLifetime({v}.owner) {{}} }}\n");
                    format!("{v}.raw")
                }
                Ty::Mut(_) => return Err("mutable slice parameter".into()),
                _ => self.lower(t, v),
            };
            args.push(arg);
        }
        let mut ret = self.ty(&f.ok)?;
        if let Some(err) = &f.err {
            if !err.is_plain() {
                return Err("Swift requires a plain error".into());
            }
            ret = format!("Outcome<{ret}, {}>", self.ty(err)?);
        }
        let status = sig.has_status();
        let throws = if status { " throws" } else { "" };
        let mut attr = "";
        let mut body = String::new();
        // The ABI returns one slot directly, or writes separate out parameters.
        // Read only the chosen arm, and only after checking the call status.
        let direct = f.oks().len() == 1 && f.err.is_none() && !f.is_group();
        let mut values = vec![];
        for (n, (t, loan)) in f.slots().enumerate() {
            if *t == Type::Unit {
                values.push("()".into());
                continue;
            }
            let v = format!("v{n}");
            let c = abi.ty(t);
            if !direct {
                let init = match &c {
                    Ty::Handle { .. } => "OpaquePointer? = nil".into(),
                    Ty::Enum(name) => format!("{name} = .init(0)"),
                    Ty::Struct(name) => format!("{name} = .init()"),
                    Ty::Int(Int::Usize) => "Int = 0".into(),
                    Ty::Bool => "Bool = false".into(),
                    Ty::Int(_) => format!("{} = 0", self.ty(t)?),
                    _ => return Err(format!("Swift has no out parameter for {t:?}")),
                };
                body += &format!("    var {v}: {init}\n");
                args.push(format!("&{v}"));
            }
            let optional = t != t.some();
            values.push(match c {
                Ty::Handle { object, .. } => {
                    let name = self.class(object);
                    if optional {
                        format!("{v} == nil ? nil : {name}({v}!)")
                    } else {
                        format!("{name}({v}!)")
                    }
                }
                Ty::Ref(i) | Ty::Mut(i) => {
                    let lender = match loan {
                        Some(Arg::Receiver) => "self".into(),
                        Some(Arg::Param(n)) => local(&f.params[n].name),
                        _ => return Err("Swift needs the owner of a returned borrow".into()),
                    };
                    if views.contains(&&lender) {
                        return Err("borrow returned from a Swift Span".into());
                    }
                    let name = self.class(i);
                    let made = if matches!(c, Ty::Mut(_)) {
                        format!("{name}Mut(raw: {v}, owner: {lender}.owner)")
                    } else {
                        if self.span(i) {
                            attr = "@_lifetime(immortal) ";
                        }
                        format!("{name}Ref({v}, {lender}.owner)")
                    };
                    if optional {
                        format!("{v}.ptr == nil ? nil : {made}")
                    } else {
                        made
                    }
                }
                _ => self.lift(t, &v)?,
            });
        }
        if status {
            body += "    var status: Int32 = 0\n";
            args.push("&status".into());
        }
        let mut call = format!("{}({})", sig.name, args.join(", "));
        for v in views.into_iter().rev() {
            call = format!("try {v}.withRaw {{ {v}Raw in {call} }}");
        }
        let assign = if sig.ret == Ty::Void {
            ""
        } else if direct {
            "let v0 = "
        } else {
            "let ok = "
        };
        body += &format!("    {assign}{call}\n");
        if status {
            body += "    try check(status)\n";
        }
        if f.err.is_some() {
            let err = values.pop().ok_or("missing error")?;
            body += &format!("    if !ok {{ return .err({err}) }}\n");
        } else if f.is_group() {
            body += "    if !ok { return nil }\n";
        }
        let value = if f.is_group() || values.len() > 1 {
            let args = list(values.iter().enumerate().map(|(n, v)| format!("v{n}: {v}")));
            format!("Parts{}({args})", values.len())
        } else {
            values.concat()
        };
        if f.err.is_some() {
            body += &format!("    return .ok({value})\n");
        } else if f.ok != Type::Unit {
            body += &format!("    return {value}\n");
        }
        let mut mode = "";
        if let Some(own) = owner {
            let ty = self.ty(receiver.as_ref().unwrap_or(own))?;
            *out += &format!("\nextension {ty} {{\n");
            if f.receiver.is_none() {
                mode = "static ";
            }
        }
        let name = f.name();
        let params = params.join(", ");
        for line in f.docs.lines() {
            *out += &format!("/// {line}\n");
        }
        for note in abi.api.notes(f, &local) {
            *out += &format!("/// {note}\n");
        }
        if matches!(f.access, Access::Take(Some(_))) {
            *out += "/// A mismatch leaves self intact. A match empties its handle.\n";
        }
        *out += &format!(
            "{attr}public {mode}func `{name}`({params}){throws} -> {ret} {{\n    _ = checked\n{keep}{body}}}\n"
        );
        if owner.is_some() {
            *out += "}\n";
        }
        Ok(())
    }
}
