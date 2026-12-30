//! The C function of each function: it checks and reserves all that it borrows and takes, calls the crate's, and gives C the result.

use super::*;

/// A call that gives a borrow.
pub(super) struct Lending {
    /// The call and what comes after it. If it may give none, `is_some` says then whether it did.
    pub lines: String,
    /// The borrow, as a [`Borrow`](../../../rattle/ffi_runtime/src/cross.rt) or what stands for one of text or to write.
    pub lent: String,
    pub is_option: bool,
    /// Whether it lives as long as the process. Then the borrow itself says whether it is one.
    pub is_static: bool,
    /// Whether it is of one value, and so of a list of that.
    pub is_one: bool,
    pub is_mut: bool,
    pub object: usize,
}

/// What the glue of one language has around a call with a value that borrows.
pub(super) struct Around<'a> {
    /// The name that the `join_` and `split_` of a type end in.
    pub class: &'a dyn Fn(usize) -> Result<String>,
    /// What gives up a call that was refused, for the reason `why`.
    pub fail: &'a str,
    /// What gives a new value of these `Parts`.
    pub give: &'a dyn Fn(&str, &str) -> String,
    /// What ends the use of the handle of an argument, if there is one around its value.
    pub end: &'a dyn Fn(&str) -> String,
}

/// Ends the use of each argument but one.
pub(super) fn ends(out: &mut String, passes: &[Pass], without: Option<usize>) {
    for (n, it) in passes.iter().enumerate() {
        if let Some(end) = it.end.as_ref().filter(|_| Some(n) != without) {
            let _ = writeln!(out, "    {end}");
        }
    }
}

/// What a call gets for each argument in a closure that has the value of the argument `at` as `it`, and no other use as such.
pub(super) fn inside(out: &mut String, passes: &[Pass], at: usize) -> Result<Vec<String>> {
    let mut inner: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
    inner[at] = match &passes[at].lender {
        Lender::No => return Err("it borrows from what can't lend".into()),
        Lender::Shared
        | Lender::Near { .. }
        | Lender::Owned {
            is_exclusive: false,
        } => "it".into(),
        Lender::Owned { is_exclusive: true } => "it.get_mut()".into(),
        Lender::Whole { part } => format!("it{part}"),
        Lender::Kept { value } => value.clone(),
    };
    for (n, value) in inner.iter_mut().enumerate() {
        if n != at && value.contains(['.', '&', ' ']) {
            let _ = writeln!(out, "    let p{n} = {value};");
            *value = format!("p{n}");
        }
    }
    Ok(inner)
}

/// Has the argument `at` lend what `body` finds in it, as `lent`, and ends the use of each.
pub(super) fn lend(
    args: &[(Arg, Type)],
    passes: &[Pass],
    at: usize,
    body: &str,
    is_text: bool,
    is_mut: bool,
) -> Result<String> {
    lend_for(args, passes, at, body, (is_text, is_mut), "")
}

/// The same with a line `then` between, while what lent it is still in use.
pub(super) fn lend_for(
    args: &[(Arg, Type)],
    passes: &[Pass],
    at: usize,
    body: &str,
    (is_text, is_mut): (bool, bool),
    then: &str,
) -> Result<String> {
    let name = match args[at].0 {
        Arg::Param(n) => format!("a{n}"),
        _ => "own".into(),
    };
    let mut out = String::new();
    // What the closure gets has the name of the use, whose place it takes.
    let without = match (&passes[at].lender, is_mut) {
        (
            Lender::Shared | Lender::Whole { .. } | Lender::Near { .. } | Lender::Kept { .. },
            true,
        ) => {
            return Err("a `&` lends no `&mut`".into());
        }
        (Lender::Kept { .. }, _) if is_text => return Err("it lends text of what it keeps".into()),
        (Lender::Kept { .. }, _) => {
            let _ = writeln!(
                out,
                "    let ({name}, lent) = {name}.lend(move |rest, it| {body});"
            );
            None
        }
        (Lender::Near { from, fail }, _) => {
            let how = if is_text { "lend_text" } else { "lend" };
            let _ = writeln!(
                out,
                "    let lent = match {from}.lent.{how}(move |it| {body}) {{\n        {fail}\n        Ok(it) => it,\n    }};"
            );
            None
        }
        (Lender::Shared | Lender::Whole { .. }, _) => {
            let how = if is_text { "lend_text" } else { "lend" };
            let _ = writeln!(
                out,
                "    let ({name}, lent) = {name}.{how}(move |it| {body});"
            );
            None
        }
        (_, _) => {
            let how = match (is_mut, is_text) {
                (true, _) => "lend_mut",
                (_, true) => "lend_text",
                _ => "lend",
            };
            let _ = writeln!(out, "    let lent = call::{how}({name}, move |it| {body});");
            Some(at)
        }
    };
    out += then;
    ends(&mut out, passes, without);
    Ok(out)
}

/// The arm of a check that fails: it gives back what these took, and then returns why.
pub(super) fn refusal(passes: &[Pass]) -> String {
    let undo: String = (passes.iter().rev())
        .filter_map(|it| it.undo.as_ref())
        .map(|it| format!("            {it}\n"))
        .collect();
    format!("Err(why) => {{\n{undo}            return call::code(why);\n        }}")
}

impl Writer<'_> {
    /// The closure of ours that calls a function of C's, whose declaration has this name.
    pub(super) fn closure(&mut self, name: &str, closure: &Closure) -> Result<String> {
        // C++ transfers only handles whose previous borrows have been invalidated.
        // The exclusive round trip ends old epochs before the raw callback takes ownership.
        for ty in [&closure.ok].into_iter().chain(&closure.err) {
            if let Type::Object(i) = ty.some() {
                let object = self.abi.object(*i);
                let symbol = format!("{object}_callback_check");
                let key = format!("functions::{symbol}");
                // What isn't `Sync` has a handle within its handle, which says who has the value.
                let check = match self.abi.api.objects[*i].sync {
                    true => "call::put_back(it.own()); 0",
                    false => {
                        "let mut own = it.own();\n            let status = match call::take(own.get_mut()) {\n                Err(why) => call::code(why),\n                Ok(it) => { call::put_back(it.own()); 0 }\n            };\n            call::put_back(own);\n            status"
                    }
                };
                if self.exports.insert(key, symbol.clone()).is_none() {
                    self.line("functions", format!(
                        "pub unsafe fn {symbol}(source: Option<&{object}>) -> i32\n    requires {{ ⊤ }}\n{{\n    let Some(source) = source else {{ return 1 }};\n    match call::take(&source.handle) {{\n        Err(why) => call::code(why),\n        Ok(it) => {{ {check} }}\n    }}\n}}\n"
                    ));
                }
            }
        }
        let mut signature = format!("(function: &{name}, data: Option<&{name}_data>");
        let mut model =
            "(_function: &".to_string() + &format!("{name}, _data: Option<&{name}_data>");
        let (mut params, mut passed, mut ends) = (Vec::new(), String::new(), String::new());
        for (n, ty) in closure.params.iter().enumerate() {
            params.push(format!("p{n}: {}", self.own(ty)?));
            let (c, value, end) = match ty.some() {
                Type::Object(i) => {
                    let object = self.abi.object(*i);
                    let (make, end) = (self.handle(*i, "it"), self.freed(*i));
                    let end = format!("let {object} {{ handle }} = it; {end}");
                    match ty.some() == ty {
                        true => (
                            object,
                            make.replace("(it)", &format!("(p{n})")),
                            format!("    let it = p{n};\n    {end}\n"),
                        ),
                        false => (
                            format!("Option<{object}>"),
                            format!("match p{n} {{ None => None, Some(it) => Some({make}) }}"),
                            format!("    match p{n} {{ None => {{}}, Some(it) => {{ {end} }} }}\n"),
                        ),
                    }
                }
                _ => (
                    self.passed(ty)?,
                    self.lower(ty, &format!("p{n}")),
                    format!("    let _ = p{n};\n"),
                ),
            };
            signature += &format!(", p{n}: {c}");
            model += &format!(", p{n}: {c}");
            passed += &format!(", {value}");
            ends += &end;
        }
        // The room for what C gives: its type there, and what is in it if C puts nothing there.
        let room = |ty: &Type| -> Result<[String; 2]> {
            Ok(match ty.some() {
                Type::Object(i) => [format!("Option<{}>", self.abi.object(*i)), "None".into()],
                _ => {
                    let zero = self.zero(ty);
                    let zero = zero.ok_or("a callback gives a value that only its crate makes")?;
                    [self.passed(ty)?, zero]
                }
            })
        };
        // What ours is of that.
        let take = |ty: &Type, value: &str| match ty.some() {
            Type::Unit => "()".to_string(),
            some @ Type::Object(i) => {
                let object = self.abi.object(*i);
                let inner = if self.abi.api.objects[*i].sync {
                    "it"
                } else {
                    "match call::into_value(it) { Some(value) => value.into_inner(), None => missing() }"
                };
                let it = format!(
                    "{{ let {object} {{ handle }} = it; match call::into_value(handle) {{ None => missing(), Some(it) => {inner} }} }}"
                );
                match some == ty {
                    true => format!("match {value} {{ None => missing(), Some(it) => {it} }}"),
                    false => format!("match {value} {{ None => None, Some(it) => Some({it}) }}"),
                }
            }
            _ => self.lift(ty, value),
        };
        let call = |outs: &str| format!("{name}_call(function, data{passed}{outs})");
        let body = match &closure.err {
            None => {
                if closure.ok == Type::Unit {
                    model += &format!(") {{\n{ends}}}\n");
                    signature += ")";
                    call("")
                } else {
                    let [c, zero] = room(&closure.ok)?;
                    signature += &format!(") -> {c}");
                    model += &format!(") -> {c} {{\n{ends}    {zero}\n}}\n");
                    format!("let given = {}; {}", call(""), take(&closure.ok, "given"))
                }
            }
            Some(err) => {
                let (mut lets, mut outs) = (String::new(), String::new());
                // What C put in the room that its answer isn't about.
                let mut rests = [String::new(), String::new()];
                for (n, (at, ty)) in [("ok", &closure.ok), ("err", err)].into_iter().enumerate() {
                    if *ty == Type::Unit {
                        continue;
                    }
                    let [c, zero] = room(ty)?;
                    lets += &format!("let mut {at}: {c} = {zero}; ");
                    outs += &format!(", &mut {at}");
                    signature += &format!(", {at}: &mut {c}");
                    model += &format!(", _{at}: &mut {c}");
                    if let Type::Object(i) = ty.some() {
                        rests[n] = format!(
                            "match {at} {{ None => {{}}, Some(it) => {{ let {} {{ handle }} = it; {} }} }} ",
                            self.abi.object(*i),
                            self.freed(*i)
                        );
                    }
                }
                signature += ") -> bool";
                model += &format!(") -> bool {{\n{ends}    false\n}}\n");
                format!(
                    "{lets}if {} {{ {}Ok({}) }} else {{ {}Err({}) }}",
                    call(&outs),
                    rests[1],
                    take(&closure.ok, "ok"),
                    rests[0],
                    take(err, "err")
                )
            }
        };
        let mutable = if closure.is_mut { "mut " } else { "" };
        // A closure has the crate's mark unless it says so itself.
        let clause = match body.contains("missing()") {
            true => "panics_only_if { ⊤ } ",
            false => "",
        };
        let text = format!("&{mutable}|{}| {clause}{{ {body} }}", params.join(", "));
        self.callbacks
            .insert(name.to_string(), Callback { signature, model });
        Ok(text)
    }

    pub(super) fn function(&mut self, function: &Function, owner: Option<&Type>) -> Result<()> {
        let sig = self.abi.sig(function, owner);
        let mut args: Vec<(Arg, Type)> = Vec::new();
        if let (Some(receiver), Some(owner)) = (function.receiver, owner) {
            args.push((Arg::Receiver, receiver.of(self.abi.api, owner)));
        }
        let params = function.params.iter().enumerate();
        args.extend(params.map(|(n, it)| (Arg::Param(n), it.ty.clone())));
        if function.keeps().is_some() || args.iter().any(|it| self.borrowing(&it.1).is_some()) {
            // It begins a use of a handle that C has no `T_ref` of.
            self.generics.insert(PACKED);
            self.generics.extend(NEARBY);
        }

        let mut checks = String::new();
        let mut panics: Vec<String> = Vec::new();
        if function.access == Access::Item {
            // The length that says so is the value's.
            panics.push("⊤".into());
        }
        let mut passes: Vec<Pass> = Vec::new();
        // Inspect raw extents before acquiring any exclusive use, reserving a handle or reading text.
        let mut views = Vec::new();
        for (arg, ty) in &args {
            let Type::Ref(m, inner) = ty.some() else {
                continue;
            };
            let Type::Slice(i) = **inner else { continue };
            if function.keeps() == Some(*arg) {
                continue;
            }
            let name = match arg {
                Arg::Param(n) => raw(&parameter(&function.params[*n].name)),
                Arg::Receiver => raw("self"),
                Arg::Static => continue,
            };
            let view = format!("{name}.lent.view_range()");
            if function
                .slots()
                .any(|(ty, lender)| ty.some().is_ref() && lender == Some(*arg))
            {
                let _ = writeln!(
                    checks,
                    "    if {view}.is_some() {{ return call::code(Status::Outlived); }}"
                );
            }
            let width = match &self.abi.api.objects[i].form {
                Form::String => "1".to_string(),
                Form::List(item) => format!("std::mem::size_of::<{}>()", self.own(item)?),
                _ => continue,
            };
            views.push((*m == Mutability::Mut, view, width));
        }
        for (n, left) in views.iter().enumerate() {
            for right in &views[n + 1..] {
                let (other, mutable, status) = match (left.0, right.0) {
                    (false, false) => continue,
                    (true, true) => (left, right, "Exclusive"),
                    (false, true) => (left, right, "Borrowed"),
                    (true, false) => (right, left, "Borrowed"),
                };
                let _ = writeln!(
                    checks,
                    "    if ffi_runtime::cross::overlaps({}, {}, {}) {{ return call::code(Status::{status}); }}",
                    other.1, mutable.1, other.2
                );
            }
        }
        for (arg, ty) in &args {
            let fail = refusal(&passes);
            if let (Type::Closure(closure), Arg::Param(n)) = (ty.base(), arg) {
                let c = raw(&parameter(&function.params[*n].name));
                let name = format!("{}_{}", sig.name, parameter(&function.params[*n].name));
                let value = self.closure(&name, closure)?;
                // Its type in Rattle lets it panic.
                panics.push("⊤".into());
                let ready = format!(
                    "let function = match {c} {{ None => missing(), Some(it) => it }};\n    let data = {};\n    let a{n} = {value};",
                    raw(&Abi::data(&function.params[*n]))
                );
                passes.push(Pass {
                    ready: Some(ready),
                    ..Pass::plain(format!("a{n}"))
                });
                continue;
            }
            let pass = self.argument(function, *arg, ty, &fail, &mut checks, &mut panics)?;
            self.generics.extend(pass.generics);
            passes.push(pass);
        }
        for it in passes.iter().filter_map(|it| it.ready.as_ref()) {
            let _ = writeln!(checks, "    {it}");
        }
        let body = self.body(function, owner, &sig, &args, &passes)?;
        let clauses = match panics.is_empty() {
            true => String::new(),
            false => format!("    panics_only_if {{ {} }}\n", panics.join(" ⊎ ")),
        };
        let module = self.module(owner);
        let may_panic = self.abi.api.may_panic.contains(&function.path);
        self.export(&module, &sig, &clauses, &(checks + &body), may_panic)
    }

    /// The absent arm of a checked optional value.
    fn absent(&self, ret: &Ty) -> Result<String> {
        Ok(match ret {
            Ty::Bool => "false".into(),
            Ty::Struct(name) if matches!(self.named(name), Some(Type::Option(_))) => {
                format!("{name}::None")
            }
            Ty::Handle { .. } => "None".into(),
            Ty::Ref(i) => format!(
                "{} {{ lent: {}::none() }}",
                self.c(ret)?,
                match self.abi.api.objects[*i].form {
                    Form::String => "Text",
                    Form::List(_) => "Borrow",
                    _ => "Near",
                }
            ),
            Ty::Mut(_) => format!("{} {{ lent: Loan::none() }}", self.c(ret)?),
            _ => return Err("no value of what it gives".into()),
        })
    }

    /// Begins what a call does with an argument.
    pub(super) fn argument(
        &self,
        function: &Function,
        arg: Arg,
        ty: &Type,
        fail: &str,
        checks: &mut String,
        panics: &mut Vec<String>,
    ) -> Result<Pass> {
        let (name, c) = match arg {
            Arg::Param(n) => (format!("a{n}"), raw(&parameter(&function.params[n].name))),
            _ => ("own".to_string(), raw("self")),
        };
        let some = ty.some();
        let is_option = some != ty;
        let mut begin = |how: &str, null: &str, missing: &str, wrap: bool| {
            let begin = format!("match {how} {{\n        {fail}\n        Ok(it) => it,\n    }}");
            let _ = match (is_option, wrap) {
                (true, _) => writeln!(
                    checks,
                    "    let {name} = if {null} {{ None }} else {{ Some({begin}) }};"
                ),
                (false, _) => {
                    panics.push(missing.to_string());
                    writeln!(
                        checks,
                        "    if {null} {{ missing() }}\n    let {name} = {begin};"
                    )
                }
            };
        };
        let api = self.abi.api;
        if let Some(i) = self.borrowing(some) {
            if is_option {
                return Err("it takes an optional value that borrows".into());
            }
            return Ok(self.borrower(function, arg, ty, i, fail, checks, panics));
        }
        // What the result keeps a borrow of is a handle, whose value stays until the result's is freed.
        if function.keeps() == Some(arg) {
            let (Type::Ref(_, target), false) = (some, is_option) else {
                return Err("its result keeps a borrow of what isn't borrowed".into());
            };
            let (Type::Object(i) | Type::Slice(i)) = **target else {
                return Err("its result keeps a borrow of a plain value".into());
            };
            let part = match (&**target, &api.objects[i].form) {
                (Type::Slice(_), Form::String) => ".as_str()",
                (Type::Slice(_), _) => ".as_slice()",
                _ => "",
            };
            panics.push(format!("({c} ≡ None)"));
            let _ = writeln!(
                checks,
                "    let {name} = match {c} {{ None => missing(), Some(it) => match call::share(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
            );
            let pass = self.used(&name, false)?;
            return Ok(Pass {
                value: format!("{name}.get(){part}"),
                lender: Lender::Whole { part },
                ..pass
            });
        }
        if let Type::Object(i) = some.base()
            && !api.objects[*i].sync
        {
            let guard = format!("guard_{name}");
            if is_option {
                if some.is_ref() {
                    return Err("it takes an optional borrow of what isn't `Sync`".into());
                }
                let end = format!("if let Some(it) = {guard} {{ it.end(); }}");
                let inner_fail = fail.replacen(
                    "Err(why) => {",
                    &format!("Err(why) => {{\n            {end}"),
                    1,
                );
                let _ = writeln!(
                    checks,
                    "    let {guard} = match {c} {{ None => None, Some(it) => Some(match call::share(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }}) }};\n    \
                     let {name} = match &{guard} {{ None => None, Some(it) => Some(match call::take(it.get()) {{\n        {inner_fail}\n        Ok(it) => it,\n    }}) }};"
                );
                return Ok(Pass {
                    undo: Some(format!("if let Some(it) = {name} {{ it.undo(); }} {end}")),
                    generics: &NEARBY,
                    ready: Some(format!(
                        "let {name} = match {name} {{ None => None, Some(it) => Some(it.into_value().into_inner()) }}; {end}"
                    )),
                    ..Pass::plain(name)
                });
            }
            let generics: &'static [&'static str] = if matches!(some, Type::Ref(Mutability::Not, _))
            {
                panics.push(format!("(¬ (IsThere {c}.old.lent))"));
                let _ = writeln!(
                    checks,
                    "    if {c}.lent.is_none() {{ missing() }}\n    let {guard} = match {c}.lent.pass() {{\n        {fail}\n        Ok(it) => it,\n    }};"
                );
                &[SINGLE]
            } else {
                panics.push(format!("({c} ≡ None)"));
                let _ = writeln!(
                    checks,
                    "    let {guard} = match {c} {{ None => missing(), Some(it) => match call::share(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
                );
                &NEARBY
            };
            let inner_fail = fail.replacen(
                "Err(why) => {",
                &format!("Err(why) => {{\n            {guard}.end();"),
                1,
            );
            let _ = writeln!(
                checks,
                "    let {name} = match call::take({guard}.get()) {{\n        {inner_fail}\n        Ok(it) => it,\n    }};"
            );
            let undo = Some(format!("{name}.undo(); {guard}.end();"));
            if matches!(some, Type::Object(_)) {
                return Ok(Pass {
                    undo,
                    generics,
                    ready: Some(format!(
                        "let {name} = {name}.into_value().into_inner(); {guard}.end();"
                    )),
                    ..Pass::plain(name)
                });
            }
            return Ok(Pass {
                undo,
                generics,
                ready: Some(format!("let mut {name} = {name}.own();")),
                end: Some(format!("call::put_back({name}); {guard}.end();")),
                lender: Lender::Owned { is_exclusive: true },
                ..Pass::plain(format!("{name}.get_mut().get_mut()"))
            });
        }
        match some {
            it if it.is_plain() => Ok(Pass::plain(self.lift(it, &c))),
            Type::Ref(Mutability::Not, it) if it.is_plain() => {
                let _ = writeln!(checks, "    let {name} = {};", self.lift(it, &c));
                Ok(Pass::plain(format!("&{name}")))
            }
            Type::Ref(Mutability::Mut, it) if it.is_plain() => {
                let zero = self
                    .zero(it)
                    .ok_or("it changes a value that only its crate makes")?;
                // Not before every check passed, as a refused call leaves what C has there.
                Ok(Pass {
                    ready: Some(format!(
                        "let mut {name} = {};",
                        self.lift(it, &format!("std::mem::replace({c}, {zero})"))
                    )),
                    end: Some(format!("*{c} = {};", self.lower(it, &name))),
                    ..Pass::plain(format!("&mut {name}"))
                })
            }
            Type::Object(_) => {
                let begin = format!(
                    "match call::take(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }}"
                );
                match is_option {
                    true => {
                        let _ = writeln!(
                            checks,
                            "    let {name} = match {c} {{ None => None, Some(it) => Some({begin}) }};"
                        );
                        Ok(Pass {
                            undo: Some(format!("if let Some(it) = {name} {{ it.undo(); }}")),
                            ready: Some(format!(
                                "let {name} = match {name} {{ None => None, Some(it) => Some(it.into_value()) }};"
                            )),
                            ..Pass::plain(name)
                        })
                    }
                    false => {
                        panics.push(format!("({c} ≡ None)"));
                        let _ = writeln!(
                            checks,
                            "    let {name} = match {c} {{ None => missing(), Some(it) => {begin} }};"
                        );
                        Ok(Pass {
                            undo: Some(format!("{name}.undo();")),
                            ready: Some(match (&function.access, arg) {
                                // It stays, if it is another variant.
                                (Access::Take(Some(_)), Arg::Receiver) => {
                                    format!("let mut {name} = {name}.own();")
                                }
                                _ => format!("let {name} = {name}.into_value();"),
                            }),
                            ..Pass::plain(name)
                        })
                    }
                }
            }
            Type::Ref(Mutability::Mut, it) => match &**it {
                Type::Slice(i) if api.objects[*i].form.is_bytes() => {
                    begin(
                        &format!("{c}.lent.begin()"),
                        &format!("{c}.lent.is_none()"),
                        &format!("(¬ (IsLoan {c}.lent))"),
                        true,
                    );
                    if is_option {
                        return Err("it takes an optional `&mut`".into());
                    }
                    Ok(Pass {
                        undo: Some(format!("{name}.end();")),
                        end: Some(format!("{name}.end();")),
                        ready: Some(format!("let mut {name} = {name};")),
                        ..Pass::plain(format!("{name}.get_mut()"))
                    })
                }
                Type::Object(i) | Type::Slice(i) => {
                    if is_option {
                        return Err("it takes an optional `&mut`".into());
                    }
                    let is_exclusive = !api.objects[*i].sync;
                    panics.push(format!("({c} ≡ None)"));
                    let _ = writeln!(
                        checks,
                        "    let {name} = match {c} {{ None => missing(), Some(it) => match call::take(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
                    );
                    let value = match is_exclusive {
                        true => format!("{name}.get_mut().get_mut()"),
                        false => format!("{name}.get_mut()"),
                    };
                    Ok(Pass {
                        undo: Some(format!("{name}.undo();")),
                        ready: Some(format!("let mut {name} = {name}.own();")),
                        end: Some(format!("call::put_back({name});")),
                        lender: Lender::Owned { is_exclusive },
                        ..Pass::plain(value)
                    })
                }
                _ => Err("it takes a callback".into()),
            },
            Type::Ref(Mutability::Not, it) => match &**it {
                Type::Object(_) => {
                    // A use that lends nothing ends with its call, and takes no lock unless something else has the value.
                    let lends = function
                        .slots()
                        .any(|it| it.0.some().is_ref() && it.1 == Some(arg));
                    if lends && !is_option && self.is_alone(function, arg) {
                        panics.push(format!("(¬ (IsThere {c}.old.lent))"));
                        let _ = writeln!(checks, "    if {c}.lent.is_none() {{ missing() }}");
                        return Ok(Pass {
                            lender: Lender::Near {
                                from: c,
                                fail: fail.into(),
                            },
                            ..Pass::plain("it")
                        });
                    }
                    let (how, generics): (_, &[_]) = match lends {
                        true => ("begin", &NEARBY),
                        false => ("pass", &[SINGLE]),
                    };
                    begin(
                        &format!("{c}.lent.{how}()"),
                        &format!("{c}.lent.is_none()"),
                        &format!("(¬ (IsThere {c}.old.lent))"),
                        true,
                    );
                    Ok(Pass {
                        generics,
                        ..self.used(&name, is_option)?
                    })
                }
                Type::Slice(i) => {
                    let is_some = match api.objects[*i].form {
                        Form::String => format!("(¬ (IsSome {c}.lent.lent))"),
                        _ => format!("(¬ (IsSome {c}.lent))"),
                    };
                    begin(
                        &format!("{c}.lent.begin()"),
                        &format!("{c}.lent.is_none()"),
                        &is_some,
                        true,
                    );
                    self.used(&name, is_option)
                }
                _ => Err("it takes a callback".into()),
            },
            _ => Err("it has an argument that no C function takes".into()),
        }
    }

    /// Whether a call that lends of this argument begins no use of another, and gives nothing that keeps this one's. Then all that can
    /// fail is the lending itself, which has nothing to give back.
    fn is_alone(&self, function: &Function, arg: Arg) -> bool {
        let is_plain = |ty: &Type| match ty {
            Type::Ref(Mutability::Not, it) => it.is_plain(),
            ty => ty.is_plain(),
        };
        let mut params = function.params.iter().enumerate();
        self.borrowing(&function.ok).is_none()
            && (arg == Arg::Receiver || function.receiver.is_none())
            && params.all(|(n, it)| arg == Arg::Param(n) || is_plain(&it.ty))
    }

    /// The object of a value that borrows, or of a borrow of one.
    pub(super) fn borrowing(&self, ty: &Type) -> Option<usize> {
        match ty.base() {
            Type::Object(i) if self.abi.api.objects[*i].lifetimes > 0 => Some(*i),
            _ => None,
        }
    }

    /// Begins what a call does with a value that borrows. Its handle is only shared, and the value's own state says who has that. So
    /// what this lends is of what lent the value, and stays when the handle is freed.
    #[expect(clippy::too_many_arguments, reason = "each is one part of an argument")]
    fn borrower(
        &self,
        function: &Function,
        arg: Arg,
        ty: &Type,
        i: usize,
        fail: &str,
        checks: &mut String,
        panics: &mut Vec<String>,
    ) -> Pass {
        let (name, c) = match arg {
            Arg::Param(n) => (format!("a{n}"), raw(&parameter(&function.params[n].name))),
            _ => ("own".to_string(), raw("self")),
        };
        let (class, of, value) = (self.abi.object(i), format!("h{name}"), format!("k{name}"));
        let reads = matches!(ty.some(), Type::Ref(Mutability::Not, _));
        let how = if reads {
            panics.push(format!("(¬ (IsThere {c}.old.lent))"));
            let _ = writeln!(
                checks,
                "    if {c}.lent.is_none() {{ missing() }}\n    let {of} = match {c}.lent.pass() {{\n        {fail}\n        Ok(it) => it,\n    }};"
            );
            "share"
        } else {
            panics.push(format!("({c} ≡ None)"));
            let _ = writeln!(
                checks,
                "    let {of} = match {c} {{ None => missing(), Some(it) => match call::share(&it.handle) {{\n        {fail}\n        Ok(it) => it,\n    }} }};"
            );
            "take"
        };
        let fail = fail.replacen(
            "Err(why) => {\n",
            &format!("Err(why) => {{\n            {of}.end();\n"),
            1,
        );
        let _ = writeln!(
            checks,
            "    let {name} = match {of}.get().{how}() {{\n        {fail}\n        Ok(it) => it,\n    }};"
        );
        let join = format!("let {value} = join_{class}({name}.rest(), {name}.items());");
        let lends =
            function.slots().any(|it| it.1 == Some(arg)) || function.access == Access::Clone;
        let (undo, word, ready, end) = match ty.some() {
            Type::Ref(Mutability::Not, _) if lends => ("end", "&", None, "end"),
            Type::Ref(Mutability::Not, _) => ("end", "&", Some(join), "end"),
            // `changed` makes it.
            Type::Ref(..) => ("put_back", "&mut ", None, "put_back"),
            _ => ("put_back", "", Some(join), "finish"),
        };
        Pass {
            undo: Some(format!("{name}.{undo}(); {of}.end();")),
            ready,
            end: Some(format!("{name}.{end}(); {of}.end();")),
            lender: match reads {
                true => Lender::Kept {
                    value: format!("&join_{class}(rest, it)"),
                },
                false => Lender::No,
            },
            ..Pass::plain(format!("{word}{value}"))
        }
    }

    /// The call of a function that gives a value which borrows, and its new handle. It is none for any other.
    pub(super) fn keeping(
        &self,
        around: &Around,
        function: &Function,
        owner: Option<&Type>,
        args: &[(Arg, Type)],
        passes: &[Pass],
    ) -> Result<Option<String>> {
        let Some(i) = self.borrowing(&function.ok) else {
            return Ok(None);
        };
        if function.err.is_some() || !function.ok.is_object() {
            return Err("it gives a value that borrows beside or inside another value".into());
        }
        let changes = |ty: &Type| {
            matches!(ty.some(), Type::Ref(Mutability::Mut, _)) && self.borrowing(ty).is_some()
        };
        if args.iter().any(|it| changes(&it.1)) {
            return Err("it changes a value that borrows, and gives another that does".into());
        }
        let class = (around.class)(i)?;
        let made = |parts: &str| (around.give)(&class, parts);
        let mut out = String::new();
        let from = match (function.keeps(), &function.access) {
            (Some(it), _) => it,
            // A clone of what borrows borrows the same.
            (None, Access::Clone) => Arg::Receiver,
            (None, _) => {
                let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
                let call = self.value(function, owner, &values)?;
                let _ = writeln!(out, "    let (rest, items) = split_{class}({call});");
                ends(&mut out, passes, None);
                out += &made("retained::viewed(items, rest)");
                return Ok(Some(out));
            }
        };
        let at = args.iter().position(|it| it.0 == from);
        let at = at.ok_or("it borrows from no argument")?;
        let inner = inside(&mut out, passes, at)?;
        let call = self.value(function, owner, &inner)?;
        out += "    let mut rest = None;\n    let some = &mut rest;\n";
        let make = match (&passes[at].lender, from) {
            (Lender::Kept { .. }, Arg::Param(n)) => format!("a{n}.retain"),
            (Lender::Kept { .. }, _) => "own.retain".into(),
            _ => "retained::parts".into(),
        };
        // The new use begins before that of the call ends.
        let then = format!("    let made = {make}(lent, rest);\n");
        let split = format!(
            "{{\n        let (rest, items) = split_{class}({call});\n        *some = Some(rest);\n        items\n    }}"
        );
        out += &lend_for(args, passes, at, &split, (false, false), &then)?;
        let _ = write!(
            out,
            "    let made = match made {{\n        Err(why) => {{\n            {}\n        }}\n        Ok(it) => it,\n    }};\n{}",
            around.fail,
            made("made")
        );
        Ok(Some(out))
    }

    /// The call of a function that changes a value which borrows, up to what it gave, or none for any other.
    pub(super) fn changing(
        &self,
        around: &Around,
        function: &Function,
        owner: Option<&Type>,
        args: &[(Arg, Type)],
        passes: &[Pass],
    ) -> Result<Option<String>> {
        let mut all = args.iter().enumerate().filter_map(|(n, (arg, ty))| {
            let is_mut = matches!(ty.some(), Type::Ref(Mutability::Mut, _));
            Some((n, *arg, self.borrowing(ty).filter(|_| is_mut)?))
        });
        let Some((at, arg, i)) = all.next() else {
            return Ok(None);
        };
        if all.next().is_some() {
            return Err("it changes two values that borrow".into());
        }
        if function.slots().any(|it| it.1.is_some()) || self.borrowing(&function.ok).is_some() {
            return Err("it changes a value that borrows, and gives another borrow".into());
        }
        let class = (around.class)(i)?;
        let name = match arg {
            Arg::Param(n) => format!("a{n}"),
            _ => "own".into(),
        };
        let mut out = String::new();
        let mut inner: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
        inner[at] = "&mut it".into();
        for (n, value) in inner.iter_mut().enumerate() {
            if n != at && value.contains(['.', '&', ' ']) {
                let _ = writeln!(out, "    let p{n} = {value};");
                *value = format!("p{n}");
            }
        }
        let call = self.value(function, owner, &inner)?;
        let _ = write!(
            out,
            "    let mut given = None;\n    let some = &mut given;\n    let changed = {name}.change(move |rest, items, after| {{\n        \
             let mut it = join_{class}(rest, items);\n        *some = Some({call});\n        let (rest, items) = split_{class}(it);\n        \
             *after = Some(rest);\n        items\n    }});\n"
        );
        ends(&mut out, passes, Some(at));
        // The closure always gives a rest, so neither of these is refused.
        let _ = write!(
            out,
            "    let changed = match changed {{\n        Err(why) => Err(why),\n        Ok(it) => {{\n            it.put_back();\n            \
             match given {{ None => Err(ffi_runtime::gate::Status::Moved), Some(it) => Ok(it) }}\n        }}\n    }};\n{}    \
             let given = match changed {{\n        Err(why) => {{\n            {}\n        }}\n        \
             Ok(it) => it,\n    }};\n",
            (around.end)(&name),
            around.fail
        );
        Ok(Some(out))
    }

    /// A use that shares what it borrows.
    pub(super) fn used(&self, name: &str, is_option: bool) -> Result<Pass> {
        let end = match is_option {
            true => format!("if let Some(it) = {name} {{ it.end(); }}"),
            false => format!("{name}.end();"),
        };
        let value = match is_option {
            true => format!("match &{name} {{ None => None, Some(it) => Some(it.get()) }}"),
            false => format!("{name}.get()"),
        };
        Ok(Pass {
            undo: Some(end.clone()),
            end: Some(end),
            lender: if is_option {
                Lender::No
            } else {
                Lender::Shared
            },
            ..Pass::plain(value)
        })
    }

    /// The call, what comes after it, and what it gives.
    #[allow(clippy::expect_used)] // variant take signatures always carry their output slot.
    pub(super) fn body(
        &self,
        function: &Function,
        owner: Option<&Type>,
        sig: &Sig,
        args: &[(Arg, Type)],
        passes: &[Pass],
    ) -> Result<String> {
        let mut out = String::new();

        let around = Around {
            class: &|i| Ok(self.abi.object(i)),
            fail: "return call::code(why);",
            give: &|class, parts| {
                format!(
                    "    Some({class} {{ handle: call::handle(retained::Kept::new({parts})) }})\n"
                )
            },
            end: &|name| format!("    h{name}.end();\n"),
        };
        if let Some(body) = self.keeping(&around, function, owner, args, passes)? {
            return Ok(body);
        }
        if let Some(body) = self.changing(&around, function, owner, args, passes)? {
            return Ok(body + &self.give(function, sig, "given")?);
        }
        let Some(lending) = self.lending(function, owner, args, passes)? else {
            if let (Access::Take(Some(variant)), Some(Type::Object(_))) = (&function.access, owner)
            {
                let nothing = match sig.value() {
                    Ty::Void => "return 0;".into(),
                    value => format!(
                        "{}.put({}); return 0;",
                        raw(&sig.params.last().expect("variant output").0),
                        self.absent(value)?
                    ),
                };
                out = self.taken(owner, variant, function.is_group(), &nothing)?;
                out += &self.give(function, sig, "given")?;
                return Ok(out);
            }
            let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
            let value = self.value(function, owner, &values)?;
            let value = match &function.ok {
                Type::Ref(_, it) if it.is_plain() => format!("{value}.clone()"),
                _ => value,
            };
            let _ = writeln!(out, "    let given = {value};");
            ends(&mut out, passes, None);
            out += &self.give(function, sig, "given")?;
            return Ok(out);
        };
        out += &lending.lines;
        let (ret, lent) = (self.c(sig.value())?, &lending.lent);
        if lending.is_option && !lending.is_static {
            let none = match function.access == Access::Item {
                true => "missing()".to_string(),
                false => format!("c_out.put({}); return 0", self.absent(sig.value())?),
            };
            let _ = writeln!(out, "    if !is_some {{ {none}; }}");
        }
        let lent = if lending.is_one {
            format!("{lent}.near()")
        } else {
            lent.clone()
        };
        let _ = writeln!(out, "    {ret} {{ lent: {lent} }}");
        Ok(out)
    }

    /// The call of a function that gives a borrow, and what comes after it. It is none for any other.
    pub(super) fn lending(
        &self,
        function: &Function,
        owner: Option<&Type>,
        args: &[(Arg, Type)],
        passes: &[Pass],
    ) -> Result<Option<Lending>> {
        let mut out = String::new();
        let borrowed: Vec<Option<Arg>> = function
            .slots()
            .filter(|it| it.0.some().is_ref())
            .map(|it| it.1)
            .collect();
        let values: Vec<String> = passes.iter().map(|it| it.value.clone()).collect();
        let [lender] = borrowed[..] else {
            return match borrowed.is_empty() {
                true => Ok(None),
                false => Err("it gives more than one borrow".into()),
            };
        };
        if function.err.is_some() || function.oks().len() != 1 || function.is_group() {
            return Err("it gives a borrow beside another value".into());
        }
        let ty = &function.ok;
        let is_option = function.access == Access::Item || ty.some() != ty;
        let Type::Ref(m, target) = ty.some() else {
            return Err("it gives no borrow".into());
        };
        let (Type::Object(i) | Type::Slice(i)) = &**target else {
            return Err("it gives a borrow of a plain value".into());
        };
        let is_text = self.abi.api.objects[*i].form == Form::String;
        let is_one = matches!(**target, Type::Object(_));
        let made = |lines: String, lent: String, is_static: bool| Lending {
            lines,
            lent,
            is_option,
            is_static,
            is_one,
            object: *i,
            is_mut: *m == Mutability::Mut,
        };
        let at = match lender {
            None | Some(Arg::Static) => {
                let value = self.value(function, owner, &values)?;
                let _ = writeln!(out, "    let given = {value};");
                ends(&mut out, passes, None);
                if is_text || is_one || *m == Mutability::Mut {
                    return Err("it gives a `'static` borrow that isn't of a list".into());
                }
                let given = if is_option { "given" } else { "Some(given)" };
                return Ok(Some(made(out, format!("Borrow::View({given})"), true)));
            }
            Some(it) => args.iter().position(|own| own.0 == it),
        };
        let at = at.ok_or("it borrows from no argument")?;
        let inner = inside(&mut out, passes, at)?;
        let call = self.value(function, owner, &inner)?;
        let one = |it: &str| match is_one {
            true => format!("from_ref({it})"),
            false => it.to_string(),
        };
        let none = match (is_text, m) {
            (true, _) => "\"\"",
            (_, Mutability::Mut) => "&mut []",
            _ => "&[]",
        };
        let closure = match is_option {
            true => {
                out += "    let mut is_some = false;\n    let some = &mut is_some;\n";
                format!(
                    "match {call} {{\n        None => {none},\n        Some(it) => {{\n            *some = true;\n            {}\n        }}\n    }}",
                    one("it")
                )
            }
            false => one(&call),
        };
        out += &lend(args, passes, at, &closure, is_text, *m == Mutability::Mut)?;
        if matches!(passes[at].lender, Lender::Owned { is_exclusive: true })
            && passes[at]
                .end
                .as_ref()
                .is_some_and(|end| end.contains("guard_"))
        {
            let name = match args[at].0 {
                Arg::Param(n) => format!("a{n}"),
                _ => "own".into(),
            };
            let _ = writeln!(out, "    guard_{name}.end();");
        }
        Ok(Some(made(out, "lent".into(), false)))
    }

    /// Has `given` be the parts of one variant of a handle's value in a `Some`, or runs `nothing` and leaves any other where it is.
    pub(super) fn taken(
        &self,
        owner: Option<&Type>,
        variant: &str,
        is_group: bool,
        nothing: &str,
    ) -> Result<String> {
        let own = owner.ok_or("it has no type")?;
        let Type::Object(i) = own else {
            return Err("only a handle leaves a value where it is".into());
        };
        let object = &self.abi.api.objects[*i];
        let Form::Enum(all) = &object.form else {
            return Err("it has no variants".into());
        };
        let it = variant_of(all, &Some(variant.to_string())).ok_or("no such variant")?;
        let path = format!("{}::{}", self.path(own)?, ident(&it.name));
        let names: Vec<String> = (0..it.fields.len()).map(|n| format!("f{n}")).collect();
        let fields = it.fields.iter().zip(&names);
        let fields: Vec<String> = fields
            .map(|(field, name)| format!("{}: {name}", ident(&field.name)))
            .collect();
        let whole = match &names[..] {
            [it] if !is_group => it.clone(),
            _ => format!("({},)", names.join(", ")),
        };
        // Each variant has a getter too, and none may lend what isn't `Sync`.
        if !object.sync {
            return Err("it takes a variant of what isn't `Sync`".into());
        }
        let other = match all.len() {
            1 => "",
            _ => ", _other => unreachable!()",
        };
        Ok(format!(
            "    let is_it = match own.get_mut() {{ {path} {{ .. }} => true{} }};\n    if !is_it {{\n        call::put_back(own);\n        {nothing}\n    }}\n    \
             let given = match call::move_out(own) {{ {path} {{ {} }} => Some({whole}){other} }};\n",
            if all.len() == 1 { "" } else { ", _ => false" },
            fields.join(", ")
        ))
    }

    /// The new handle of a value.
    pub(super) fn handle(&self, i: usize, value: &str) -> String {
        let name = self.abi.object(i);
        match self.abi.api.objects[i].sync {
            true => format!("{name} {{ handle: call::handle({value}) }}"),
            false => {
                format!("{name} {{ handle: call::handle(call::handle(Exclusive::new({value}))) }}")
            }
        }
    }

    /// Gives C what a call gave.
    pub(super) fn give(&self, function: &Function, sig: &Sig, value: &str) -> Result<String> {
        let oks = function.oks();
        let one = |ty: &Type, value: &str| -> Result<String> {
            Ok(match ty.some() {
                it if self.borrowing(it).is_some() => {
                    return Err("it gives a value that borrows inside another value".into());
                }
                Type::Object(i) => {
                    let make = |value: &str| self.handle(*i, value);
                    match ty.some() == ty {
                        true => make(value),
                        false => format!(
                            "match {value} {{ None => None, Some(it) => Some({}) }}",
                            make("it")
                        ),
                    }
                }
                Type::Ref(_, it) => self.lower(it, &format!("{value}.clone()")),
                it => self.lower(it, value),
            })
        };
        if oks.len() == 1 && function.err.is_none() && !function.is_group() {
            let made = one(&oks[0], value)?;
            return Ok(match (&oks[0], sig.value()) {
                (Type::Unit, _) => format!("    {value}\n"),
                (ty, Ty::Handle { .. }) if ty.is_object() => format!("    Some({made})\n"),
                _ => format!("    {made}\n"),
            });
        }
        let names: Vec<String> = (0..oks.len()).map(|n| format!("r{n}")).collect();
        let write = |name: &str, ty: &Type, value: &str| -> Result<String> {
            Ok(match ty {
                Type::Unit => String::new(),
                ty if ty.is_object() => {
                    format!(
                        "            {}.put(Some({}));\n",
                        raw(name),
                        one(ty, value)?
                    )
                }
                ty => format!("            {}.put({});\n", raw(name), one(ty, value)?),
            })
        };
        let mut writes = String::new();
        for (n, ty) in oks.iter().enumerate() {
            writes += &write(&Abi::out(function, n), ty, &names[n])?;
        }
        let is_whole =
            oks.len() == 1 && !matches!(&function.ok, Type::Tuple(_) if !function.ok.is_plain());
        let pattern = match is_whole && !function.is_group() {
            true => "r0".to_string(),
            false => format!("({},)", names.join(", ")),
        };
        Ok(match (&function.err, function.is_group()) {
            (Some(err), _) => format!(
                "    match {value} {{\n        Ok({pattern}) => {{\n{writes}            true\n        }}\n        Err(it) => {{\n{}            false\n        }}\n    }}\n",
                write("err", err, "it")?
            ),
            (None, true) => format!(
                "    match {value} {{\n        Some({pattern}) => {{\n{writes}            true\n        }}\n        None => false,\n    }}\n"
            ),
            (None, false) => format!("    let {pattern} = {value};\n{writes}"),
        })
    }

    /// The expression of the call.
    pub(super) fn value(
        &self,
        function: &Function,
        owner: Option<&Type>,
        pass: &[String],
    ) -> Result<String> {
        let api = self.abi.api;
        let all = pass.join(", ");
        let first = pass.first().map_or("", String::as_str);
        // Whose field it is: a `&` before it would be the field's.
        let owner_place = first.strip_prefix('&').unwrap_or(first);
        let form = match owner {
            Some(Type::Object(i)) => Some(api.objects[*i].form.clone()),
            Some(Type::Record(i)) => Some(Form::Struct(api.records[*i].fields.clone())),
            Some(Type::Enum(i)) => Some(Form::Enum(api.enums[*i].variants.clone())),
            _ => None,
        };
        let form = form.as_ref();
        let path = || self.path(owner.ok_or("it has no type")?);
        let fields_of = |fields: &[Field], value: &dyn Fn(usize) -> String| {
            let all = fields.iter().enumerate();
            let all: Vec<String> = all
                .map(|(n, it)| format!("{}: {}", ident(&it.name), value(n)))
                .collect();
            all.join(", ")
        };
        Ok(match &function.access {
            Access::Call => {
                let source = self.sources.functions.get(&function.path);
                let source = source.ok_or("no source has it")?;
                match owner {
                    Some(_) => format!("{}::{}({all})", path()?, ident(function.name())),
                    None => format!("{}({all})", self.public(source)?),
                }
            }
            Access::From { fallible } => {
                let (from, how) = match fallible {
                    true => ("TryFrom", "try_from"),
                    false => ("From", "from"),
                };
                let source = function.params.first().ok_or("it converts nothing")?;
                let source = self.own(&source.ty)?;
                format!("<{} as {from}<{source}>>::{how}({all})", path()?)
            }
            Access::Into => format!(
                "<{} as From<{}>>::from({all})",
                self.own(&function.ok)?,
                path()?
            ),
            Access::Make(variant) => match form {
                Some(Form::Tuple(_)) => format!("({all},)"),
                Some(Form::Array(..)) => format!("[{all}]"),
                Some(Form::Struct(fields)) => {
                    format!(
                        "{} {{ {} }}",
                        path()?,
                        fields_of(fields, &|n| pass[n].clone())
                    )
                }
                Some(Form::Enum(all)) => {
                    let it = variant_of(all, variant).ok_or("no such variant")?;
                    let name = format!("{}::{}", path()?, ident(&it.name));
                    match it.fields.is_empty() {
                        true => name,
                        false => format!(
                            "{name} {{ {} }}",
                            fields_of(&it.fields, &|n| pass[n].clone())
                        ),
                    }
                }
                _ => return Err("no such type".into()),
            },
            Access::Which => {
                let Some(Form::Enum(variants)) = form else {
                    return Err("no such type".into());
                };
                let kind = self.kind(function).ok_or("it gives no enumeration")?;
                let path = path()?;
                let arms: String = variants
                    .iter()
                    .enumerate()
                    .map(|(n, it)| {
                        let name = ident(&it.name);
                        let rest = if it.fields.is_empty() { "" } else { " { .. }" };
                        let own = match self.for_python {
                            true => n.to_string(),
                            false => format!("{kind}::{name}"),
                        };
                        format!("{path}::{name}{rest} => {own}, ")
                    })
                    .collect();
                format!("match {all} {{ {arms}}}")
            }
            Access::Take(_) => match form {
                Some(Form::Struct(fields)) => {
                    let names = |n: usize| format!("f{n}");
                    let parts: Vec<String> = (0..fields.len()).map(names).collect();
                    let whole = match parts.len() {
                        1 => parts[0].clone(),
                        _ => format!("({},)", parts.join(", ")),
                    };
                    format!(
                        "{{ let {} {{ {} }} = {first}; {whole} }}",
                        path()?,
                        fields_of(fields, &names)
                    )
                }
                Some(Form::Tuple(_)) => first.to_string(),
                Some(Form::Array(n, _)) => {
                    let parts: Vec<String> = (0..*n).map(|n| format!("f{n}")).collect();
                    let parts = parts.join(", ");
                    format!("{{ let [{parts}] = {first}; ({parts},) }}")
                }
                _ => return Err("it takes one variant apart".into()),
            },
            Access::Get(variant, n) => match form {
                Some(Form::Struct(fields)) => self.lend(
                    &fields[*n].ty,
                    &format!("{owner_place}.{}", ident(&fields[*n].name)),
                    false,
                ),
                Some(Form::Tuple(all)) => self.lend(&all[*n], &format!("{owner_place}.{n}"), false),
                Some(Form::Array(_, it)) => self.lend(it, &format!("{owner_place}[{n}]"), false),
                Some(Form::Enum(all)) => {
                    let it = variant_of(all, variant).ok_or("no such variant")?;
                    let field = &it.fields[*n];
                    let lent = self.lend(&field.ty, "it", true);
                    let lent = match field.ty {
                        Type::Option(_) => lent,
                        _ => format!("Some({lent})"),
                    };
                    let is_only = all.len() == 1;
                    format!(
                        "match {first} {{ {}::{} {{ {}: it, .. }} => {lent}{} }}",
                        path()?,
                        ident(&it.name),
                        ident(&field.name),
                        if is_only { "" } else { ", _ => None" }
                    )
                }
                _ => return Err("no such field".into()),
            },
            Access::New => format!("std::vec::Vec::with_capacity({all})"),
            Access::Zeroed => match form {
                Some(Form::List(it)) => {
                    let zero = self.zero(it).filter(|_| self.is_same(it));
                    let zero = zero.ok_or("only a list of numbers is filled with zeros")?;
                    format!("call::zeroed({all}, {zero})")
                }
                _ => return Err("only a list is filled with zeros".into()),
            },
            Access::Push => format!("{first}.push({})", pass[1]),
            Access::Pop => match function.is_group() {
                true => format!("match {first}.pop() {{ None => None, Some(it) => Some((it,)) }}"),
                false => format!("{first}.pop()"),
            },
            Access::Item => match form {
                Some(Form::List(it)) => {
                    let lent = self.lend(it, "it", true);
                    match it.is_plain() && !self.for_python {
                        true => format!(
                            "match {first}.get({}) {{ None => missing(), Some(it) => {lent} }}",
                            pass[1]
                        ),
                        // The caller of this looks at whether it is there.
                        false => format!(
                            "match {first}.get({}) {{ None => None, Some(it) => Some({lent}) }}",
                            pass[1]
                        ),
                    }
                }
                _ => return Err("only a list has items".into()),
            },
            Access::Clone => match form {
                Some(Form::String) => format!("std::string::String::from({first})"),
                Some(Form::List(_)) => format!("{first}.to_vec()"),
                _ => format!("{owner_place}.clone()"),
            },
            Access::Eq => format!("{first} == {}", pass[1]),
            Access::Hash => {
                let borrow = if form.is_some_and(Form::is_sliced) {
                    "&"
                } else {
                    ""
                };
                if self.for_python {
                    format!("cpython_glue::protocols::hash(keys, {borrow}{first})")
                } else {
                    format!("std::hash::hash_one({borrow}{first})")
                }
            }
            Access::Debug if form.is_some_and(Form::is_sliced) => format!("call::debug(&{first})"),
            Access::Debug => format!("call::debug({first})"),
        })
    }

    /// C's enum of the variants, which a `which` gives.
    pub(super) fn kind(&self, function: &Function) -> Option<String> {
        match function.ok {
            Type::Enum(i) => Some(self.abi.enumeration(i)),
            _ => None,
        }
    }

    /// What a field at this place gives: a plain one's copy, or else a borrow. The place may be a reference to it.
    pub(super) fn lend(&self, ty: &Type, place: &str, is_ref: bool) -> String {
        let form = |ty: &Type| match ty {
            Type::Object(i) => Some(&self.abi.api.objects[*i].form),
            _ => None,
        };
        let lent = |ty: &Type, place: &str, is_ref: bool| match form(ty) {
            Some(Form::String) => format!("{place}.as_str()"),
            Some(Form::List(_)) => format!("{place}.as_slice()"),
            _ if is_ref => place.to_string(),
            _ => format!("&{place}"),
        };
        match ty {
            ty if ty.is_plain() => format!("{place}.clone()"),
            Type::Ref(..) if is_ref => format!("*{place}"),
            Type::Ref(..) => place.to_string(),
            Type::Option(it) => {
                let target = if is_ref {
                    place.to_string()
                } else {
                    format!("&{place}")
                };
                format!(
                    "match {target} {{ None => None, Some(it) => Some({}) }}",
                    lent(it, "it", true)
                )
            }
            ty => lent(ty, place, is_ref),
        }
    }
}
