//! Rust that calls the safe API of a crate for another language, whatever that language makes of its handles. It borrows what a
//! call reads, moves out what it takes once every check has passed, calls, and has what comes back own its memory or name what
//! lent it. Nothing here is proven: tests check it.

use crate::ir::{Access, Api, Arg, Field, Form, Function, Mutability, Type, Variant};
use rattle_ir::plant;

/// The Rust of one API.
#[derive(Clone, Copy)]
pub struct Rust<'a> {
    pub api: &'a Api,
}

/// One call, in the order that it runs. Each part may use `?` on a check that fails with an `rt::Status`.
#[derive(Default)]
pub struct Call {
    /// Borrows what it only reads or changes, and reserves what it takes.
    checks: Vec<String>,
    /// How many handles it may take the value of.
    takes: usize,
    /// Commits to what it takes, and moves that out.
    moves: Vec<String>,
    /// The value that Rust gives.
    pub value: String,
    /// What ends the borrow that a moved value had.
    ends: Vec<String>,
    /// What each slot that borrows names as its lender.
    lends: Vec<Option<String>>,
}

impl Call {
    /// Everything up to the call, and the call.
    pub fn before(&self) -> String {
        let mut all = self.checks.clone();
        if !self.moves.is_empty() {
            all.insert(
                0,
                format!("let mut takes = rt::Takes::<{}>::default();", self.takes),
            );
            all.extend(self.moves.iter().cloned());
            all.push("drop(takes);".into());
        }
        let value = [format!("let given = {};", self.value)];
        let order = plant!([&value[..], &self.ends], "early-end" => [&self.ends, &value[..]]);
        all.extend(order.concat());
        all.join("\n\t\t")
    }
}

/// The local that has an argument.
pub fn local(arg: Arg) -> String {
    match arg {
        Arg::Param(n) => format!("a{n}"),
        _ => "own".into(),
    }
}

impl Rust<'_> {
    /// The Rust path of an item.
    pub fn path(&self, path: &[String]) -> String {
        let segments: Vec<String> = path.iter().map(|it| ident(it)).collect();
        format!("::{}", segments.join("::"))
    }

    /// The Rust type `ty`, with each lifetime of an object `'static`.
    pub fn ty(&self, ty: &Type) -> String {
        match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(int) => int.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::Array(n, it) => format!("[{}; {n}]", self.ty(it)),
            Type::Option(it) => format!("::std::option::Option<{}>", self.ty(it)),
            Type::Result(ok, err) => {
                format!("::std::result::Result<{}, {}>", self.ty(ok), self.ty(err))
            }
            Type::Ref(Mutability::Not, it) => format!("&{}", self.ty(it)),
            Type::Ref(Mutability::Mut, it) => format!("&mut {}", self.ty(it)),
            Type::Record(i) => self.path(&self.api.records[*i].path),
            // The place of a variant.
            Type::Enum(i) if self.api.enums[*i].is_kind => "i32".into(),
            Type::Enum(i) => self.path(&self.api.enums[*i].path),
            Type::Tuple(all) => self.tuple(all),
            Type::Closure(_) => "()".into(),
            Type::Slice(i) => match &self.api.objects[*i].form {
                Form::List(it) => format!("[{}]", self.ty(it)),
                _ => "str".into(),
            },
            Type::Object(i) => {
                let object = &self.api.objects[*i];
                match (&object.form, object.lifetimes) {
                    (Form::String, _) => "::std::string::String".into(),
                    (Form::List(it), _) => format!("::std::vec::Vec<{}>", self.ty(it)),
                    (Form::Array(n, it), _) => format!("[{}; {n}]", self.ty(it)),
                    (Form::Tuple(all), _) => self.tuple(all),
                    (_, 0) => self.path(&object.path),
                    (_, n) => {
                        let lifetimes = vec!["'static"; n].join(", ");
                        format!("{}<{lifetimes}>", self.path(&object.path))
                    }
                }
            }
        }
    }

    fn tuple(&self, all: &[Type]) -> String {
        let all: String = all.iter().map(|it| self.ty(it) + ", ").collect();
        format!("({all})")
    }

    /// The runtime's type of the handles of an object, to call its functions on.
    pub fn holder(&self, i: usize) -> String {
        format!("rt::Object::<{}>", self.ty(&Type::Object(i)))
    }

    /// The call of `function`, a method of `owner` if it has one. `raw` gives what the language passes for an argument: a handle
    /// or an `rt::Ref` for what owns or borrows an object, the Rust value of a plain one, or a closure.
    pub fn call(
        &self,
        function: &Function,
        owner: Option<&Type>,
        at: &str,
        raw: &dyn Fn(Arg) -> String,
    ) -> Call {
        let mut call = Call::default();
        let mut pass = Vec::new();
        let own = match (function.receiver, owner) {
            (Some(it), Some(owner)) => Some((Arg::Receiver, it.of(self.api, owner))),
            _ => None,
        };
        let params = function.params.iter().enumerate();
        let params = params.map(|(n, it)| (Arg::Param(n), it.ty.clone()));
        for (arg, ty) in own.into_iter().chain(params) {
            let keeps = function.keeps() == Some(arg);
            pass.push(self.argument(&mut call, &ty, arg, &raw(arg), keeps, at));
        }
        if !call.moves.is_empty() {
            let commit = plant!("takes.commit();", "used-after-move" => "");
            call.moves.insert(0, commit.into());
        }
        self.take(function, owner, &raw(Arg::Receiver), &mut call);
        call.value = self.value(function, owner, &pass);
        call.lends = function
            .slots()
            .map(|(ty, lender)| {
                ty.some()
                    .is_ref()
                    .then(|| self.lender(function, owner, lender))
            })
            .collect();
        call
    }

    /// Adds what a call does with one argument, and gives the expression that passes it.
    fn argument(
        &self,
        call: &mut Call,
        ty: &Type,
        arg: Arg,
        raw: &str,
        keeps: bool,
        at: &str,
    ) -> String {
        let name = local(arg);
        let some = ty.some();
        let is_option = some != ty;
        if let Type::Object(i) = some {
            let holder = self.holder(*i);
            call.takes += 1;
            let (check, take) = (
                format!("{holder}::reserve({raw}, &mut takes, AT)?"),
                format!("{holder}::taken({raw})"),
            );
            match is_option {
                true => {
                    call.checks
                        .push(format!("if !{raw}.is_null() {{ {check}; }}"));
                    call.moves
                        .push(format!("let {name} = (!{raw}.is_null()).then(|| {take});"));
                }
                false => {
                    call.checks.push(format!("{check};"));
                    call.moves.push(plant!(
                        format!("let {name} = {take};"),
                        "silent-copy" => match self.api.objects[*i].form.is_bytes() {
                            true => format!("let {name} = {take}.to_vec();"),
                            false => format!("let {name} = {take};"),
                        },
                    ));
                }
            }
            if self.api.objects[*i].lifetimes > 0 {
                let end = format!("{holder}::end({raw})");
                call.ends.push(match is_option {
                    true => format!("if !{raw}.is_null() {{ {end}; }}"),
                    false => format!("{end};"),
                });
            }
            return name;
        }
        let Type::Ref(m, target) = some else {
            call.checks.push(format!("let {name} = {raw};"));
            return name;
        };
        let is_mut = *m == Mutability::Mut;
        let (borrow, pass) = match &**target {
            // What the call leaves in it goes back to the caller.
            it if it.is_plain() => {
                let word = if is_mut { "mut " } else { "" };
                call.checks.push(format!("let {word}{name} = {raw};"));
                return format!("&{word}{name}");
            }
            Type::Closure(_) => return raw.to_string(),
            Type::Object(i) | Type::Slice(i) if keeps => {
                call.checks.push(format!(
                    "let {name} = {}::borrow_arc({raw}, AT)?.held_by(c\"{at}\");",
                    self.holder(*i)
                ));
                let value = format!("{name}.lent()");
                return match self.api.objects[*i].form.is_sliced() {
                    true => format!("&{value}[..]"),
                    false => value,
                };
            }
            Type::Slice(i) => match (is_mut, &self.api.objects[*i].form) {
                (false, Form::List(it)) => {
                    let ty = self.ty(it);
                    (format!("rt::Lent::<[{ty}]>::slice({raw}, AT)?"), "")
                }
                (true, form) if form.is_bytes() => {
                    (format!("rt::LentMut::<u8>::slice({raw}, AT)?"), "")
                }
                (true, _) => (
                    format!("{}::borrow_mut({raw}, AT)?", self.holder(*i)),
                    "[..]",
                ),
                (false, _) => (format!("rt::Lent::<str>::text({raw}, AT)?"), ""),
            },
            Type::Object(i) => {
                let how = match (is_mut, self.api.objects[*i].sync) {
                    (true, _) => "borrow_mut",
                    (false, true) => "used",
                    (false, false) => "used_alone",
                };
                (format!("{}::{how}({raw}, AT)?", self.holder(*i)), "")
            }
            _ => return raw.to_string(),
        };
        let word = if is_mut { "mut " } else { "" };
        if is_option {
            call.checks.push(format!(
                "let {name} = if {raw}.is_none() {{ None }} else {{ Some({borrow}) }};"
            ));
            return format!("{name}.as_deref()");
        }
        call.checks.push(format!("let {word}{name} = {borrow};"));
        match pass {
            "" => format!("&{word}*{name}"),
            part => format!("&{word}{name}{part}"),
        }
    }

    /// Has a call that takes one variant apart leave any other where it is.
    fn take(&self, function: &Function, owner: Option<&Type>, raw: &str, call: &mut Call) {
        let (Access::Take(Some(variant)), Some(Type::Object(i))) = (&function.access, owner) else {
            return;
        };
        let holder = self.holder(*i);
        let is_it = format!(
            "matches!({holder}::reserved({raw}), {}::{} {{ .. }})",
            self.path(&self.api.objects[*i].path),
            ident(variant)
        );
        call.moves = vec![
            format!("let is_it = {is_it};"),
            "if is_it { takes.commit(); }".into(),
            format!("let own = is_it.then(|| {holder}::taken({raw}));"),
        ];
    }

    /// The expression of what Rust gives.
    fn value(&self, function: &Function, owner: Option<&Type>, pass: &[String]) -> String {
        let all = pass.join(", ");
        let own = owner.map_or(String::new(), |it| self.ty(it));
        // A pattern has no lifetimes.
        let path =
            (owner.and_then(|it| self.api.path(it))).map_or(String::new(), |it| self.path(it));
        let form = match owner {
            Some(Type::Object(i)) => Some(self.api.objects[*i].form.clone()),
            Some(Type::Record(i)) => Some(Form::Struct(self.api.records[*i].fields.clone())),
            Some(Type::Enum(i)) => Some(Form::Enum(self.api.enums[*i].variants.clone())),
            _ => None,
        };
        let form = form.as_ref();
        // An object is behind the guard of its borrow.
        let place = match owner {
            Some(Type::Object(_)) => "&*own",
            _ => "&own",
        };
        match &function.access {
            Access::Call => {
                let name = ident(function.name());
                match owner {
                    Some(_) => format!("<{own}>::{name}({all})"),
                    None => format!("{}({all})", self.path(&function.path)),
                }
            }
            Access::From { fallible } => {
                let (from, how) = match fallible {
                    true => ("TryFrom", "try_from"),
                    false => ("From", "from"),
                };
                let source = function
                    .params
                    .first()
                    .map_or("_".into(), |it| self.ty(&it.ty));
                format!("<{own} as ::std::convert::{from}<{source}>>::{how}({all})")
            }
            Access::Into => {
                let ok = self.ty(&function.ok);
                format!("<{ok} as ::std::convert::From<{own}>>::from({all})")
            }
            Access::Make(variant) => match form {
                Some(Form::Tuple(_)) => format!("({all},)"),
                Some(Form::Array(..)) => format!("[{all}]"),
                Some(Form::Struct(fields)) => fields_of(&path, None, fields, |n| pass[n].clone()),
                Some(Form::Enum(all)) => match variant_of(all, variant) {
                    Some(it) => fields_of(&path, Some(it), &it.fields, |n| pass[n].clone()),
                    None => String::new(),
                },
                _ => String::new(),
            },
            Access::Which => {
                let Some(Form::Enum(variants)) = form else {
                    return String::new();
                };
                let arms = variants.iter().enumerate().map(|(n, it)| {
                    let number = plant!(n, "wrong-variant" => n ^ 1);
                    format!("{path}::{} {{ .. }} => {number}, ", ident(&it.name))
                });
                format!("match {all} {{ {}}}", arms.collect::<String>())
            }
            Access::Take(variant) => {
                let parts = |fields: usize| {
                    let all: Vec<String> = (0..fields).map(|n| format!("f{n}")).collect();
                    match (
                        fields,
                        matches!(function.oks(), [Type::Option(_)]) && function.is_group(),
                    ) {
                        (1, false) => all.concat(),
                        _ => format!("({},)", all.join(", ")),
                    }
                };
                let names = |n: usize| format!("f{n}");
                match form {
                    Some(Form::Struct(fields)) => {
                        let pattern = fields_of(&path, None, fields, names);
                        format!("{{ let {pattern} = own; {} }}", parts(fields.len()))
                    }
                    Some(Form::Array(n, _)) => {
                        let all: Vec<String> = (0..*n).map(names).collect();
                        format!("{{ let [{}] = own; {} }}", all.join(", "), parts(*n))
                    }
                    Some(Form::Enum(all)) => match variant_of(all, variant) {
                        Some(it) => {
                            let pattern = fields_of(&path, Some(it), &it.fields, names);
                            let parts = parts(it.fields.len());
                            format!("match own {{ Some({pattern}) => Some({parts}), _ => None }}")
                        }
                        None => String::new(),
                    },
                    _ => "own".into(),
                }
            }
            Access::Get(variant, n) => match form {
                Some(Form::Struct(fields)) => {
                    let place = format!("(&own.{})", ident(&fields[*n].name));
                    self.lend(&fields[*n].ty, &place)
                }
                Some(Form::Tuple(all)) => self.lend(&all[*n], &format!("(&own.{n})")),
                Some(Form::Array(_, it)) => self.lend(it, &format!("(&own[{n}])")),
                Some(Form::Enum(all)) => {
                    let Some(it) = variant_of(all, variant) else {
                        return String::new();
                    };
                    let field = &it.fields[*n];
                    let lent = self.lend(&field.ty, "it");
                    let lent = match field.ty {
                        Type::Option(_) => lent,
                        _ => format!("Some({lent})"),
                    };
                    format!(
                        "match {place} {{ {path}::{} {{ {}: it, .. }} => {lent}, _ => None }}",
                        ident(&it.name),
                        ident(&field.name)
                    )
                }
                _ => String::new(),
            },
            Access::New => format!("::std::vec::Vec::with_capacity({all})"),
            Access::Zeroed => format!("::std::vec![::std::default::Default::default(); {all}]"),
            Access::Push => format!("::std::vec::Vec::push({all})"),
            Access::Pop => match function.is_group() {
                true => format!("::std::vec::Vec::pop({all}).map(|it| (it,))"),
                false => format!("::std::vec::Vec::pop({all})"),
            },
            Access::Item => match form {
                Some(Form::List(it)) => self.lend(it, "(&own[a0])"),
                _ => String::new(),
            },
            Access::Clone => match form.is_some_and(Form::is_sliced) {
                true => "::std::borrow::ToOwned::to_owned(&*own)".into(),
                false => format!("<{own} as ::std::clone::Clone>::clone({all})"),
            },
            Access::Eq => format!("*{} == *{}", pass[0], pass[1]),
            Access::Hash => format!("rt::hash({all})"),
            Access::Debug => format!("::std::format!(\"{{:?}}\", {all})"),
        }
    }

    /// What a field or an item at `place`, a `&` of it, gives: a plain one's copy, or else a borrow.
    fn lend(&self, ty: &Type, place: &str) -> String {
        let is_sliced =
            |ty: &Type| matches!(ty, Type::Object(i) if self.api.objects[*i].form.is_sliced());
        match ty {
            ty if ty.is_plain() => format!("::std::clone::Clone::clone({place})"),
            Type::Option(it) => match &**it {
                Type::Ref(..) => format!("*{place}"),
                it if is_sliced(it) => format!("{place}.as_deref()"),
                _ => format!("{place}.as_ref()"),
            },
            Type::Ref(..) => format!("*{place}"),
            ty if is_sliced(ty) => format!("&{place}[..]"),
            _ => place.to_string(),
        }
    }

    /// The expression that names what lends a borrow which a call returns.
    fn lender(&self, function: &Function, owner: Option<&Type>, lender: Option<Arg>) -> String {
        let of_static = "rt::Lend::STATIC".to_string();
        let ty = match (lender, function.receiver, owner) {
            (None | Some(Arg::Static), ..) => return of_static,
            (Some(Arg::Receiver), Some(receiver), Some(owner)) => receiver.of(self.api, owner),
            (Some(Arg::Param(n)), ..) => function.params[n].ty.clone(),
            _ => return of_static,
        };
        let name = lender.map_or(String::new(), local);
        if ty.some() != &ty {
            return format!("{name}.as_ref().map_or(rt::Lend::STATIC, |it| it.lends())");
        }
        let is_exclusive = match &ty {
            Type::Ref(Mutability::Mut, it) => match **it {
                Type::Slice(i) => !self.api.objects[i].form.is_bytes(),
                _ => true,
            },
            _ => false,
        };
        plant!(
            match is_exclusive {
                true => format!("{name}.lends_mut()"),
                false => format!("{name}.lends()"),
            },
            "lent-forever" => of_static,
        )
    }

    /// The `rt::Ref` of the borrow `value`, which slot `n` of a call has.
    pub fn borrow(&self, call: &Call, n: usize, ty: &Type, value: &str) -> String {
        let lend = call.lends[n].clone().unwrap_or_default();
        let make = |value: &str| {
            let how = match ty.some() {
                Type::Ref(Mutability::Mut, _) => "slice_mut",
                ty => match ty.base() {
                    Type::Slice(i) if self.api.objects[*i].form == Form::String => "text",
                    Type::Slice(_) => "slice",
                    _ => "new",
                },
            };
            format!("rt::Ref::{how}({value}, {lend})")
        };
        match ty.some() == ty {
            true => make(value),
            false => format!(
                "match {value} {{ Some(it) => {}, None => rt::Ref::NONE }}",
                make("it")
            ),
        }
    }

    /// The new handle of the object `value`, which borrows what `call` kept if `function` says so.
    pub fn own(&self, function: &Function, ty: &Type, value: &str) -> String {
        let Type::Object(i) = ty.some() else {
            return String::new();
        };
        let holder = self.holder(*i);
        let make = |value: &str| match (function.keeps(), &function.access) {
            (Some(arg), _) => {
                format!(
                    "{holder}::holding({value}, Some(rt::Loan::new({})))",
                    local(arg)
                )
            }
            // A clone of what borrows borrows the same.
            (None, Access::Clone) if self.api.objects[*i].lifetimes > 0 => {
                format!("{holder}::holding({value}, own.loan())")
            }
            _ => format!("{holder}::new({value})"),
        };
        match ty.some() == ty {
            true => make(value),
            false => format!(
                "match {value} {{ Some(it) => {}, None => ::std::ptr::null() }}",
                make("it")
            ),
        }
    }
}

fn variant_of<'a>(all: &'a [Variant], name: &Option<String>) -> Option<&'a Variant> {
    all.iter().find(|it| Some(&it.name) == name.as_ref())
}

/// `ty { field: .. }`, as a value or a pattern, which Rust takes for a tuple struct too.
fn fields_of(
    ty: &str,
    variant: Option<&Variant>,
    fields: &[Field],
    value: impl Fn(usize) -> String,
) -> String {
    let variant = variant.map_or(String::new(), |it| format!("::{}", ident(&it.name)));
    let all: Vec<String> = (fields.iter().enumerate())
        .map(|(n, it)| format!("{}: {}", ident(&it.name), value(n)))
        .collect();
    format!("{ty}{variant} {{ {} }}", all.join(", "))
}

/// A Rust identifier, raw where it is a keyword.
pub fn ident(name: &str) -> String {
    const WORDS: &str = " abstract as async await become box break const continue do dyn else enum extern false final fn for gen \
        if impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe \
        unsized use virtual where while yield ";
    match WORDS.contains(&format!(" {name} ")) {
        true => format!("r#{name}"),
        false => name.into(),
    }
}
