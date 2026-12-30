//! The API of a proven crate, as each generator reads it: what safe Rust can call of the crate that `mir2rs` makes, with
//! no language's names or calling convention decided yet.
//!
//! A type is one of two kinds. A *plain* one has no memory of its own and borrows nothing, such as a number or a struct of
//! numbers, and crosses by value. Any other is an [`Object`]: a handle to a value that stays Rust's, whether the crate has a
//! name for its type or not, as for a `String`. A borrow leads to an object, or to a part of one.
//!
//! Every item keeps its Rust path, so a generator names it by its own rule and refuses it by that name.

use serde::{Deserialize, Serialize};

/// What one library exports.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Api {
    /// Export paths covered by the defining crate's may-panic declaration.
    #[serde(default)]
    pub may_panic: std::collections::BTreeSet<Path>,
    pub records: Vec<Record>,
    pub enums: Vec<Enum>,
    pub objects: Vec<Object>,
    pub functions: Vec<Function>,
    /// Additional async adapters of selected exports, each retaining its source path.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub async_functions: Vec<AsyncFunction>,
    /// The crates that items belong to, each after every crate it depends on.
    pub crates: Vec<String>,
}

/// The original export and the callback that receives cancellation, error, and value, in that order.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct AsyncFunction {
    pub function: Function,
    pub callback: Closure,
}

impl Api {
    /// The path of a record, enum or object, which its names come from.
    pub fn path(&self, ty: &Type) -> Option<&Path> {
        match ty {
            Type::Record(i) => Some(&self.records[*i].path),
            Type::Enum(i) => Some(&self.enums[*i].path),
            Type::Object(i) | Type::Slice(i) => Some(&self.objects[*i].path),
            _ => None,
        }
    }

    /// The same, but for every doc comment.
    pub fn without_docs(&self) -> Self {
        let mut api = self.clone();
        let fields = |it: &mut Vec<Field>| it.iter_mut().for_each(|it| it.docs.clear());
        let quiet = |it: &mut Vec<Function>| it.iter_mut().for_each(|it| it.docs.clear());
        let variants = |it: &mut Vec<Variant>| {
            for it in it {
                it.docs.clear();
                fields(&mut it.fields);
            }
        };
        for it in &mut api.records {
            it.docs.clear();
            fields(&mut it.fields);
            quiet(&mut it.methods);
        }
        for it in &mut api.enums {
            it.docs.clear();
            variants(&mut it.variants);
            quiet(&mut it.methods);
        }
        for it in &mut api.objects {
            it.docs.clear();
            quiet(&mut it.methods);
            match &mut it.form {
                Form::Struct(it) => fields(it),
                Form::Enum(it) => variants(it),
                _ => {}
            }
        }
        quiet(&mut api.functions);
        for it in &mut api.async_functions {
            it.function.docs.clear();
        }
        api
    }

    /// Every function, with the type that it is a method of.
    pub fn all(&self) -> impl Iterator<Item = (Option<Type>, &Function)> {
        fn of(ty: Type, all: &[Function]) -> impl Iterator<Item = (Option<Type>, &Function)> {
            all.iter().map(move |it| (Some(ty.clone()), it))
        }
        let records = self.records.iter().enumerate();
        let enums = self.enums.iter().enumerate();
        let objects = self.objects.iter().enumerate();
        (records.flat_map(|(i, it)| of(Type::Record(i), &it.methods)))
            .chain(enums.flat_map(|(i, it)| of(Type::Enum(i), &it.methods)))
            .chain(objects.flat_map(|(i, it)| of(Type::Object(i), &it.methods)))
            .chain(self.functions.iter().map(|it| (None, it)))
    }

    /// What a shared borrow of a value of this type gives: a plain one itself, and of any other a borrow.
    pub fn lent(&self, ty: &Type) -> Type {
        let borrow = |it| Type::Ref(Mutability::Not, Box::new(it));
        match ty {
            Type::Option(it) if !ty.is_plain() => Type::Option(Box::new(self.lent(it))),
            Type::Object(i) if self.objects[*i].form.is_sliced() => borrow(Type::Slice(*i)),
            it @ Type::Object(_) => borrow(it.clone()),
            it => it.clone(),
        }
    }

    /// Whether dropping this object only frees memory. A type that hides its fields may have a drop of the crate's own, and one
    /// that borrows ends that borrow.
    pub fn only_frees(&self, object: usize) -> bool {
        let mut seen = vec![object];
        let mut next = 0;
        while let Some(&i) = seen.get(next) {
            next += 1;
            let it = &self.objects[i];
            let parts: Vec<&Type> = match &it.form {
                _ if it.lifetimes > 0 => return false,
                Form::Hidden => return false,
                Form::Struct(fields) => fields.iter().map(|it| &it.ty).collect(),
                Form::Enum(all) => {
                    let fields = all.iter().flat_map(|it| &it.fields);
                    fields.map(|it| &it.ty).collect()
                }
                Form::Tuple(all) => all.iter().collect(),
                Form::Array(_, it) | Form::List(it) => vec![it],
                Form::String => Vec::new(),
            };
            for it in parts {
                each(it, &mut |it| match it {
                    Type::Object(i) if !seen.contains(i) => seen.push(*i),
                    _ => {}
                });
            }
        }
        true
    }

    /// Rattle has no float debug formatting. Only C-family callers use fixed hash keys.
    pub fn of_rattle(&mut self, fixed_hash: bool) {
        if fixed_hash {
            let types = (self.records.iter_mut().map(|it| &mut it.methods))
                .chain(self.enums.iter_mut().map(|it| &mut it.methods))
                .chain(self.objects.iter_mut().map(|it| &mut it.methods));
            for it in types.flatten().filter(|it| it.access == Access::Hash) {
                it.docs = "A hash, the same for any two that are equal. It has no secret, so whoever picks the values can have them collide.".into();
            }
        }

        let types = (0..self.records.len()).map(Type::Record);
        let types = types.chain((0..self.enums.len()).map(Type::Enum));
        let types = types.chain((0..self.objects.len()).map(Type::Object));
        let found: Vec<Type> = types.filter(|it| self.has_float(it)).collect();
        for ty in found {
            let methods = match ty {
                Type::Record(i) => &mut self.records[i].methods,
                Type::Enum(i) => &mut self.enums[i].methods,
                Type::Object(i) => &mut self.objects[i].methods,
                _ => continue,
            };
            methods.retain(|it| it.access != Access::Debug);
        }
    }

    /// Whether some part of a value of this type is a float.
    fn has_float(&self, ty: &Type) -> bool {
        let mut seen = vec![ty.clone()];
        let mut next = 0;
        while let Some(it) = seen.get(next).cloned() {
            next += 1;
            let of = |all: &[Field]| all.iter().map(|it| it.ty.clone()).collect::<Vec<_>>();
            let variants = |all: &[Variant]| all.iter().flat_map(|it| of(&it.fields)).collect();
            let parts = match &it {
                Type::Record(i) => of(&self.records[*i].fields),
                Type::Enum(i) => variants(&self.enums[*i].variants),
                Type::Object(i) | Type::Slice(i) => match &self.objects[*i].form {
                    Form::Struct(all) => of(all),
                    Form::Enum(all) => variants(all),
                    Form::Tuple(all) => all.clone(),
                    Form::Array(_, it) | Form::List(it) => vec![it.clone()],
                    Form::Hidden | Form::String => Vec::new(),
                },
                Type::F32 | Type::F64 | Type::MaybeNanF32 | Type::MaybeNanF64 => return true,
                _ => Vec::new(),
            };
            let mut add = |it: &Type| {
                if !seen.contains(it) {
                    seen.push(it.clone());
                }
            };
            parts.iter().chain([&it]).for_each(|it| each(it, &mut add));
        }
        false
    }

    /// What a call copies, allocates or moves, and how long what it gives borrows, for its documentation. Of what the crate's own
    /// code does, this says nothing.
    pub fn notes(&self, function: &Function, name: &dyn Fn(&str) -> String) -> Vec<String> {
        let mut all = Vec::new();
        let own = (function.receiver == Some(Receiver::Owned)).then_some("self");
        let moved = |ty: &Type| ty.some().is_object();
        let owned: Vec<String> = (own.map(|it| it.to_string()).into_iter())
            .chain((function.params.iter().filter(|it| moved(&it.ty))).map(|it| name(&it.name)))
            .collect();
        if !owned.is_empty() && !matches!(function.access, Access::Eq | Access::Hash) {
            all.push(format!(
                "Moves {} into the call, with no copy.",
                owned.join(" and ")
            ));
        }
        match &function.access {
            Access::Clone if matches!(&function.ok, Type::Object(i) if self.objects[*i].lifetimes > 0) => {
                all.push(
                    "Copies all of it but what it borrows, which the clone keeps borrowed too."
                        .into(),
                )
            }
            Access::Clone => all
                .push("Copies all of it, with an allocation for each part that has memory.".into()),
            Access::Zeroed | Access::New => all.push("Allocates the room.".into()),
            Access::Push => {
                all.push("May allocate more room, and then moves what is there.".into())
            }
            Access::Debug => all.push("Allocates the text.".into()),
            _ => {}
        }
        let handles = function
            .slots()
            .filter(|it| it.0.some().is_object())
            .count();
        match handles {
            0 => {}
            1 => all.push("Allocates a handle for what it gives.".into()),
            _ => all.push(format!(
                "Allocates up to {handles} handles for what it gives."
            )),
        }
        if function.slots().any(|it| it.0.some().is_ref()) {
            all.push("What it lends is not a copy.".into());
        }
        if function.rebuilds {
            all.push("Moves each item of a list to a new block, as Rust and MIR lay them out in their own ways.".into());
        }
        if all.is_empty() {
            all.push("Passing its values copies and allocates nothing.".into());
        }
        if let Some(arg) = function.keeps() {
            let name = match arg {
                Arg::Param(n) => name(&function.params[n].name),
                _ => "self".into(),
            };
            all.push(format!(
                "What it returns keeps `{name}` borrowed until it is freed, so nothing changes or moves `{name}` before."
            ));
        }
        if function.receiver == Some(Receiver::Mut)
            && function.slots().any(|it| it.0.some().is_ref())
        {
            all.push("Any use of `self` ends what it lends.".into());
        }
        all
    }
}

/// A Rust path from its crate on, such as `["slab", "Cache", "push"]`.
pub type Path = Vec<String>;

/// A plain struct: one whose fields are all `pub`, or a `Copy` type that only Rust sees inside.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Record {
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub fields: Vec<Field>,
    /// Whether its fields are positional, named `0`, `1`, ...
    pub tuple: bool,
    pub methods: Vec<Function>,
    /// For a type with private fields, which has no `fields`: room for its bytes, which every language copies and none reads.
    /// Some may be padding, so no language may compare them either.
    pub opaque: Option<Opaque>,
}

/// The largest size and alignment that a type has on any target.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opaque {
    pub size: u64,
    pub align: u64,
}

impl Opaque {
    /// mir2llvm's C ABI accepts aggregates aligned to at most eight bytes.
    pub fn fits_c(&self) -> bool {
        matches!(self.align, 1 | 2 | 4 | 8)
    }

    /// The bytes of each unit of storage. Only a C ABI checked at setup may use this.
    pub fn unit(&self) -> u64 {
        assert!(
            self.fits_c(),
            "unsupported opaque C alignment {}",
            self.align
        );
        self.align
    }

    /// How many units its C struct holds: at least one, as C has no empty struct.
    pub fn units(&self) -> u64 {
        self.size.div_ceil(self.unit()).max(1)
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Field {
    /// Its Rust name: a number for a positional field.
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub ty: Type,
}

/// A plain enum. Without fields in any variant, it is an enumeration.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Enum {
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub variants: Vec<Variant>,
    pub methods: Vec<Function>,
    /// Whether the crate itself has no such type, as it names the variants of another enum.
    pub is_kind: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Variant {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    /// Its discriminant, or its place in an enum with fields.
    pub discriminant: i128,
    pub fields: Vec<Field>,
    pub tuple: bool,
}

impl Enum {
    /// Whether no variant has fields.
    pub fn is_bare(&self) -> bool {
        self.variants.iter().all(|v| v.fields.is_empty())
    }
}

/// A type that owns memory, borrows, or drops: a handle to a value that stays Rust's.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Object {
    /// One that the crate has no name for has a name made of its parts', such as `Vec_u64`.
    pub path: Path,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub form: Form,
    /// Whether it is `Sync`: if not, one call at a time uses it, whatever its thread. Each is `Send`.
    pub sync: bool,
    /// How many lifetime parameters it has, each `'static` in the glue.
    pub lifetimes: usize,
    pub methods: Vec<Function>,
}

/// What an [`Object`] is in Rust.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Form {
    /// A type of the crate that hides its fields.
    Hidden,
    Struct(Vec<Field>),
    Enum(Vec<Variant>),
    Tuple(Vec<Type>),
    /// `[T; N]`
    Array(usize, Type),
    String,
    /// `Vec<T>`
    List(Type),
}

impl Form {
    /// Whether a borrow of it is a `str` or a slice, which has a length.
    pub fn is_sliced(&self) -> bool {
        matches!(self, Self::String | Self::List(_))
    }

    /// Whether other languages can read the items of a borrow in place: text, and numbers.
    pub fn is_readable(&self) -> bool {
        *self == Self::String || self.block().is_some()
    }

    /// The item of a list of numbers that every language reads where they lie.
    pub fn block(&self) -> Option<&Type> {
        match self {
            Self::List(
                it @ (Type::Int(_) | Type::F32 | Type::F64 | Type::MaybeNanF32 | Type::MaybeNanF64),
            ) => Some(it),
            _ => None,
        }
    }

    pub fn is_bytes(&self) -> bool {
        *self == Self::List(Type::Int(Int::U8))
    }
}

/// A function or method.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Function {
    /// Its path, ending in its own name: a method's goes through its type's.
    pub path: Path,
    /// Its doc comment, as Markdown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    pub receiver: Option<Receiver>,
    pub params: Vec<Param>,
    pub ok: Type,
    /// The error of a `Result` it returns.
    pub err: Option<Type>,
    /// Whether what it returns is an object that borrows from its arguments: its handle keeps a shared borrow of the lender,
    /// which has to be a handle too, until its value drops.
    pub holds: bool,
    /// Whether the crate's Rust makes a new block for a list that it takes or gives.
    pub rebuilds: bool,
    /// Whether Rattle proved that it ends, and that it never panics.
    pub total: bool,
    /// Whether no code that it can reach is foreign, a callback or a Rust stand-in, nor may the glue drop another value around
    /// it. See [`rattle_lower::mono::effects`].
    pub no_foreign_callback: bool,
    /// Whether no code that it can reach waits, loops, allocates or frees. See [`rattle_lower::mono::effects`].
    ///
    /// As `no_foreign_callback`, it is about the crate's own code and what that drops, and not about what a binding does to
    /// pass values: C's allocates handles, and takes the locks of the allocator and of the runtime's pools. No thread holds one
    /// of those while it runs anything but an allocation, and a check of a borrow fails rather than waits, so a caller that keeps
    /// a lock of its own can wait for them. Each binding has to see to that for its own glue.
    pub no_block: bool,
    /// One entry per slot of what it returns: of a tuple each element, or else the value, and then the error, if any. It is what
    /// the slot borrows from: the one argument whose lifetime its type names, or `'static`.
    pub loans: Vec<Option<Arg>>,
    /// What the glue calls.
    pub access: Access,
}

/// What an exported function does. All but the first are of the glue's making, and only `From` and `Into` of the
/// crate's.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Access {
    /// It calls the function at its path.
    Call,
    /// It is `From` or `TryFrom` of its type, whose one parameter is the source.
    From {
        fallible: bool,
    },
    /// It is `From` of its receiver for the type that it returns.
    Into,
    /// It makes its type of the fields of this variant, or of a struct's.
    Make(Option<String>),
    /// It says which variant its receiver is, counted from 0.
    Which,
    /// It takes its receiver apart into the fields of this variant, if it is that, or into a struct's.
    Take(Option<String>),
    /// It lends one field of this variant, if its receiver is that, or of a struct, or gives a plain one.
    Get(Option<String>, usize),
    /// A list without items, and room for as many as it says.
    New,
    /// A list of this many zeros.
    Zeroed,
    Push,
    Pop,
    /// It lends the item at an index, or gives a plain one.
    Item,
    Clone,
    Eq,
    Hash,
    Debug,
}

impl Function {
    /// What it returns if it doesn't fail, each by itself.
    pub fn oks(&self) -> &[Type] {
        match &self.ok {
            Type::Tuple(all) if !self.ok.is_plain() => all,
            Type::Option(it) if self.is_group() => match &**it {
                Type::Tuple(all) => all,
                _ => unreachable!("a group is a tuple"),
            },
            ty => std::slice::from_ref(ty),
        }
    }

    /// Whether it returns an `Option` of a tuple that isn't plain, whose parts cross by themselves.
    pub fn is_group(&self) -> bool {
        matches!(&self.ok, Type::Option(it) if matches!(**it, Type::Tuple(_)) && !it.is_plain())
    }

    /// What it returns: the success slots in order, followed by the error, each with what it borrows from.
    pub fn slots(&self) -> impl Iterator<Item = (&Type, Option<Arg>)> {
        (self.oks().iter().chain(&self.err)).zip(self.loans.iter().copied())
    }

    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// The one argument whose borrow what it returns keeps.
    pub fn keeps(&self) -> Option<Arg> {
        let lender = self.loans.iter().flatten().find(|it| **it != Arg::Static);
        lender.copied().filter(|_| self.holds)
    }
}

/// An argument of a call, which what it returns may borrow from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Arg {
    /// Its `self`.
    Receiver,
    /// Its parameter at this place among [`Function::params`].
    Param(usize),
    /// `'static`, which no argument lends.
    Static,
}

/// How a method takes `self`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Receiver {
    /// `&self`
    Ref,
    /// `&mut self`
    Mut,
    /// `self`
    Owned,
}

impl Receiver {
    /// The type of `self`, of a method of `owner`.
    pub fn of(self, api: &Api, owner: &Type) -> Type {
        match self {
            Self::Ref if owner.is_plain() => Type::Ref(Mutability::Not, Box::new(owner.clone())),
            Self::Ref => api.lent(owner),
            Self::Mut => Type::Ref(Mutability::Mut, Box::new(owner.clone())),
            Self::Owned => owner.clone(),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

/// A type as the API uses it, in the exact form that the crate's function takes or returns.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Type {
    Unit,
    Bool,
    Int(Int),
    /// `u128`, which C passes as its two `u64` halves.
    U128,
    /// `i128`, which C passes as the two `u64` halves of its two's-complement bits.
    I128,
    F32,
    F64,
    /// `MaybeNan<f32>`, whose JavaScript binding accepts `NaN`.
    MaybeNanF32,
    /// `MaybeNan<f64>`, whose JavaScript binding accepts `NaN`.
    MaybeNanF64,
    /// `[T; N]` of plain items.
    Array(usize, Box<Type>),
    /// Of a plain value, or of an object or a borrow, whose null is none.
    Option(Box<Type>),
    /// A plain `Result` inside another type or as a parameter. A function's or a closure's own is its [`Function::ok`] and
    /// [`Function::err`] instead.
    Result(Box<Type>, Box<Type>),
    /// A plain tuple of one element or more, or what a function returns.
    Tuple(Vec<Type>),
    Record(usize),
    Enum(usize),
    Object(usize),
    /// What a borrow of this object leads to, if that is a `str` or a slice.
    Slice(usize),
    Ref(Mutability, Box<Type>),
    /// `&dyn Fn` or `&mut dyn FnMut`, only as a parameter: a function and its data, lent for the call.
    Closure(Box<Closure>),
}

/// A [`Type::Closure`]: what it takes and returns, each a plain value or an object of its own.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Closure {
    pub is_mut: bool,
    pub params: Vec<Type>,
    pub ok: Type,
    /// The error of a `Result` it returns.
    pub err: Option<Type>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Mutability {
    Not,
    Mut,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Int {
    U8,
    U16,
    U32,
    U64,
    Usize,
    I8,
    I16,
    I32,
    I64,
    Isize,
}

impl Int {
    /// Every one, by its Rust name.
    const ALL: [(Self, &'static str); 10] = [
        (Self::U8, "u8"),
        (Self::U16, "u16"),
        (Self::U32, "u32"),
        (Self::U64, "u64"),
        (Self::Usize, "usize"),
        (Self::I8, "i8"),
        (Self::I16, "i16"),
        (Self::I32, "i32"),
        (Self::I64, "i64"),
        (Self::Isize, "isize"),
    ];

    /// Its Rust name.
    pub fn rust(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    /// The integer of a Rust name.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|it| it.1 == name).map(|it| it.0)
    }
}

/// Call `f` on `ty` and on every type within it.
pub fn each(ty: &Type, f: &mut dyn FnMut(&Type)) {
    f(ty);
    match ty {
        Type::Array(_, it) | Type::Option(it) | Type::Ref(_, it) => each(it, f),
        Type::Result(ok, err) => {
            each(ok, f);
            each(err, f);
        }
        Type::Closure(it) => {
            for ty in it.params.iter().chain([&it.ok]).chain(&it.err) {
                each(ty, f);
            }
        }
        Type::Tuple(all) => all.iter().for_each(|it| each(it, f)),
        _ => {}
    }
}

impl Type {
    /// Whether it has no memory of its own and borrows nothing, so that it crosses by value.
    pub fn is_plain(&self) -> bool {
        let mut is_plain = true;
        each(self, &mut |it| {
            is_plain &= !matches!(
                it,
                Self::Object(_) | Self::Slice(_) | Self::Ref(..) | Self::Closure(_)
            );
        });
        is_plain
    }

    pub fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    /// Whether it is a borrow of an object or a part of one.
    pub fn is_ref(&self) -> bool {
        matches!(self, Self::Ref(..)) && !self.base().is_plain()
    }

    /// What an `Option` that isn't plain is of, or the type itself.
    pub fn some(&self) -> &Type {
        match self {
            Self::Option(it) if !it.is_plain() => it,
            ty => ty,
        }
    }

    /// The type behind any reference.
    pub fn base(&self) -> &Type {
        match self {
            Self::Ref(_, it) => it.base(),
            ty => ty,
        }
    }
}
