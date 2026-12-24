//! Rust that calls the safe API of a crate with no C ABI between, for a binding that makes Rust values of its language's own.
//!
//! The binding turns each argument into what [`Given`] says. This writes what every such binding does with them: it borrows
//! handles and moves values out of them as Rust's rules allow, calls, and has what comes back own its memory or keep its borrow.
//! Nothing here is proven: tests check it.

use crate::ir::{
    Access, Api, Arg, Collection, Field, Function, Mutability, Receiver, Type, Variant,
};
use rattle_ir::plant;

#[cfg(test)]
mod test;

/// What a binding made of one argument.
pub enum Given {
    /// The expression that passes it.
    Value(String),
    /// The local with the handle of an object, and how the call uses its value.
    Handle(usize, String, Receiver),
}

/// How the value of a class crosses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// It is `Copy`, and no call changes it in place: an instance has the value itself.
    Plain,
    /// An instance has a handle, which each use checks.
    Handle,
}

/// The bytes that a call lends, for as long as the language reads them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lending {
    /// The one argument that they are of.
    pub lender: Arg,
    pub mutability: Mutability,
}

type Result<T> = std::result::Result<T, String>;

/// Refuses a name with the reason.
fn refuse<T>(at: &str, why: &str) -> Result<T> {
    Err(format!("{at}: {why}, which this binding doesn't have"))
}

/// The Rust of one API.
#[derive(Clone, Copy)]
pub struct Direct<'a> {
    pub api: &'a Api,
}

impl Direct<'_> {
    /// The Rust path of an item.
    pub fn path(&self, path: &[String]) -> String {
        let segments: Vec<String> = path.iter().map(|it| ident(it)).collect();
        format!("::{}", segments.join("::"))
    }

    /// The Rust type `ty`.
    pub fn rust(&self, ty: &Type) -> String {
        match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(int) => int.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::Str => "str".into(),
            Type::String => "::std::string::String".into(),
            Type::Slice => "[u8]".into(),
            Type::Vec => "::std::vec::Vec<u8>".into(),
            Type::Array(n) => format!("[u8; {n}]"),
            Type::List(Collection::Vec, it) => format!("::std::vec::Vec<{}>", self.rust(it)),
            Type::List(Collection::Slice, it) => format!("[{}]", self.rust(it)),
            Type::List(Collection::Array(n), it) => format!("[{}; {n}]", self.rust(it)),
            Type::Option(it) => format!("::std::option::Option<{}>", self.rust(it)),
            Type::Result(ok, err) => {
                format!(
                    "::std::result::Result<{}, {}>",
                    self.rust(ok),
                    self.rust(err)
                )
            }
            Type::Ref(Mutability::Not, it) => format!("&{}", self.rust(it)),
            Type::Ref(Mutability::Mut, it) => format!("&mut {}", self.rust(it)),
            Type::Record(_) | Type::Enum(_) | Type::Object(_) => self
                .api
                .path(ty)
                .map(|it| self.path(it))
                .unwrap_or_default(),
            Type::Tuple(elements) => {
                let all: String = elements.iter().map(|it| self.rust(it) + ", ").collect();
                format!("({all})")
            }
            Type::Closure(_) => "()".into(),
        }
    }

    /// How a class crosses that the language only sees from outside: an object, or a `Copy` type with private fields.
    pub fn kind(&self, ty: &Type) -> Option<Kind> {
        match ty {
            Type::Object(i) if self.api.objects[*i].copy => Some(Kind::Plain),
            Type::Object(_) => Some(Kind::Handle),
            Type::Record(i) => self.api.records[*i].opaque.map(|_| Kind::Plain),
            _ => None,
        }
    }

    // ---- What such a binding refuses, by name

    /// Checks that a binding can take and give all that the API has.
    pub fn check(&self) -> Result<()> {
        for it in &self.api.objects {
            let at = it.path.join("::");
            if !it.send {
                return refuse(&at, "it isn't `Send`");
            }
            if it.lifetimes > 0 || it.traits.borrows {
                return refuse(&at, "it has a lifetime");
            }
            if it.traits.eq {
                return refuse(&at, "it has a `==` of its own");
            }
        }
        for (ty, fields) in self.fields() {
            if let Some(it) = fields.iter().find(|it| self.value(&it.ty, true).is_err()) {
                self.value(&it.ty, true).map_err(|why| {
                    let at = self.api.path(&ty).map(|it| it.join("::"));
                    format!("{}'s field {}: {why}", at.unwrap_or_default(), it.name)
                })?;
            }
        }
        for (owner, function) in self.api.all() {
            let at = |part: &str| {
                let part = if part.is_empty() {
                    String::new()
                } else {
                    format!("'s {part}")
                };
                format!("{}{part}", function.path.join("::"))
            };
            let is_plain = owner
                .as_ref()
                .is_some_and(|it| self.kind(it) != Some(Kind::Handle));
            if is_plain && function.receiver == Some(Receiver::Mut) {
                return refuse(&at("receiver"), "it changes a value in place");
            }
            if function.holds {
                return refuse(&at("result"), "it is an object that borrows");
            }
            if function.strict() {
                return refuse(&at("result"), "it borrows an object that isn't `Clone`");
            }
            for it in &function.params {
                self.param(&it.ty)
                    .map_err(|why| format!("{}: {why}", at(&it.name)))?;
            }
            let given = |ty: &Type, part: &str| {
                (self.value(&owned(ty), true)).map_err(|why| format!("{}: {why}", at(part)))
            };
            match (&function.ok, self.lending(function)) {
                (_, Some(_)) => {}
                (ok, None) if has_mut(ok) => {
                    return refuse(&at("result"), "it is a `&mut` that no view can hold");
                }
                (ok, None) => given(ok, "result")?,
            }
            match &function.err {
                None => {}
                Some(err @ (Type::Record(_) | Type::Enum(_) | Type::Object(_))) => {
                    given(err, "error")?;
                }
                Some(_) => return refuse(&at("error"), "it has no name"),
            }
        }
        Ok(())
    }

    /// The fields of each record and variant that crosses by value.
    fn fields(&self) -> Vec<(Type, &[Field])> {
        let records = self.api.records.iter().enumerate();
        let records = records.map(|(i, it)| (Type::Record(i), &it.fields[..]));
        let enums = self.api.enums.iter().enumerate();
        let variants = enums.flat_map(|(i, it)| {
            (it.variants.iter()).map(move |it| (Type::Enum(i), &it.fields[..]))
        });
        records.chain(variants).collect()
    }

    /// Whether a parameter of this type can cross.
    fn param(&self, ty: &Type) -> Result<()> {
        let is_handle = |ty: &Type| self.kind(ty) == Some(Kind::Handle);
        match ty {
            Type::Ref(Mutability::Mut, inner) if is_handle(inner) => Ok(()),
            Type::Ref(Mutability::Mut, _) => Err("a `&mut` of what isn't an object".into()),
            Type::Closure(_) => Err("a callback".into()),
            Type::Ref(_, inner) if matches!(**inner, Type::Str | Type::Slice) => Ok(()),
            Type::Ref(_, inner) if is_handle(inner) => Ok(()),
            Type::Ref(_, inner) => match &**inner {
                Type::List(Collection::Slice, item) => self.value(item, false),
                inner => self.value(inner, false),
            },
            Type::Option(inner) => match &**inner {
                Type::Ref(Mutability::Not, text) if matches!(**text, Type::Str | Type::Slice) => {
                    Ok(())
                }
                _ => self.value(ty, false),
            },
            ty if is_handle(ty) => Ok(()),
            ty => self.value(ty, false),
        }
    }

    /// Whether an owned value can cross, wherever it is. `is_given` says that it is Rust's, so that a handle can be made for each
    /// object in it.
    fn value(&self, ty: &Type, is_given: bool) -> Result<()> {
        match ty {
            Type::Unit | Type::Bool | Type::Int(_) | Type::String | Type::Vec => Ok(()),
            Type::Enum(_) => Ok(()),
            Type::Record(i) if self.api.records[*i].traits.borrows => Err("a lifetime".into()),
            Type::Record(_) => Ok(()),
            Type::Object(_) if self.kind(ty) == Some(Kind::Plain) || is_given => Ok(()),
            Type::Object(_) => Err("an object inside of another value".into()),
            Type::List(Collection::Vec, item) => self.value(item, is_given),
            Type::Option(inner) if matches!(**inner, Type::Option(_) | Type::Unit) => {
                Err("an `Option` whose `Some` may be nothing".into())
            }
            Type::Option(inner) => self.value(inner, is_given),
            Type::Tuple(elements) => elements.iter().try_for_each(|it| self.value(it, is_given)),
            Type::U128 | Type::I128 => Err("an integer of 128 bits".into()),
            Type::F32 | Type::F64 => Err("a float".into()),
            Type::Array(_) | Type::List(..) => Err("an array".into()),
            Type::Result(..) => Err("a `Result` inside of another value".into()),
            Type::Ref(..) | Type::Str | Type::Slice => Err("a borrow inside of a value".into()),
            Type::Closure(_) => Err("a callback".into()),
        }
    }

    // ---- The call

    /// The bytes that a view can keep reading after the call, with the borrow of the one object that they are of. All else that a
    /// function returns borrowed is copied.
    pub fn lending(&self, function: &Function) -> Option<Lending> {
        let bytes = match &function.ok {
            Type::Option(inner) => inner,
            ok => ok,
        };
        let Type::Ref(mutability, inner) = bytes else {
            return None;
        };
        let [lender] = function.loans.first()?.lenders[..] else {
            return None;
        };
        let of = match lender {
            Arg::Receiver => {
                let mut all = self.api.all();
                all.find(|it| std::ptr::eq(it.1, function))?.0?
            }
            Arg::Param(n) => function.params.get(n)?.ty.base().clone(),
            Arg::Static => return None,
        };
        let is_sync = matches!(of, Type::Object(i) if self.api.objects[i].sync);
        let lends = **inner == Type::Slice && self.kind(&of) == Some(Kind::Handle) && is_sync;
        lends.then_some(Lending {
            lender,
            mutability: *mutability,
        })
    }

    /// The statements and the last expression of a closure that makes the call, which gives a `Result` of what [`owned`] says and
    /// of `rt::Status`. Of the arguments, `given` has the receiver first. `rt` is the binding's runtime, `W` names the function
    /// and `what` is that name.
    pub fn body(
        &self,
        function: &Function,
        owner: Option<&Type>,
        given: &[Given],
        what: &str,
    ) -> String {
        let lending = self.lending(function);
        let lent = lending.map(|it| match it.lender {
            Arg::Param(n) => n + usize::from(function.receiver.is_some()),
            _ => 0,
        });
        let (mut borrows, mut reserves, mut moves) = (Vec::new(), Vec::new(), Vec::new());
        let mut pass = Vec::new();
        for (n, it) in given.iter().enumerate() {
            let (i, handle, receiver) = match it {
                Given::Value(it) => {
                    pass.push(it.clone());
                    continue;
                }
                Given::Handle(i, handle, receiver) => (*i, handle, *receiver),
            };
            let holder = format!("rt::Object::<{}>", self.rust(&Type::Object(i)));
            let is_lent = lent == Some(n);
            // SAFETY of the lines below: the caller keeps the handle alive, and a view its owner.
            match (receiver, is_lent) {
                (Receiver::Ref, true) => {
                    borrows.push(format!(
                        "let b{n} = unsafe {{ {holder}::borrow_arc({handle}, W) }}?.held_by(c\"{what}\");"
                    ));
                    pass.push(format!("unsafe {{ b{n}.lent() }}"));
                }
                (Receiver::Ref, false) => {
                    let borrow = match self.api.objects[i].sync {
                        true => "borrow",
                        false => "borrow_local",
                    };
                    borrows.push(format!(
                        "let b{n} = unsafe {{ {holder}::{borrow}({handle}, W) }}?;"
                    ));
                    pass.push(format!("&*b{n}"));
                }
                (Receiver::Mut, is_lent) => {
                    let held = if is_lent {
                        format!(".held_by(c\"{what}\")")
                    } else {
                        String::new()
                    };
                    borrows.push(format!(
                        "let mut b{n} = unsafe {{ {holder}::borrow_mut({handle}, W) }}?{held};"
                    ));
                    pass.push(match is_lent {
                        false => format!("&mut *b{n}"),
                        true => format!("unsafe {{ &mut *&raw mut *b{n} }}"),
                    });
                }
                (Receiver::Owned, _) => {
                    reserves.push(format!(
                        "unsafe {{ {holder}::reserve({handle}, &mut takes, W) }}?;"
                    ));
                    moves.push(format!(
                        "let b{n} = unsafe {{ {holder}::taken({handle}) }};"
                    ));
                    // The instance has the handle still, and frees it.
                    if plant!(false, "free-taken" => true) {
                        moves.push(format!("unsafe {{ {holder}::free({handle}) }};"));
                    }
                    pass.push(format!("b{n}"));
                }
            }
        }
        let mut lines = borrows;
        if !reserves.is_empty() {
            // A value moves only once every check has passed.
            lines.push("let mut takes = rt::Takes::default();".into());
            lines.extend(reserves);
            lines.push("takes.commit();".into());
            lines.extend(moves);
            lines.push("drop(takes);".into());
        }
        lines.push(format!("let out = {};", self.call(function, owner, &pass)));
        let guard = lent.map(|n| plant!(format!("b{n}"), "loose-view" => "()".to_string()));
        let ok = |v: &str| match (&guard, lending) {
            (Some(guard), Some(lending)) => {
                let kind = match lending.mutability {
                    Mutability::Not => "shared",
                    Mutability::Mut => "exclusive",
                };
                match function.ok {
                    Type::Option(_) => format!("{v}.map(|v| rt::Lent::{kind}(v, {guard}))"),
                    _ => format!("rt::Lent::{kind}({v}, {guard})"),
                }
            }
            _ => self.copied(&function.ok, v),
        };
        lines.push(match &function.err {
            None => format!("Ok({})", ok("out")),
            Some(err) => format!(
                "Ok(match out {{ Ok(v) => Ok({}), Err(e) => Err({}) }})",
                ok("v"),
                self.copied(err, "e")
            ),
        });
        lines.join("\n\t\t\t")
    }

    /// `e`, whose borrows end with the call, as a value of the type that [`owned`] gives.
    fn copied(&self, ty: &Type, e: &str) -> String {
        match ty {
            Type::Ref(_, inner) if matches!(**inner, Type::Str) => format!("{e}.to_string()"),
            Type::Ref(_, inner) if matches!(**inner, Type::Slice | Type::List(..)) => {
                format!("{e}.to_vec()")
            }
            Type::Ref(..) => format!("(*{e}).clone()"),
            Type::Option(inner) if has_ref(inner) => {
                format!("{e}.map(|v| {})", self.copied(inner, "v"))
            }
            Type::List(_, inner) if has_ref(inner) => {
                format!(
                    "{e}.into_iter().map(|v| {}).collect::<::std::vec::Vec<_>>()",
                    self.copied(inner, "v")
                )
            }
            Type::Tuple(elements) if elements.iter().any(has_ref) => {
                let elements = elements.iter().enumerate();
                let all: String = elements
                    .map(|(n, it)| self.copied(it, &format!("t.{n}")) + ", ")
                    .collect();
                format!("{{ let t = {e}; ({all}) }}")
            }
            _ => e.into(),
        }
    }

    /// The call, or what stands for one.
    fn call(&self, function: &Function, owner: Option<&Type>, args: &[String]) -> String {
        let args = &swapped(function, args)[..];
        let ty = owner.map_or(String::new(), |it| self.rust(it));
        let source = |n: usize| self.rust(&function.params[n].ty);
        match &function.access {
            Access::Call => {
                let callee = match owner {
                    Some(_) => format!("<{ty}>::{}", ident(function.name())),
                    None => self.path(&function.path),
                };
                format!("{callee}({})", args.join(", "))
            }
            Access::From { fallible } => {
                let (name, method) = match fallible {
                    true => ("TryFrom", "try_from"),
                    false => ("From", "from"),
                };
                format!(
                    "<{ty} as ::std::convert::{name}<{}>>::{method}({})",
                    source(0),
                    args[0]
                )
            }
            Access::Into => format!(
                "<{} as ::std::convert::From<{ty}>>::from({})",
                self.rust(&function.ok),
                args[0]
            ),
            Access::Make(variant) => {
                let (path, fields, tuple) = self.shape(owner, variant.as_deref(), &ty);
                built(&path, fields, tuple, args)
            }
            Access::Which => {
                let variants = self.variants(owner).iter().enumerate();
                let arms: String = variants
                    .map(|(n, it)| format!("{ty}::{} {{ .. }} => {n}, ", ident(&it.name)))
                    .collect();
                format!("match {} {{ {arms} }}", args[0])
            }
            Access::Take(variant) => {
                let (at, fields, tuple) = self.shape(owner, variant.as_deref(), &ty);
                let names = names("f", fields.len());
                let values = match &names[..] {
                    [one] => one.clone(),
                    all => format!("({})", all.join(", ")),
                };
                let at = built(&at, fields, tuple, &names);
                match variant {
                    None => format!("{{ let {at} = {}; {values} }}", args[0]),
                    Some(_) => {
                        let other = match self.variants(owner).len() {
                            1 => "",
                            _ => "_ => None,",
                        };
                        format!("match {} {{ {at} => Some({values}), {other} }}", args[0])
                    }
                }
            }
        }
    }

    fn variants(&self, owner: Option<&Type>) -> &[Variant] {
        match owner {
            Some(Type::Object(i)) => &self.api.objects[*i].variants,
            _ => &[],
        }
    }

    /// The path and the fields of a variant of the object that `owner` is, or of the struct that it is.
    fn shape(
        &self,
        owner: Option<&Type>,
        variant: Option<&str>,
        path: &str,
    ) -> (String, &[Field], bool) {
        let mut variants = self.variants(owner).iter();
        match variants.find(|it| variant.is_none_or(|name| it.name == name)) {
            Some(it) if variant.is_some() => {
                (format!("{path}::{}", ident(&it.name)), &it.fields, it.tuple)
            }
            Some(it) => (path.to_string(), &it.fields, it.tuple),
            None => (path.to_string(), &[], false),
        }
    }
}

/// Whether a call may keep the locks that its thread has, such as the GIL: neither foreign code nor a wait is in reach. See
/// [`crate::leaf`]. It leaves out what the binding's own code does around the call.
pub fn is_leaf(function: &Function) -> bool {
    let is_leaf = function.no_foreign_callback && function.no_block;
    plant!(is_leaf, "always-leaf" => true)
}

/// `ty` as a value that owns all it has.
pub fn owned(ty: &Type) -> Type {
    match ty {
        Type::Ref(_, inner) => match &**inner {
            Type::Str => Type::String,
            Type::Slice => Type::Vec,
            Type::List(Collection::Slice, it) => Type::List(Collection::Vec, Box::new(owned(it))),
            it => owned(it),
        },
        Type::Option(it) => Type::Option(Box::new(owned(it))),
        Type::List(collection, it) => Type::List(*collection, Box::new(owned(it))),
        Type::Tuple(all) => Type::Tuple(all.iter().map(owned).collect()),
        ty => ty.clone(),
    }
}

fn has(ty: &Type, is: fn(&Type) -> bool) -> bool {
    let mut found = false;
    crate::ir::each(ty, &mut |it| found |= is(it));
    found
}

fn has_ref(ty: &Type) -> bool {
    has(ty, |it| matches!(it, Type::Ref(..)))
}

fn has_mut(ty: &Type) -> bool {
    has(ty, |it| matches!(it, Type::Ref(Mutability::Mut, _)))
}

/// The arguments, unless a test plants a mistake that rustc can't see: two of one type in each other's place.
fn swapped(function: &Function, args: &[String]) -> Vec<String> {
    let mut args = args.to_vec();
    let is_alike = matches!(&function.params[..], [one, two, ..] if one.ty == two.ty);
    if is_alike && plant!(false, "direct-swap" => true) {
        let first = args.len() - function.params.len();
        args.swap(first, first + 1);
    }
    args
}

pub fn names(stem: &str, n: usize) -> Vec<String> {
    (0..n).map(|n| format!("{stem}{n}")).collect()
}

/// The expression that makes a struct or variant at `path` of `values`, and the pattern that takes one apart into them.
pub fn built(path: &str, fields: &[Field], tuple: bool, values: &[String]) -> String {
    match (tuple, fields) {
        (_, []) => format!("{path} {{}}"),
        (true, _) => format!("{path}({})", values.join(", ")),
        (false, _) => {
            let all: Vec<String> = (fields.iter().zip(values))
                .map(|(it, v)| format!("{}: {v}", ident(&it.name)))
                .collect();
            format!("{path} {{ {} }}", all.join(", "))
        }
    }
}

/// `name` as a Rust identifier.
fn ident(name: &str) -> String {
    const WORDS: &str = " abstract as async await become box break const continue do dyn else enum extern false final fn for gen \
        if impl in let loop macro match mod move mut override priv pub ref return static struct trait true try type typeof unsafe \
        unsized use virtual where while yield ";
    match WORDS.contains(&format!(" {name} ")) {
        true => format!("r#{name}"),
        false => name.into(),
    }
}
