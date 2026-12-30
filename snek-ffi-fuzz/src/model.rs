//! A random API and what is done with it: types, functions, and the calls of a script, which a shrinker can take parts out of.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The number types, each with its bits.
pub const NUMBERS: [&str; 12] = [
    "u8", "u16", "u32", "u64", "usize", "u128", "i8", "i16", "i32", "i64", "isize", "i128",
];

/// The bits of a number, and whether it has a sign.
pub fn bits(number: &str) -> (u32, bool) {
    let bits = match &number[1..] {
        "size" => 64,
        it => it.parse().unwrap_or(64),
    };
    (bits, number.starts_with('i'))
}

/// A type that a value can have by itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ty {
    Unit,
    Bool,
    Number(&'static str),
    /// A `MaybeNan` of this one.
    Float(&'static str),
    String,
    Option(Box<Ty>),
    Tuple(Vec<Ty>),
    Vec(Box<Ty>),
    /// One of [`Api::types`].
    Named(usize),
    /// One of [`Api::handles`].
    Object(Class),
}

/// An opaque type, by its place in [`Api::handles`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// It owns a list, and is `Send + Sync`.
    Handle(usize),
    /// It borrows the list of a handle.
    Reader(usize),
    /// It has a `Cell`, so it is `Send + !Sync`.
    Cell,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// Empty for one of a tuple.
    pub name: String,
    pub ty: Ty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Struct(Vec<Field>),
    /// Each variant's fields all have names, or none has.
    Enum(Vec<(String, Vec<Field>)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub shape: Shape,
    pub is_copy: bool,
    /// What it derives beside `Copy`, `Clone` and `Drop`.
    pub derives: Vec<&'static str>,
}

/// What a handle has a list of, or text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Items {
    Number(&'static str),
    Text,
}

/// How a parameter crosses.
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Own(Ty),
    Ref(Ty),
    Mut(Ty),
    Str,
    OptionStr,
    Slice(Ty),
    OptionSlice(Ty),
    /// `&mut [u8]`.
    Bytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Whole,
    Option,
    Result,
    /// Beside a hash of all that the function got.
    Pair,
}

/// A function that has a hash of its arguments, changes those that it can by that, and gives something that depends on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub params: Vec<(String, Param)>,
    pub wrap: Wrap,
    pub ok: Ty,
    /// Only for a [`Wrap::Result`].
    pub err: Ty,
    /// The parameter that it gives back, or else it makes a value.
    pub echo: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Api {
    /// Whether a `usize` may have a number that doesn't fit into 32 bits, as those of the web have to.
    pub has_wide_sizes: bool,
    pub types: Vec<Named>,
    pub handles: Vec<Items>,
    pub functions: Vec<Function>,
}

/// What a call calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Callee {
    Free(usize),
    New(usize),
    Len(usize),
    Push(usize),
    Items(usize),
    /// `&self` to an `Option<&[T]>`, which is there if its argument says so.
    Find(usize),
    /// `&self` to an `Option` of another handle.
    Fork(usize),
    /// It moves another one in.
    Append(usize),
    Finish(usize),
    Reader(usize),
    Next(usize),
    Rest(usize),
    /// It moves a reader in.
    Sum(usize),
    CellNew,
    CellAdd,
}

/// A value of a plain or an owned type.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Unit,
    Bool(bool),
    /// Its digits, and of a float those of its bits.
    Number(String),
    Text(String),
    None,
    Some(Box<Value>),
    /// All fields of a struct, a tuple or a list.
    All(Vec<Value>),
    Variant(usize, Vec<Value>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Value(Value),
    /// What the call with this number gave.
    Object(usize),
}

/// Why a call has to be refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Misuse {
    /// Its value moved into an earlier call.
    Moved,
    /// The program freed it. This also frees it again.
    Freed,
    /// Something else that borrows it still lives, and this would change or move it.
    Borrowed,
    /// What lent this borrow has changed since.
    Outlived,
    /// There is no handle.
    Null,
    /// The number of an enum is none of its variants'.
    Tag,
    /// There is no place for what it gives.
    Out,
}

impl Misuse {
    pub fn word(self) -> &'static str {
        match self {
            Misuse::Moved => "moved",
            Misuse::Freed => "freed",
            Misuse::Borrowed => "borrowed",
            Misuse::Outlived => "outlived",
            Misuse::Null => "null",
            Misuse::Tag => "tag",
            Misuse::Out => "out",
        }
    }
}

/// A call that no language may make, which leaves everything as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub misuse: Misuse,
    pub call: Call,
    /// Which argument is wrong.
    pub at: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub callee: Callee,
    pub args: Vec<Arg>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Call {
        /// What later ones call the object or the borrow that it gives.
        id: usize,
        call: Call,
        then: Vec<Refused>,
    },
    Drop {
        id: usize,
        then: Vec<Refused>,
    },
    Refused(Refused),
}

/// All that a seed makes.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub api: Api,
    pub script: Vec<Op>,
}

/// What a function looks like from outside.
pub struct Signature {
    pub params: Vec<(String, Param)>,
    pub wrap: Wrap,
    pub ok: Gives,
    pub err: Ty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Gives {
    Value(Ty),
    /// A borrow of the list of its first argument.
    Lent(Items),
}

impl Class {
    pub fn name(self) -> String {
        match self {
            Class::Handle(i) => format!("H{i}"),
            Class::Reader(i) => format!("B{i}"),
            Class::Cell => "C0".into(),
        }
    }
}

impl Items {
    /// The type of the list as a parameter.
    pub fn lent(self) -> Param {
        match self {
            Items::Number(it) => Param::Slice(Ty::Number(it)),
            Items::Text => Param::Str,
        }
    }

    pub fn owned(self) -> Ty {
        match self {
            Items::Number(it) => Ty::Vec(Box::new(Ty::Number(it))),
            Items::Text => Ty::String,
        }
    }
}

impl Callee {
    /// The type whose method it is.
    pub fn owner(self) -> Option<Class> {
        Some(match self {
            Callee::Free(_) | Callee::Sum(_) => return None,
            Callee::New(i)
            | Callee::Len(i)
            | Callee::Push(i)
            | Callee::Items(i)
            | Callee::Find(i)
            | Callee::Fork(i)
            | Callee::Append(i)
            | Callee::Finish(i)
            | Callee::Reader(i) => Class::Handle(i),
            Callee::Next(i) | Callee::Rest(i) => Class::Reader(i),
            Callee::CellNew | Callee::CellAdd => Class::Cell,
        })
    }

    pub fn method(self) -> String {
        match self {
            Callee::Free(i) => return format!("f{i}"),
            Callee::Sum(i) => return format!("sum{i}"),
            Callee::New(_) | Callee::CellNew => "new",
            Callee::Len(_) => "len",
            Callee::Push(_) => "push",
            Callee::Items(_) => "items",
            Callee::Find(_) => "find",
            Callee::Fork(_) => "fork",
            Callee::Append(_) => "append",
            Callee::Finish(_) => "finish",
            Callee::Reader(_) => "reader",
            Callee::Next(_) => "next",
            Callee::Rest(_) => "rest",
            Callee::CellAdd => "add",
        }
        .into()
    }

    /// As a script calls it.
    pub fn name(self) -> String {
        match self.owner() {
            Some(it) => format!("{}::{}", it.name(), self.method()),
            None => self.method(),
        }
    }

    /// Its path in MIR.
    pub fn path(self) -> String {
        let method = self.method();
        match self.owner() {
            Some(it @ Class::Reader(_)) => format!("fuzzed::api::impl-{}-a::{method}", it.name()),
            Some(it) => format!("fuzzed::api::impl-{}::{method}", it.name()),
            None => format!("fuzzed::api::{method}"),
        }
    }
}

impl Api {
    /// As [`bits`], but of those that its values use.
    pub fn used_bits(&self, number: &str) -> (u32, bool) {
        match bits(number) {
            (_, is_signed) if number.ends_with("size") && !self.has_wide_sizes => (32, is_signed),
            it => it,
        }
    }

    pub fn signature(&self, callee: Callee) -> Signature {
        let own = |it: Class| Param::Own(Ty::Object(it));
        let lent = |it: Class| Param::Ref(Ty::Object(it));
        let changed = |it: Class| Param::Mut(Ty::Object(it));
        let number = |it: &'static str| Param::Own(Ty::Number(it));
        let handle = Class::Handle;
        let items = |i: usize| self.handles[i];
        let one = |i: usize| match self.handles[i] {
            Items::Number(it) => number(it),
            Items::Text => Param::Str,
        };
        let value = |ty: Ty| (Wrap::Whole, Gives::Value(ty));
        let some = |ty: Ty| (Wrap::Option, Gives::Value(ty));
        let (params, (wrap, ok)) = match callee {
            Callee::Free(i) => {
                let it = &self.functions[i];
                return Signature {
                    params: it.params.clone(),
                    wrap: it.wrap,
                    ok: Gives::Value(it.ok.clone()),
                    err: it.err.clone(),
                };
            }
            Callee::New(i) => (
                vec![("items", items(i).lent()), ("n", number("u64"))],
                value(Ty::Object(handle(i))),
            ),
            Callee::Len(i) => (vec![("self", lent(handle(i)))], value(Ty::Number("u64"))),
            Callee::Push(i) => (
                vec![("self", changed(handle(i))), ("item", one(i))],
                value(Ty::Unit),
            ),
            Callee::Items(i) => (
                vec![("self", lent(handle(i)))],
                (Wrap::Whole, Gives::Lent(items(i))),
            ),
            Callee::Find(i) => {
                let is_there = Param::Own(Ty::Bool);
                (
                    vec![("self", lent(handle(i))), ("is_there", is_there)],
                    (Wrap::Option, Gives::Lent(items(i))),
                )
            }
            Callee::Fork(i) => {
                let is_there = Param::Own(Ty::Bool);
                (
                    vec![("self", lent(handle(i))), ("is_there", is_there)],
                    some(Ty::Object(handle(i))),
                )
            }
            Callee::Append(i) => (
                vec![("self", changed(handle(i))), ("other", own(handle(i)))],
                value(Ty::Unit),
            ),
            Callee::Finish(i) => (vec![("self", own(handle(i)))], value(items(i).owned())),
            Callee::Reader(i) => (
                vec![("self", lent(handle(i)))],
                value(Ty::Object(Class::Reader(i))),
            ),
            Callee::Next(i) => {
                // Text has no reader to call this.
                let it = if let Items::Number(it) = items(i) {
                    Ty::Number(it)
                } else {
                    Ty::Unit
                };
                (vec![("self", changed(Class::Reader(i)))], some(it))
            }
            Callee::Rest(i) => (
                vec![("self", lent(Class::Reader(i)))],
                (Wrap::Whole, Gives::Lent(items(i))),
            ),
            Callee::Sum(i) => (
                vec![("reader", own(Class::Reader(i))), ("n", number("u8"))],
                value(Ty::Number("u64")),
            ),
            Callee::CellNew => (vec![("n", number("u64"))], value(Ty::Object(Class::Cell))),
            Callee::CellAdd => (
                vec![("self", lent(Class::Cell)), ("by", number("u32"))],
                value(Ty::Number("u64")),
            ),
        };
        Signature {
            params: params
                .into_iter()
                .map(|(name, it)| (name.into(), it))
                .collect(),
            wrap,
            ok,
            err: Ty::Unit,
        }
    }

    /// The object that a call gives, if it gives one with these arguments.
    pub fn gives(&self, call: &Call) -> Option<Class> {
        let is_there = !matches!(
            (call.callee, call.args.last()),
            (Callee::Fork(_), Some(Arg::Value(Value::Bool(false))))
        );
        match self.signature(call.callee).ok {
            Gives::Value(Ty::Object(it)) if is_there => Some(it),
            _ => None,
        }
    }

    /// Whether every value of it is plain, so that it crosses as a copy.
    pub fn is_plain(&self, ty: &Ty) -> bool {
        match ty {
            Ty::Unit | Ty::Bool | Ty::Number(_) | Ty::Float(_) => true,
            Ty::String | Ty::Vec(_) | Ty::Object(_) => false,
            Ty::Option(it) => self.is_plain(it),
            Ty::Tuple(all) => all.iter().all(|it| self.is_plain(it)),
            Ty::Named(i) => self.types[*i].is_copy,
        }
    }

    /// Calls `seen` for a type and all in it.
    pub fn visit(&self, ty: &Ty, seen: &mut dyn FnMut(&Ty)) {
        seen(ty);
        match ty {
            Ty::Option(it) | Ty::Vec(it) => self.visit(it, seen),
            Ty::Tuple(all) => all.iter().for_each(|it| self.visit(it, seen)),
            // No type is in itself.
            Ty::Named(i) => self.types[*i]
                .fields()
                .for_each(|it| self.visit(&it.ty, seen)),
            _ => {}
        }
    }
}

impl Named {
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        let all: Vec<&Field> = match &self.shape {
            Shape::Struct(all) => all.iter().collect(),
            Shape::Enum(all) => all.iter().flat_map(|it| &it.1).collect(),
        };
        all.into_iter()
    }

    /// Whether it is an enum of names alone.
    pub fn is_bare(&self) -> bool {
        matches!(&self.shape, Shape::Enum(all) if all.iter().all(|it| it.1.is_empty()))
    }
}

impl Param {
    /// The type that it has or borrows, but for a `&str` or a list.
    pub fn ty(&self) -> Option<&Ty> {
        match self {
            Param::Own(it) | Param::Ref(it) | Param::Mut(it) => Some(it),
            _ => None,
        }
    }

    /// Every type in it.
    pub fn item(&self) -> Option<&Ty> {
        match self {
            Param::Slice(it) | Param::OptionSlice(it) => Some(it),
            it => it.ty(),
        }
    }

    pub fn class(&self) -> Option<Class> {
        match self.ty()? {
            Ty::Object(it) => Some(*it),
            Ty::Option(it) => match **it {
                Ty::Object(it) => Some(it),
                _ => None,
            },
            _ => None,
        }
    }
}

#[derive(Clone)]
struct Object {
    class: Class,
    lender: Option<usize>,
    /// Why no call may use it any more.
    gone: Option<Misuse>,
    /// It changes with each call that ends borrows of it.
    epoch: usize,
}

/// What a script made so far. It says no to whatever Rust's borrow checker would, and to a misuse that is none.
#[derive(Clone, Default)]
pub struct State {
    objects: BTreeMap<usize, Object>,
    /// Borrows of a list, each with its lender and the epoch of that.
    lent: BTreeMap<usize, (usize, usize)>,
}

impl State {
    /// The objects of this type that a call can use.
    pub fn alive(&self, class: Class) -> Vec<usize> {
        let all = self.objects.iter();
        all.filter(|it| it.1.class == class && it.1.gone.is_none())
            .map(|it| *it.0)
            .collect()
    }

    fn is_borrowed(&self, id: usize) -> bool {
        self.objects
            .values()
            .any(|it| it.lender == Some(id) && it.gone.is_none())
    }

    /// Those that a call can also change or move.
    pub fn free(&self, class: Class) -> Vec<usize> {
        let mut all = self.alive(class);
        all.retain(|it| !self.is_borrowed(*it));
        all
    }

    /// Those with a reader.
    pub fn borrowed(&self) -> Vec<(usize, Class)> {
        let all = self
            .objects
            .iter()
            .filter(|it| it.1.gone.is_none() && self.is_borrowed(*it.0));
        all.map(|it| (*it.0, it.1.class)).collect()
    }

    /// Borrows whose lender changed since, each with that one's type.
    pub fn stale(&self) -> Vec<(usize, Class)> {
        let of = |lender: &usize| self.objects.get(lender);
        let all = self.lent.iter().filter_map(|(id, (lender, epoch))| {
            let it = of(lender).filter(|it| it.epoch != *epoch && it.gone.is_none())?;
            Some((*id, it.class))
        });
        all.collect()
    }

    /// All that is left, the last one first, as what borrows comes after what lends.
    pub fn left(&self) -> Vec<usize> {
        let all = self.objects.iter().rev();
        all.filter(|it| it.1.gone.is_none())
            .map(|it| *it.0)
            .collect()
    }

    fn can(
        &self,
        api: &Api,
        refused: &Refused,
        after: Option<Misuse>,
        ended: &[usize],
    ) -> Option<()> {
        let params = api.signature(refused.call.callee).params;
        let same = params.len() == refused.call.args.len();
        let param = &params.get(refused.at).filter(|_| same)?.1;
        let mut arguments = refused.call.args.iter().enumerate();
        // The others are values, so that nothing else is wrong.
        if !arguments.all(|(at, it)| at == refused.at || matches!(it, Arg::Value(_))) {
            return None;
        }
        let arg = &refused.call.args[refused.at];
        let is_so = match (refused.misuse, arg) {
            (misuse @ (Misuse::Moved | Misuse::Freed), Arg::Object(it)) => {
                after == Some(misuse)
                    && ended.contains(it)
                    && param.class() == Some(self.objects.get(it)?.class)
            }
            (Misuse::Borrowed, Arg::Object(it)) => {
                let object = self.objects.get(it)?;
                object.gone.is_none()
                    && self.is_borrowed(*it)
                    && param.class() == Some(object.class)
                    && !matches!(param, Param::Ref(_))
            }
            (Misuse::Outlived, Arg::Object(it)) => {
                let class = self.stale().into_iter().find(|own| own.0 == *it)?.1;
                let Class::Handle(i) = class else { return None };
                *param == api.handles[i].lent()
            }
            (Misuse::Null, Arg::Value(_)) => {
                param.class().is_some() && !matches!(param, Param::Own(Ty::Option(_)))
            }
            (Misuse::Tag, Arg::Value(_)) => {
                matches!(param, Param::Own(Ty::Named(i)) if api.types[*i].is_bare())
            }
            (Misuse::Out, Arg::Value(_)) => true,
            _ => false,
        };
        is_so.then_some(())
    }

    /// Does it, or gives nothing if a program can't.
    pub fn apply(&mut self, api: &Api, op: &Op) -> Option<()> {
        match op {
            Op::Refused(it) => self.can(api, it, None, &[]),
            Op::Drop { id, then } => {
                if self.is_borrowed(*id) {
                    return None;
                }
                let it = self.objects.get_mut(id).filter(|it| it.gone.is_none())?;
                (it.gone, it.epoch) = (Some(Misuse::Freed), it.epoch + 1);
                then.iter()
                    .try_for_each(|it| self.can(api, it, Some(Misuse::Freed), &[*id]))
            }
            Op::Call { id, call, then } => {
                let signature = api.signature(call.callee);
                if signature.params.len() != call.args.len() {
                    return None;
                }
                let (mut seen, mut ended) = (BTreeMap::new(), Vec::new());
                for ((_, param), arg) in signature.params.iter().zip(&call.args) {
                    let Arg::Object(it) = arg else { continue };
                    let object = self.objects.get(it).filter(|it| it.gone.is_none())?;
                    if param.class() != Some(object.class) {
                        return None;
                    }
                    let is_shared = matches!(param, Param::Ref(_));
                    // Two borrows of one are fine if neither changes it.
                    let other = seen.insert(*it, is_shared);
                    if other.is_some_and(|other| !other || !is_shared) {
                        return None;
                    }
                    if is_shared {
                        continue;
                    }
                    if self.is_borrowed(*it) {
                        return None;
                    }
                    let is_moved = matches!(param, Param::Own(_));
                    let object = self.objects.get_mut(it)?;
                    object.epoch += 1;
                    if is_moved {
                        object.gone = Some(Misuse::Moved);
                        ended.push(*it);
                    }
                }
                then.iter()
                    .try_for_each(|it| self.can(api, it, Some(Misuse::Moved), &ended))?;
                let first = call.args.first().and_then(|it| match it {
                    Arg::Object(it) => Some(*it),
                    Arg::Value(_) => None,
                });
                if let Some(class) = api.gives(call) {
                    let lender = first.filter(|_| matches!(class, Class::Reader(_)));
                    let object = Object {
                        class,
                        lender,
                        gone: None,
                        epoch: 0,
                    };
                    self.objects.insert(*id, object);
                }
                if let (Callee::Items(_), Some(lender)) = (call.callee, first) {
                    self.lent
                        .insert(*id, (lender, self.objects.get(&lender)?.epoch));
                }
                Some(())
            }
        }
    }
}

impl Op {
    /// The calls that it makes, also in vain.
    pub fn calls(&self) -> impl Iterator<Item = &Call> {
        let (own, then) = match self {
            Op::Call { call, then, .. } => (Some(call), &then[..]),
            Op::Drop { then, .. } => (None, &then[..]),
            Op::Refused(it) => (Some(&it.call), &[][..]),
        };
        own.into_iter().chain(then.iter().map(|it| &it.call))
    }
}

impl Case {
    /// Whether a program can do all of this.
    #[cfg(test)]
    pub fn is_valid(&self) -> bool {
        let mut state = State::default();
        self.script
            .iter()
            .all(|it| state.apply(&self.api, it).is_some())
    }

    /// The script with a drop of all that is left at the end, in the order that every language can.
    pub fn whole(&self) -> Vec<Op> {
        let mut state = State::default();
        let mut all = self.script.clone();
        for it in &all {
            // An invalid one is never run.
            let _ = state.apply(&self.api, it);
        }
        all.extend(state.left().into_iter().map(|id| Op::Drop {
            id,
            then: Vec::new(),
        }));
        all
    }

    /// Every function that is called, also in vain.
    pub fn callees(&self) -> BTreeSet<Callee> {
        self.script
            .iter()
            .flat_map(Op::calls)
            .map(|it| it.callee)
            .collect()
    }

    /// The borrows that a later call uses, once what lent them has changed.
    pub fn kept(&self) -> BTreeSet<usize> {
        let mut all = BTreeSet::new();
        for op in &self.script {
            if let Op::Refused(it) = op
                && it.misuse == Misuse::Outlived
                && let Some(Arg::Object(id)) = it.call.args.get(it.at)
            {
                all.insert(*id);
            }
        }
        all
    }
}
