//! Swift over the C ABI. Each owner is noncopyable. The C ABI checks
//! each borrow, and only a hold lets Swift open one as a Span. Only tested.

use crate::abi::{Abi, Ty};
use crate::ir::{Access, Arg, AsyncFunction, Field, Form, Function, Int, Receiver, Type};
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
    if !lib.api.async_functions.is_empty() {
        out += &include_str!("swift/tasks.swift").replace("PREFIX", p);
    }
    Names(&abi).write(&mut out)?;
    Ok(vec![
        (format!("swift/{p}.swift"), out),
        (
            "swift/module.modulemap".into(),
            format!("module C_{p} {{\n    header \"../include/{p}.h\"\n    export *\n}}\n"),
        ),
    ])
}

/// The Swift name of a parameter, which no other name of a body is.
fn local(name: &str) -> String {
    format!("arg_{name}")
}

/// The arguments of a call.
struct Inputs<'a> {
    /// The name and type of each, with the receiver first.
    all: Vec<(String, Arg, &'a Type)>,
    params: Vec<String>,
    /// What C gets.
    args: Vec<String>,
    /// What keeps their owners until the call returned.
    keep: String,
    /// Those that may be memory of Swift's own.
    views: Vec<String>,
    /// The only one that moves, with its type.
    moved: Option<(String, String)>,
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

    /// Whether a value of this type borrows from another one.
    fn borrows(self, i: usize) -> bool {
        self.0.api.objects[i].lifetimes != 0
    }

    /// The type of the argument `arg`. The result can only keep a borrow of a whole owner.
    fn argument(self, f: &Function, arg: Arg, t: &Type) -> Result<String> {
        match t.base() {
            Type::Object(i) | Type::Slice(i) if f.keeps() == Some(arg) => Ok(self.class(*i)),
            _ => self.ty(t),
        }
    }

    fn span(self, i: usize) -> bool {
        self.0.api.objects[i].form.is_readable()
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
        let failures = api
            .all()
            .map(|(owner, f)| self.move_failure(owner.as_ref(), f))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<BTreeSet<_>>();
        for name in &failures {
            claim(format!("{name}MoveFailure"))?;
        }
        for name in failures {
            *out += &format!(
                "\npublic final class {name}MoveFailure: Swift.Error, @unchecked Sendable {{\n    /// A `BindingError`, as any other call throws.\n    public let reason: any Swift.Error\n    private let lock = NSLock()\n    private var value: {name}?\n    fileprivate init(_ reason: any Swift.Error, _ value: consuming {name}) {{\n        self.reason = reason\n        self.value = consume value\n    }}\n    public func recover() -> {name}? {{\n        lock.lock()\n        defer {{ lock.unlock() }}\n        return value.take()\n    }}\n}}\n"
            );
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
            let raw = abi.tag(i);
            let mut lower = String::new();
            let mut lift = String::new();
            *out += &format!("\npublic enum {name}: Sendable {{\n");
            for v in &e.variants {
                // Clang imports anonymous enum constants separately from the int32_t typedef.
                let tag = format!("{raw}({})", abi.constant(i, &v.name));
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
        if !api.async_functions.is_empty() {
            for name in [
                "shutdown",
                "AsyncCall",
                "CancellationError",
                "DispatchQueue",
                "dispatching",
                "CheckedContinuation",
                "Unmanaged",
                "withCheckedContinuation",
                "withTaskCancellationHandler",
            ] {
                claim(name.into())?;
            }
        }
        for it in &api.async_functions {
            let name = it.function.name();
            claim(format!("{name}_async"))?;
            claim(format!("start_{name}_async"))?;
            self.async_function(it, out)
                .map_err(|e| format!("{}: {e}", it.function.path.join("::")))?;
        }
        Ok(())
    }

    /// The `async` form. Its start is a function of its own, which ends each argument before anything waits.
    fn async_function(self, it: &AsyncFunction, out: &mut String) -> Result<()> {
        let f = &it.function;
        let sig = self.0.async_sig(it);
        let Inputs {
            all,
            params,
            mut args,
            keep,
            moved,
            ..
        } = self.inputs(f, None, self.consumes(f, None), &sig.params)?;
        let mut ret = self.ty(&f.ok)?;
        if let Some(err) = &f.err {
            if !err.is_plain() {
                return Err("Swift requires a plain error".into());
            }
            ret = format!("Outcome<{ret}, {}>", self.ty(err)?);
        }
        // What is in a slot of the callback, which is there.
        let given = |ty: &Type, slot: &str| -> Result<String> {
            Ok(match (ty, self.0.ty(ty)) {
                (Type::Unit, _) => "()".into(),
                (_, Ty::Handle { object, .. }) => format!("{}({slot}!)", self.class(object)),
                _ => {
                    let whole = Type::Option(Box::new(ty.clone()));
                    self.lift(&whole, slot)? + "!"
                }
            })
        };
        let value = given(&f.ok, "value")?;
        let is_there = |ty: &Type, slot: &str| match self.0.ty(ty) {
            _ if *ty == Type::Unit => slot.to_string(),
            Ty::Handle { .. } => format!("{slot} != nil"),
            _ => format!("{slot}.some"),
        };
        let (slot, completes) = match &f.err {
            None => ("_", format!("        call.complete({value})\n")),
            Some(err) => (
                "error",
                format!(
                    "        if {} {{ call.complete(.err({})) }} else {{ call.complete(.ok({value})) }}\n",
                    is_there(err, "error"),
                    given(err, "error")?
                ),
            ),
        };
        let slots = match (&f.err, &f.ok) {
            (_, Type::Unit) => format!("{slot}, _"),
            _ => format!("{slot}, value"),
        };
        args.push("complete".into());
        args.push("data.toOpaque()".into());
        let (start, checks) = if sig.has_status {
            args.push("&task".into());
            let why = match &moved {
                Some((v, ty)) => {
                    format!("{ty}MoveFailure(BindingError.status(status), consume {v})")
                }
                None => "BindingError.status(status)".into(),
            };
            (
                "    var task: OpaquePointer? = nil\n    let status = ",
                format!(
                    "    if status != 0 {{\n        data.release()\n        throw {why}\n    }}\n"
                ),
            )
        } else {
            ("    let task = ", String::new())
        };
        let (throws, tries) = match sig.has_status {
            true => (" throws", "try "),
            false => ("", ""),
        };
        let name = f.name();
        let params = params.join(", ");
        let passed = list(all.iter().map(|(v, _, _)| match &moved {
            Some((own, _)) if own == v => format!("consume {v}"),
            _ => v.clone(),
        }));
        let mut docs = String::new();
        for line in f.docs.lines() {
            docs += &format!("/// {line}\n");
        }
        for note in self.0.api.notes(f, &local) {
            docs += &format!("/// {note}\n");
        }
        *out += &format!(
            "
private func start_{name}_async({params}){throws} -> AsyncCall<{ret}> {{
    _ = checked
    _ = dispatching
{keep}    let call = AsyncCall<{ret}>()
    let data = Unmanaged.passRetained(call)
    let complete: {}_callback = {{ data, cancelled, {slots} in
        let call = Unmanaged<AsyncCall<{ret}>>.fromOpaque(data!).takeRetainedValue()
        if cancelled {{ return call.refuse() }}
{completes}    }}
{start}{}({})
{checks}    call.own(task!)
    return call
}}

{docs}/// It runs on another thread. If the Swift task is cancelled first, this throws a `CancellationError` at once, and
/// what the call took is gone. After `shutdown()` it throws `BindingError.closed`.
public func `{name}_async`({params}) async throws -> {ret} {{
    let call = {tries}start_{name}_async({passed})
    return try await call.result()
}}
",
            sig.name,
            sig.name,
            args.join(", "),
        );
        Ok(())
    }

    // A checked borrow stores its root owner. A view of Swift's own bytes
    // instead carries their lifetime, and opens a pointer only during a call.
    fn object(self, i: usize, out: &mut String) -> Result<()> {
        let name = self.class(i);
        let c = self.0.object(i);
        let p = &self.0.prefix;
        let form = &self.0.api.objects[i].form;
        // One that borrows retains its lender, if it has any.
        let (keeps, keep) = match self.borrows(i) {
            true => (", keeps: Handle?", ", keeps: keeps"),
            false => ("", ""),
        };
        let send = if self.0.api.objects[i].sync {
            ", Sendable"
        } else {
            ""
        };
        *out += &format!(
            "
public struct {name}: ~Copyable{send} {{
    fileprivate let owner: Handle
    fileprivate init(_ ptr: OpaquePointer{keeps}) {{ owner = Handle(ptr, {c}_free{keep}) }}
"
        );
        {
            let attr = if self.span(i) {
                "@_lifetime(immortal) "
            } else {
                ""
            };
            *out += &format!(
                "    {attr}public func asRef() throws -> {name}Ref {{
        var value = {c}_ref()
        try check({c}_as_ref(owner.ptr, &value))
        return {name}Ref(value, owner)
    }}
"
            );
        }
        if form.is_bytes() {
            *out += &format!(
                "    public func asMut() throws -> {name}Mut {{
        var value = {c}_mut()
        try check({c}_as_mut(owner.ptr, &value))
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
            let view = if text {
                format!(
                    "return try buffer.withMemoryRebound(to: CChar.self) {{
                var ref = {c}_ref()
                guard {c}_view($0.baseAddress, $0.count, &ref) else {{ throw BindingError.invalidUTF8 }}
                return try body(ref)
            }}"
                )
            } else {
                format!("return try body({c}_view(buffer.baseAddress, buffer.count))")
            };
            *out += &include_str!("swift/span.swift")
                .replace("VIEW", &view)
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
            // As `&T` is `Send` only if `T` is `Sync`. The library checks each use of it.
            let shared = if self.0.api.objects[i].sync {
                ": @unchecked Sendable"
            } else {
                ""
            };
            let count = if form.is_sliced() {
                format!("    public var count: Int {{ {c}_ref_len(raw) }}\n")
            } else {
                String::new()
            };
            *out += &format!(
                "public struct {name}Ref{shared} {{
    fileprivate let raw: {c}_ref
    fileprivate let owner: Handle
    fileprivate init(_ raw: {c}_ref, _ owner: Handle) {{ self.raw = raw; self.owner = owner }}
{count}}}
"
            );
        }
        Ok(())
    }

    /// The argument whose owner Swift itself ends. A single unconditional move has one owner to return on refusal, in a per-type failure.
    /// Conditional extraction and multi-owner moves must remain retryable as a group, so they only empty their handles.
    pub fn consumes(self, f: &Function, owner: Option<&Type>) -> Option<Arg> {
        let own = f.receiver.zip(owner);
        let own = own.filter(|(it, owner)| it.of(self.0.api, owner).is_object());
        let own = own.map(|_| Arg::Receiver);
        let params = f.params.iter().enumerate();
        let params = params.filter(|(_, it)| it.ty.is_object());
        let mut moves = own.into_iter().chain(params.map(|(n, _)| Arg::Param(n)));
        match (moves.next(), moves.next()) {
            (Some(it), None) if !matches!(f.access, Access::Take(Some(_))) => Some(it),
            _ => None,
        }
    }

    fn move_failure(self, owner: Option<&Type>, f: &Function) -> Result<Option<String>> {
        let Some(at) = self.consumes(f, owner) else {
            return Ok(None);
        };
        let receiver = f.receiver.zip(owner).map(|(r, t)| r.of(self.0.api, t));
        let mut all = Vec::new();
        if let Some(t) = &receiver {
            all.push((Arg::Receiver, t));
        }
        all.extend(
            f.params
                .iter()
                .enumerate()
                .map(|(n, p)| (Arg::Param(n), &p.ty)),
        );
        let (_, t) = all
            .into_iter()
            .find(|(arg, _)| *arg == at)
            .ok_or("Swift needs what a call moves")?;
        let sig = self.0.sig(f, owner);
        let has_views = sig
            .params
            .iter()
            .any(|(_, ty)| matches!(ty, Ty::Ref(i) if self.span(*i)));
        if sig.has_status() || has_views {
            Ok(Some(self.ty(t)?))
        } else {
            Ok(None)
        }
    }

    /// What a call of `f` passes to C for its receiver and parameters, whose C types are in `sig`. `moves` is what it consumes.
    fn inputs<'a>(
        self,
        f: &'a Function,
        receiver: Option<&'a Type>,
        moves: Option<Arg>,
        sig: &[(String, Ty)],
    ) -> Result<Inputs<'a>> {
        let mut params = vec![];
        let mut args = vec![];
        let mut keep = String::new();
        let mut views = vec![];
        let mut all = vec![];
        if let Some(t) = receiver {
            all.push(("self".into(), Arg::Receiver, t));
        }
        all.extend(
            (f.params.iter().enumerate()).map(|(n, p)| (local(&p.name), Arg::Param(n), &p.ty)),
        );
        let moved = match moves {
            Some(at) => {
                let found = all.iter().find(|it| it.1 == at);
                let (v, _, t) = found.ok_or("Swift needs what a call moves")?;
                Some((v.clone(), self.ty(t)?))
            }
            None => None,
        };
        for ((v, at, t), (_, c)) in all.iter().zip(sig) {
            let ty = self.argument(f, *at, t)?;
            if v != "self" {
                let mode = if moved.as_ref().is_some_and(|(name, _)| name == v) {
                    "consuming "
                } else if matches!(c, Ty::Handle { .. } | Ty::Mut(_)) {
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
                    let h = format!("owner{}", args.len());
                    keep += &format!(
                        "    let {h} = {v}.owner\n    defer {{ withExtendedLifetime({h}) {{}} }}\n"
                    );
                    format!("{h}.ptr")
                }
                Ty::Ref(i) if self.span(*i) => {
                    if t.some() != *t {
                        return Err("optional Span argument".into());
                    }
                    views.push(v.clone());
                    format!("{v}Raw")
                }
                Ty::Ref(_) => {
                    if t.some() != *t {
                        return Err("optional borrow argument".into());
                    }
                    keep += &format!("    defer {{ withExtendedLifetime({v}.owner) {{}} }}\n");
                    format!("{v}.raw")
                }
                Ty::Mut(_) => {
                    if t.some() != *t {
                        return Err("optional mutable slice parameter".into());
                    }
                    keep += &format!("    defer {{ withExtendedLifetime({v}.owner) {{}} }}\n");
                    format!("{v}.raw")
                }
                _ => self.lower(t, v),
            };
            args.push(arg);
        }
        Ok(Inputs {
            all,
            params,
            args,
            keep,
            views,
            moved,
        })
    }

    fn function(self, owner: Option<&Type>, f: &Function, out: &mut String) -> Result<()> {
        let abi = self.0;
        let sig = abi.sig(f, owner);
        let receiver = f.receiver.zip(owner).map(|(r, t)| r.of(abi.api, t));
        let Inputs {
            all,
            params,
            mut args,
            keep,
            views,
            moved,
        } = self.inputs(f, receiver.as_ref(), self.consumes(f, owner), &sig.params)?;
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
            if !direct || status {
                let init = match &c {
                    Ty::Handle { .. } => "OpaquePointer? = nil".into(),
                    Ty::Enum(name) => format!("{name} = 0"),
                    Ty::Struct(name) => format!("{name} = .init()"),
                    Ty::Ref(i) => format!("{}_ref = .init()", abi.object(*i)),
                    Ty::Mut(i) => format!("{}_mut = .init()", abi.object(*i)),
                    Ty::F32 => "Float = 0".into(),
                    Ty::F64 => "Double = 0".into(),
                    Ty::U128 => "snek_u128 = .init()".into(),
                    Ty::Int(Int::Usize) => "Int = 0".into(),
                    Ty::Bool => "Bool = false".into(),
                    Ty::Int(_) => format!("{} = 0", self.ty(t)?),
                    _ => return Err(format!("Swift has no out parameter for {t:?}")),
                };
                body += &format!("    var {v}: {init}\n");
                args.push(format!("&{v}"));
            }
            let optional = t != t.some();
            // The handle of an argument, and whether its value itself borrows.
            let owner_of = |arg: Arg| -> Result<(String, bool)> {
                let of = all.iter().find(|it| it.1 == arg);
                let (v, _, t) = of.ok_or("Swift needs the owner of a returned borrow")?;
                if views.contains(v) {
                    return Err("borrow returned from a Swift Span".into());
                }
                let borrows = matches!(t.base(), Type::Object(i) if self.borrows(*i));
                Ok((format!("{v}.owner"), borrows))
            };
            values.push(match c {
                Ty::Handle { object, .. } if self.borrows(object) => {
                    let keeps = match (f.keeps(), &f.access) {
                        (Some(arg), _) => {
                            let (owner, borrows) = owner_of(arg)?;
                            if borrows {
                                format!("{owner}.keeps ?? {owner}")
                            } else {
                                owner
                            }
                        }
                        // A clone borrows the same.
                        (None, Access::Clone) => owner_of(Arg::Receiver)?.0 + ".keeps",
                        _ => "nil".into(),
                    };
                    format!("{}({v}!, keeps: {keeps})", self.class(object))
                }
                Ty::Handle { object, .. } => {
                    let name = self.class(object);
                    if optional {
                        format!("{v} == nil ? nil : {name}({v}!)")
                    } else {
                        format!("{name}({v}!)")
                    }
                }
                Ty::Ref(i) | Ty::Mut(i) => {
                    // What borrows lends only what was lent to it, which stays without it.
                    let lender = match owner_of(loan.unwrap_or(Arg::Static))? {
                        (it, true) => format!("{it}.keeps ?? {it}"),
                        (it, false) => it,
                    };
                    let name = self.class(i);
                    let made = if matches!(c, Ty::Mut(_)) {
                        format!("{name}Mut(raw: {v}, owner: {lender})")
                    } else {
                        if self.span(i) {
                            attr = "@_lifetime(immortal) ";
                        }
                        format!("{name}Ref({v}, {lender})")
                    };
                    if optional {
                        format!(
                            "{}_{}_is_some({v}) ? {made} : nil",
                            abi.object(i),
                            if matches!(c, Ty::Mut(_)) {
                                "mut"
                            } else {
                                "ref"
                            }
                        )
                    } else {
                        made
                    }
                }
                _ => self.lift(t, &v)?,
            });
        }
        if status && !direct && *sig.value() == Ty::Bool {
            body += "    var ok = false\n";
            args.push("&ok".into());
        }
        let mut call = format!("{}({})", sig.name, args.join(", "));
        let has_views = !views.is_empty();
        for v in views.into_iter().rev() {
            call = format!("try {v}.withRaw {{ {v}Raw in {call} }}");
        }
        // Text that isn't UTF-8 throws before the call, which then took nothing.
        if let Some((v, ty)) = &moved
            && has_views
        {
            body += &format!(
                "    let made = Swift.Result {{ {call} }}\n    if case .failure(let why) = made {{ throw {ty}MoveFailure(why, consume {v}) }}\n"
            );
            call = "try made.get()".into();
        }
        let assign = if status {
            "let status = "
        } else if sig.ret == Ty::Void {
            ""
        } else if direct {
            "let v0 = "
        } else {
            "let ok = "
        };
        body += &format!("    {assign}{call}\n");
        if status {
            if let Some((v, ty)) = &moved {
                body += &format!(
                    "    if status != 0 {{ throw {ty}MoveFailure(BindingError.status(status), consume {v}) }}\n"
                );
            } else {
                body += "    try check(status)\n";
            }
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
            let ty = self.argument(f, Arg::Receiver, receiver.as_ref().unwrap_or(own))?;
            *out += &format!("\nextension {ty} {{\n");
            if f.receiver.is_none() {
                mode = "static ";
            } else if f.receiver == Some(Receiver::Owned)
                && moved.as_ref().is_some_and(|(v, _)| *v == "self")
            {
                mode = "consuming ";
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
