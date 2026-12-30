//! What JavaScript gets of a library's native code: a Node-API addon for Node, Bun and Deno. It has the same functions over the same
//! [raw values](Is) as `index.mjs`, which makes of those the API that `snek js` has over WebAssembly.
//!
//! - A number of at most 32 bits is a `number`, a larger one a `bigint`, and `()` is `null`.
//! - What owns memory, borrows or hides its fields is a handle, which only the native code looks into.
//! - Any other struct or tuple is an array of its fields. A variant without fields is its place in the enum, and one with some is an array
//!   of that and its fields. An `Option` is its value or `null`, and in an array of one if that value may be `null` itself.
//!
//! Text and lists of bytes cross as a `Uint8Array`, and other lists as an array, of which `index.mjs` makes a typed array if its
//! numbers have a fixed width.
//!
//! A value that borrows another is a handle too, whose raw value the native code keeps a use of the lender with. It is made only by the
//! crate's functions, so it has no `make`, and [`split`](Handle::split) gives its fields with the borrow as a handle of its own.

use crate::abi::Abi;
use crate::collect::Sources;
use crate::ir::{Access, Api, Arg, Field, Form, Function, Int, Mutability, Type, Variant};
use crate::package::{Files, Library};
use crate::rattle::names::Names;
use crate::typescript::{self as ts, Bindings};
use serde::Serialize;

type Result<T> = std::result::Result<T, String>;

/// The crates of Rattle with the functions of a Node-API addon, for the folder of all crates.
pub fn crossing(library: &Library, names: &Names) -> Result<Files> {
    let abi = Abi::for_names(&library.api, &library.name)?;
    let native = Native::new(&library.api, &library.sources)?;
    crate::rattle::node::files(&abi, &native, &library.sources, names)
}

/// The JavaScript package around that addon, which finds it beside itself as `NAME.node`.
pub fn node(library: &Library) -> Result<Files> {
    let load = NODE.replace("NAME", &library.name);
    let abi = Abi::for_names(&library.api, &library.name)?;
    Native::new(&library.api, &library.sources)?
        .files(&load, crate::header::native_contract_hash(&abi))
}

const NODE: &str = include_str!("native/node.mjs");
pub const RUNTIME: &str = include_str!("native/native.mjs");

/// What JavaScript calls to end what a handle has, as [`ours`].
pub const FREE: &str = "free";

/// What JavaScript calls to cancel the task of an async function.
pub const CANCEL: &str = "cancel";

/// What JavaScript calls one of the addon's own functions, which no function of a crate's can be called.
pub fn ours(name: &str) -> String {
    format!("::{name}")
}

/// What only a native package has: WebAssembly can't read memory that isn't its own.
const LOAD: &str = "
export interface NativeApi extends Api {
  /** The caller's bytes as a region, without a copy. A call reads them where they lie. */
  borrowBytes(bytes: Uint8Array): Region;
}
/** Loads the native code of this package. A package of the same crates has the same `Api`, native or WebAssembly. */
export declare function load(): Promise<NativeApi>;
";

/// What a value is to JavaScript.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Is {
    Unit,
    Boolean,
    /// Of 32 bits.
    Single,
    Double,
    #[serde(rename = "maybe_single")]
    MaybeSingle,
    #[serde(rename = "maybe_double")]
    MaybeDouble,
    Integer(u32, bool),
    /// One that its crate hides.
    Hidden,
    Struct(Shape),
    Enum(Vec<Shape>),
    /// Whether the value may be `null` itself.
    Option(usize, bool),
    /// Of these items.
    Vec(usize),
    String,
    /// A borrow of a list. Its text has no such name, as each string of JavaScript's has a `slice`.
    #[serde(rename = "lent")]
    Slice(usize),
    /// A borrow of a text.
    Text,
}

/// A struct, a tuple or a variant.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shape {
    pub name: String,
    pub members: Vec<Member>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Member {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub of: usize,
}

/// The names of the native functions of a handle, which say what it is to both sides.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Handle {
    /// Makes one of the raw value that it would be without a handle.
    #[serde(serialize_with = "called")]
    pub make: Option<String>,
    /// Gives that and leaves an empty handle, or copies what a borrow leads to.
    #[serde(serialize_with = "called")]
    pub split: Option<String>,
    /// Copies bytes to the start of what a `&mut` borrow leads to.
    #[serde(serialize_with = "called")]
    pub write: Option<String>,
}

/// The name that JavaScript calls it by, where Rattle's has none of that.
fn called<S: serde::Serializer>(
    name: &Option<String>,
    to: S,
) -> std::result::Result<S::Ok, S::Error> {
    name.as_deref().map(ours).serialize(to)
}

/// How a call uses what it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Use {
    Move,
    Shared,
    Unique,
    /// Bytes or text of JavaScript's, for as long as the call. What the result keeps a borrow of is never one, as JavaScript may change
    /// or detach them then: that takes a handle of Rattle's bytes or text, which `snek js` has a region for too.
    Region,
}

#[derive(Clone, Debug, Serialize)]
pub struct Parameter {
    pub of: usize,
    pub access: Use,
}

#[derive(Clone, Debug, Serialize)]
pub struct Call {
    /// The path that `snek js` has for it.
    pub export: String,
    /// The name of the native function.
    pub native: String,
    #[serde(skip)]
    pub call: String,
    pub parameters: Vec<Parameter>,
    pub result: usize,
    /// Whether it gives a promise.
    pub is_async: bool,
}

/// One type, whose number is its place among all.
#[derive(Clone, Debug)]
pub struct Entry {
    /// For a borrow a [`Type::Ref`], for what a function fails with a [`Type::Result`], and for a tuple a [`Type::Tuple`], also of what
    /// owns memory.
    pub ty: Type,
    /// As `snek js` has it, with paths of Rattle's.
    pub name: String,
    pub is: Is,
    pub handle: Option<Handle>,
}

/// All that JavaScript gets.
pub struct Native<'a> {
    pub api: &'a Api,
    sources: &'a Sources,
    pub types: Vec<Entry>,
    pub calls: Vec<Call>,
}

/// The functions of a library's crates, with the type that each is a method of, and none that only a binding of another language needs.
pub fn functions(api: &Api) -> impl Iterator<Item = (Option<Type>, &Function)> {
    api.all().filter(|it| it.1.access == Access::Call)
}

/// What a function gives, as one type.
pub fn result(function: &Function) -> Type {
    match &function.err {
        Some(err) => Type::Result(Box::new(function.ok.clone()), Box::new(err.clone())),
        None => function.ok.clone(),
    }
}

/// The parameters of a function, with its receiver first.
pub fn parameters(api: &Api, owner: Option<&Type>, function: &Function) -> Vec<(Arg, Type)> {
    let own = function
        .receiver
        .zip(owner)
        .map(|(it, owner)| (Arg::Receiver, it.of(api, owner)));
    let all = function.params.iter().enumerate();
    let all = all.map(|(n, it)| (Arg::Param(n), it.ty.clone()));
    own.into_iter().chain(all).collect()
}

/// The name of a type in the native code, unique in its library.
pub fn ident(api: &Api, ty: &Type) -> String {
    let path = api.path(ty).cloned().unwrap_or_default();
    path.get(1..).unwrap_or_default().join("_")
}

/// Whether a raw value of this type may be `null`.
fn is_nullable(ty: &Type) -> bool {
    matches!(ty, Type::Unit | Type::Option(_))
}

/// Whether an `Option` of this is an array of one.
pub fn is_boxed(inner: &Type) -> bool {
    is_nullable(inner)
}

impl<'a> Native<'a> {
    pub fn new(api: &'a Api, sources: &'a Sources) -> Result<Self> {
        let mut native = Native {
            api,
            sources,
            types: Vec::new(),
            calls: Vec::new(),
        };
        let mut refused = Vec::new();
        for (owner, function) in functions(api) {
            match native.call(owner.as_ref(), function) {
                Ok(it) => native.calls.push(it),
                Err(error) => refused.push(format!(
                    "no native binding for {}: {error}",
                    function.path.join("::")
                )),
            }
        }
        for adapter in &api.async_functions {
            match native.call(None, &adapter.function) {
                Ok(it) => native.calls.push(Call {
                    export: format!("{}_async", it.export),
                    native: format!("{}_async", it.native),
                    call: format!("{}_async", it.call),
                    is_async: true,
                    ..it
                }),
                Err(error) => refused.push(format!(
                    "no async native binding for {}: {error}",
                    adapter.function.path.join("::")
                )),
            }
        }
        match refused.is_empty() {
            true => Ok(native),
            false => Err(refused.join("\n")),
        }
    }

    fn call(&mut self, owner: Option<&Type>, function: &Function) -> Result<Call> {
        let source = self.sources.functions.get(&function.path);
        let export = self
            .sources
            .aliases
            .apply(source.ok_or("no source has it")?);
        let call = match (export.rsplit_once("::impl-"), owner) {
            // Rattle names the lifetimes of an `impl` too, and JavaScript has its type without any.
            (Some((_, it)), Some(owner)) if self.keeps(owner) => {
                let (of, name) = it.rsplit_once("::").ok_or("a method has a type")?;
                format!("{}::{name}", of.split('-').next().unwrap_or(of))
            }
            (Some((_, it)), _) => it.to_string(),
            (None, _) => export.rsplit("::").next().unwrap_or(&export).to_string(),
        };
        let mut parameters = Vec::new();
        let mut changed = 0;
        for (arg, ty) in self::parameters(self.api, owner, function) {
            let is_kept = function.keeps() == Some(arg);
            parameters.push(self.parameter(&ty, is_kept)?);
            changed += usize::from(matches!(&ty, Type::Ref(Mutability::Mut, it) if self.keeps(it)));
        }
        let result = result(function);
        if changed > 1 {
            return Err("it changes two values that borrow".into());
        }
        if changed > 0 && (function.holds || function.slots().any(|it| it.1.is_some())) {
            return Err("it changes a value that borrows, and gives another borrow".into());
        }
        if let Type::Result(ok, _) = &result
            && has_borrow(ok)
        {
            return Err("it gives a borrow or an error".into());
        }
        Ok(Call {
            export,
            native: function.path[1..].join("::"),
            call,
            parameters,
            result: self.number(&result)?,
            is_async: false,
        })
    }

    /// Whether a value of this type borrows another for as long as it lives.
    pub fn keeps(&self, ty: &Type) -> bool {
        matches!(ty, Type::Object(i) if self.api.objects[*i].lifetimes > 0)
    }

    /// Whether a call by value leaves the caller its handle. One that lends its parts is in a handle, and no call copies what that has.
    fn is_copy(&self, ty: &Type) -> bool {
        !matches!(ty, Type::Object(_))
            && (self.api.path(ty)).is_some_and(|path| self.sources.copies.contains(path))
    }

    /// `is_kept` says that the result keeps a borrow of it.
    fn parameter(&mut self, ty: &Type, is_kept: bool) -> Result<Parameter> {
        let (of, access) = match ty {
            Type::Closure(_) => return Err("it takes a callback".into()),
            Type::Ref(_, it) if matches!(**it, Type::Closure(_)) => {
                return Err("it takes a callback".into());
            }
            Type::Ref(m, it) => match (&**it, m) {
                (Type::Slice(_), Mutability::Mut) => {
                    return Err("it changes a list of JavaScript's in place".into());
                }
                (Type::Slice(i), _) if is_kept => (Type::Object(*i), Use::Shared),
                (Type::Slice(i), _) => {
                    let form = &self.api.objects[*i].form;
                    if !form.is_bytes() && *form != Form::String {
                        return Err("it borrows a list of other than bytes from JavaScript".into());
                    }
                    (ty.clone(), Use::Region)
                }
                (it, Mutability::Mut) if it.is_plain() => {
                    return Err("it changes a plain value in place".into());
                }
                (it, Mutability::Mut) => (it.clone(), Use::Unique),
                (it, Mutability::Not) => (it.clone(), Use::Shared),
            },
            it if has_borrow(it) => return Err("it takes a borrow in another value".into()),
            it => (it.clone(), Use::Move),
        };
        Ok(Parameter {
            of: self.number(&of)?,
            access,
        })
    }

    /// A tuple as such, also if it is an object.
    pub fn plainly(&self, ty: &Type) -> Type {
        match ty {
            Type::Object(i) => match &self.api.objects[*i].form {
                Form::Tuple(all) => Type::Tuple(all.clone()),
                Form::Array(n, it) => Type::Array(*n, Box::new(it.clone())),
                _ => ty.clone(),
            },
            _ => ty.clone(),
        }
    }

    /// The number of a type, which it describes if nothing did.
    pub fn number(&mut self, ty: &Type) -> Result<usize> {
        let ty = self.plainly(ty);
        if let Some(it) = self.types.iter().position(|it| it.ty == ty) {
            return Ok(it);
        }
        let number = self.types.len();
        let name = self.name(&ty)?;
        self.types.push(Entry {
            ty: ty.clone(),
            name,
            is: Is::Hidden,
            handle: None,
        });
        let (is, handle) = self.is(&ty)?;
        self.types[number].is = is;
        self.types[number].handle = handle;
        Ok(number)
    }

    /// The same of a part of another type.
    fn part(&mut self, ty: &Type) -> Result<usize> {
        match self.keeps(ty) {
            true => Err("it has a value that borrows inside another value".into()),
            false => self.number(ty),
        }
    }

    /// The number of a type that something here has.
    pub fn of(&self, ty: &Type) -> Option<usize> {
        let ty = self.plainly(ty);
        self.types.iter().position(|it| it.ty == ty)
    }

    /// As the WebAssembly backend has it, so that both name it the same in TypeScript.
    fn name(&self, ty: &Type) -> Result<String> {
        let list = |all: &[Type]| -> Result<String> {
            let all: Result<Vec<String>> =
                all.iter().map(|it| self.name(&self.plainly(it))).collect();
            Ok(all?.join(", "))
        };
        let one = |it: &Type| self.name(&self.plainly(it));
        Ok(match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(it) => it.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            Type::F32 => "f32".into(),
            Type::F64 => "f64".into(),
            Type::MaybeNanF32 => "MaybeNan<f32>".into(),
            Type::MaybeNanF64 => "MaybeNan<f64>".into(),
            Type::Option(it) => format!("Option<{}>", one(it)?),
            Type::Result(ok, err) => format!("Result<{}, {}>", one(ok)?, one(err)?),
            Type::Tuple(all) => format!("({})", list(all)?),
            Type::Ref(m, it) => match &**it {
                Type::Slice(i) => match (&self.api.objects[*i].form, m) {
                    (Form::List(it), Mutability::Not) => format!("[{}]", one(it)?),
                    (Form::List(it), Mutability::Mut) => format!("[mut {}]", one(it)?),
                    _ => "str".into(),
                },
                _ => return Err("it lends one value".into()),
            },
            Type::Array(..) => return Err("it has an array".into()),
            Type::Object(i) => match &self.api.objects[*i].form {
                Form::String => "String".into(),
                Form::List(it) => format!("Vec<{}>", one(it)?),
                _ => self.path(ty)?,
            },
            Type::Record(_) | Type::Enum(_) => self.path(ty)?,
            Type::Slice(_) | Type::Closure(_) => return Err("it has no size".into()),
        })
    }

    fn path(&self, ty: &Type) -> Result<String> {
        let path = self.api.path(ty).ok_or("it has no name")?;
        let source = self.sources.types.get(path);
        let source = source.ok_or_else(|| format!("no source has the type {}", path.join("::")))?;
        Ok(self.sources.aliases.apply(source))
    }

    fn shape(&mut self, name: &str, fields: &[Field]) -> Result<Shape> {
        let mut members = Vec::new();
        for it in fields {
            let is_number = it.name.bytes().all(|it| it.is_ascii_digit());
            members.push(Member {
                name: (!is_number).then(|| it.name.clone()),
                of: self.part(&it.ty)?,
            });
        }
        Ok(Shape {
            name: name.into(),
            members,
        })
    }

    fn shapes(&mut self, variants: &[Variant]) -> Result<Is> {
        let all = variants.iter().map(|it| self.shape(&it.name, &it.fields));
        Ok(Is::Enum(all.collect::<Result<_>>()?))
    }

    fn is(&mut self, ty: &Type) -> Result<(Is, Option<Handle>)> {
        let named = |api: &Api, write: bool| {
            let name = ident(api, ty.base());
            Some(match ty {
                Type::Ref(m, _) => Handle {
                    make: None,
                    split: Some(match m {
                        Mutability::Mut => format!("read_{name}_mut"),
                        Mutability::Not => format!("read_{name}"),
                    }),
                    write: (write && *m == Mutability::Mut).then(|| format!("write_{name}")),
                },
                // Nothing of JavaScript's may lend what it keeps, so only a function makes one.
                Type::Object(i) if api.objects[*i].lifetimes > 0 => Handle {
                    make: None,
                    split: Some(format!("split_{name}")),
                    write: None,
                },
                _ => Handle {
                    make: Some(format!("make_{name}")),
                    split: Some(format!("split_{name}")),
                    write: None,
                },
            })
        };
        let api = self.api;
        Ok(match ty {
            Type::Unit => (Is::Unit, None),
            Type::Bool => (Is::Boolean, None),
            Type::Int(it) => {
                let is_signed = it.rust().starts_with('i');
                let bits = match it {
                    Int::U8 | Int::I8 => 8,
                    Int::U16 | Int::I16 => 16,
                    Int::U32 | Int::I32 => 32,
                    _ => 64,
                };
                (Is::Integer(bits, is_signed), None)
            }
            Type::U128 => (Is::Integer(128, false), None),
            Type::I128 => (Is::Integer(128, true), None),
            Type::F32 => (Is::Single, None),
            Type::F64 => (Is::Double, None),
            Type::MaybeNanF32 => (Is::MaybeSingle, None),
            Type::MaybeNanF64 => (Is::MaybeDouble, None),
            Type::Option(it) => {
                let boxed = is_boxed(&self.plainly(it));
                (Is::Option(self.part(it)?, boxed), None)
            }
            Type::Result(ok, err) => {
                let mut shape = |name: &str, it: &Type| -> Result<Shape> {
                    let of = self.part(it)?;
                    let name = name.to_string();
                    let members = vec![Member { name: None, of }];
                    Ok(Shape { name, members })
                };
                (Is::Enum(vec![shape("Ok", ok)?, shape("Err", err)?]), None)
            }
            Type::Tuple(all) => {
                let of = all.iter().map(|it| self.part(it));
                let members = of.map(|of| {
                    Ok(Member {
                        name: None,
                        of: of?,
                    })
                });
                let members = members.collect::<Result<_>>()?;
                let name = String::new();
                (Is::Struct(Shape { name, members }), None)
            }
            Type::Record(i) => match api.records[*i].opaque {
                Some(_) => (Is::Hidden, Some(Handle::default())),
                None => (Is::Struct(self.shape("", &api.records[*i].fields)?), None),
            },
            Type::Enum(i) => (self.shapes(&api.enums[*i].variants)?, None),
            Type::Ref(_, it) => {
                let Type::Slice(i) = **it else {
                    return Err("it lends one value".into());
                };
                match &api.objects[i].form {
                    Form::List(it) if it.is_plain() => {
                        let is_bytes = api.objects[i].form.is_bytes();
                        if matches!(ty, Type::Ref(Mutability::Mut, _)) && !is_bytes {
                            return Err("it lends a list of other than bytes to write".into());
                        }
                        (Is::Slice(self.number(it)?), named(api, true))
                    }
                    Form::List(_) => return Err("it lends a list of what isn't plain".into()),
                    _ => (Is::Text, named(api, false)),
                }
            }
            Type::Object(i) => {
                let object = &api.objects[*i];
                if object.lifetimes > 1 {
                    return Err("it keeps borrows of more than one lifetime".into());
                }
                if object.lifetimes > 0 && !object.sync {
                    return Err("it keeps a borrow, and isn't `Sync`".into());
                }
                match &api.objects[*i].form {
                    Form::Hidden => (Is::Hidden, Some(Handle::default())),
                    Form::Struct(all) => (Is::Struct(self.shape("", all)?), named(api, false)),
                    Form::Enum(all) => (self.shapes(all)?, named(api, false)),
                    Form::List(it) => (Is::Vec(self.part(it)?), named(api, false)),
                    Form::String => (Is::String, named(api, false)),
                    Form::Tuple(_) | Form::Array(..) => return Err("it has an array".into()),
                }
            }
            Type::Array(..) => return Err("it has an array".into()),
            Type::Slice(_) | Type::Closure(_) => return Err("it has no size".into()),
        })
    }

    /// Which types a caller has a value of, and not only bytes of its own that a function reads as one.
    fn declared(&self) -> Vec<bool> {
        let mut found = vec![false; self.types.len()];
        let taken = self.calls.iter().flat_map(|it| &it.parameters);
        let mut next: Vec<usize> = (taken.filter(|it| it.access != Use::Region))
            .map(|it| it.of)
            .collect();
        next.extend(self.calls.iter().map(|it| it.result));
        while let Some(i) = next.pop() {
            if std::mem::replace(&mut found[i], true) {
                continue;
            }
            match &self.types[i].is {
                Is::Struct(it) => next.extend(it.members.iter().map(|it| it.of)),
                Is::Enum(all) => next.extend(all.iter().flat_map(|it| &it.members).map(|it| it.of)),
                Is::Option(of, _) | Is::Vec(of) | Is::Slice(of) => next.push(*of),
                _ => {}
            }
        }
        found
    }

    /// The declarations, and the tree of the API that `index.mjs` makes.
    pub fn typescript(&self) -> Result<(String, Bindings)> {
        // The numbers of what no type of a function's is, but its bytes.
        let byte = |types: &mut Vec<ts::Type<'_>>, names: &mut Vec<String>| {
            types.push(ts::Type::Number(ts::TypedArray::Uint8));
            names.push("u8".into());
            types.len() - 1
        };
        let mut names: Vec<String> = self.types.iter().map(|it| it.name.clone()).collect();
        let mut types = Vec::new();
        fn variant(it: &Shape) -> ts::Variant<'_> {
            let members = it.members.iter();
            ts::Variant {
                tag: &it.name,
                fields: members.map(|it| (it.name.as_deref(), it.of)).collect(),
            }
        }
        let some = |of: usize| {
            let one = |tag, fields| ts::Variant { tag, fields };
            vec![one("None", vec![]), one("Some", vec![(None, of)])]
        };
        let declared = self.declared();
        for (it, is_declared) in self.types.iter().zip(declared) {
            let is_lent = matches!(it.ty, Type::Ref(..));
            let can_make = !self.keeps(&it.ty);
            types.push(match &it.is {
                _ if !is_declared => ts::Type::Undeclared,
                Is::Unit => ts::Type::Unit,
                Is::Boolean => ts::Type::Bool,
                Is::Single | Is::MaybeSingle => ts::Type::Number(ts::TypedArray::Float32),
                Is::Double | Is::MaybeDouble => ts::Type::Number(ts::TypedArray::Float64),
                Is::Integer(bits, signed) => ts::Type::integer(*bits, *signed, is_word(&it.ty))?,
                Is::Hidden => ts::Type::Hidden,
                Is::Struct(it) => ts::Type::Struct(variant(it), can_make),
                Is::Enum(all) => ts::Type::Enum(all.iter().map(variant).collect(), can_make),
                Is::Option(of, _) => ts::Type::Enum(some(*of), !has_borrow(&it.ty)),
                Is::Vec(element) | Is::Slice(element) => ts::Type::List {
                    element: *element,
                    text: false,
                    can_make: !is_lent,
                    can_split: true,
                },
                Is::String | Is::Text => ts::Type::List {
                    element: usize::MAX,
                    text: true,
                    can_make: !is_lent,
                    can_split: true,
                },
            });
        }
        let last = byte(&mut types, &mut names);
        for it in &mut types {
            if let ts::Type::List { element, .. } = it
                && *element == usize::MAX
            {
                *element = last;
            }
        }
        let functions = self.calls.iter().map(|it| ts::Function {
            export: &it.export,
            call: &it.call,
            parameters: it
                .parameters
                .iter()
                .map(|it| match it.access {
                    Use::Region => ts::Parameter::Region(it.of, ts::Access::Read),
                    Use::Unique => ts::Parameter::Value(it.of, ts::Access::Change),
                    // The call gets a copy, and the handle stays.
                    Use::Move if !self.is_copy(&self.types[it.of].ty) => {
                        ts::Parameter::Value(it.of, ts::Access::Take)
                    }
                    Use::Move | Use::Shared => ts::Parameter::Value(it.of, ts::Access::Read),
                })
                .collect(),
            result: it.result,
            is_async: it.is_async,
        });
        let (text, bindings) = ts::generate(&names, &types, functions)?;
        Ok((
            format!(
                "/** Generated by snek-ffi. Rattle's 64-bit MIR proof assumes the declared foreign contracts. All else is only tested. */{text}"
            ),
            bindings,
        ))
    }

    /// The package of Node, whose `index.mjs` is `load`.
    fn files(&self, load: &str, contract: u64) -> Result<Files> {
        let [table, declarations] = self.described(contract)?;
        Ok(vec![
            ("index.mjs".into(), load.into()),
            ("index.json".into(), table),
            ("native.mjs".into(), RUNTIME.into()),
            ("shared.mjs".into(), ts::SHARED.into()),
            ("index.d.mts".into(), declarations.clone()),
            ("index.d.ts".into(), declarations),
        ])
    }

    /// `index.json`, which has all that only this library needs, and its declarations.
    fn described(&self, contract: u64) -> Result<[String; 2]> {
        #[derive(Serialize)]
        struct One<'a> {
            is: &'a Is,
            handle: &'a Option<Handle>,
            /// Whether there is nothing to free, and nothing borrowed.
            is_plain: bool,
            is_copy: bool,
            /// Whether its handle keeps a borrow of what lent it, until the value is freed or moves.
            is_kept: bool,
            /// Whether it is an `usize` or an `isize`, as `layouts` of the web has it.
            word: bool,
        }
        #[derive(Serialize)]
        struct Table<'a> {
            contract: String,
            names: Vec<&'a str>,
            functions: &'a [Call],
            types: Vec<One<'a>>,
            bindings: &'a Bindings,
        }
        let (declarations, bindings) = self.typescript()?;
        let types = self.types.iter().map(|it| One {
            is: &it.is,
            handle: &it.handle,
            is_plain: it.ty.is_plain(),
            is_copy: self.is_copy(&it.ty),
            is_kept: self.keeps(&it.ty),
            word: is_word(&it.ty),
        });
        let table = Table {
            contract: contract.to_string(),
            names: self.types.iter().map(|it| &*it.name).collect(),
            functions: &self.calls,
            types: types.collect(),
            bindings: &bindings,
        };
        let table = serde_json::to_string(&table).map_err(|it| it.to_string())?;
        Ok([table, format!("{declarations}{LOAD}")])
    }
}

/// Whether its width is that of an address, which another target may have another of.
fn is_word(ty: &Type) -> bool {
    matches!(ty, Type::Int(Int::Usize | Int::Isize))
}

/// Whether some part of it is a borrow.
pub fn has_borrow(ty: &Type) -> bool {
    let mut found = false;
    crate::ir::each(ty, &mut |it| found |= matches!(it, Type::Ref(..)));
    found
}
