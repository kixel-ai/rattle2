//! What CPython finds an extension by: its tables as static data, with the small functions between those and Rattle's, and what a
//! crate imports as `mir2llvm_py_NAME`, which reads CPython's own data. All that decides anything is in Rattle.
//!
//! Rattle can't make a pointer to a function with a `requires`, so no crate can write these tables. Each function that they name has
//! to have the signature that CPython calls it with, which [`Extension::add`] checks before the types are lost.
//!
//! The loader supplies the attached thread and live arguments. All targets have pointers and a `Py_ssize_t` of 64 bits.

use crate::{Binding, Module};
use rattle_ir::interface::{Access, Interface, OPTION, RESULT, Signature, Type, is_elided};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

impl std::str::FromStr for Abi {
    type Err = String;

    fn from_str(name: &str) -> Result<Self> {
        match name {
            "abi3" => Ok(Abi::Abi3),
            "abi3t" => Ok(Abi::Abi3t),
            _ => Err(format!(
                "CPython has a stable ABI abi3 and abi3t, and not `{name}`"
            )),
        }
    }
}

/// The stable ABI that an extension is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abi {
    /// Each CPython with a GIL, from 3.11 on.
    Abi3,
    /// Each from 3.15 on, also those without a GIL, where only CPython knows how large an object is.
    Abi3t,
}

/// An extension module.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    /// Without its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
    /// What CPython runs as it loads the module: a function of it that gives 0, or -1 with an exception.
    pub execute: Option<String>,
    /// What drops the value of an instance, in the memory that this then frees.
    pub end: Option<String>,
    /// What gives a buffer of an instance of a class with `has_buffer`.
    pub buffer: Option<String>,
    /// The functions of the module.
    #[serde(default)]
    pub functions: Vec<Method>,
    /// The classes, each made by its place here.
    #[serde(default)]
    pub classes: Vec<Class>,
    /// The functions that classes of Python's own get, each made by its place here.
    #[serde(default)]
    pub attached: Vec<Method>,
    /// The exceptions, each made by its place here.
    #[serde(default)]
    pub exceptions: Vec<Exception>,
}

/// How CPython passes the arguments of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Passes {
    /// `self`, or the module, alone.
    Alone,
    /// One, and no `self`.
    One,
    /// `self`, or the module, an array of all others, and the names of the last ones.
    Fast,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Method {
    pub name: String,
    /// With the signature, as CPython reads it from the first line.
    #[serde(default)]
    pub docs: String,
    /// The MIR path of the function.
    pub path: String,
    pub passes: Passes,
    #[serde(default)]
    pub is_static: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    /// With its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
    /// Whether another is below it.
    #[serde(default)]
    pub is_base: bool,
    #[serde(default)]
    pub has_buffer: bool,
    #[serde(default)]
    pub methods: Vec<Method>,
    /// The MIR paths of `repr()`, `==`, `hash()` and `len()`.
    pub repr: Option<String>,
    pub compare: Option<String>,
    pub hash: Option<String>,
    pub len: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    /// With its package.
    pub name: String,
    #[serde(default)]
    pub docs: String,
}

/// A type in the signature of a function that CPython calls.
#[derive(Clone, Copy)]
enum Want {
    Python,
    Object,
    MaybeObject,
    Objects,
    Definition,
    /// A `&mut Slot` of a type of the extension's own.
    Room,
    Buffer,
    I32,
    Isize,
    /// A new object, or an exception.
    Made,
    MaybeStatic,
    Nothing,
}

fn named(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Named { path, arguments, lifetimes }
        if path == name && arguments.is_empty() && lifetimes.is_empty())
}

fn shared(ty: &Type, name: &str, permanent: bool) -> bool {
    matches!(ty, Type::Reference { access: Access::Shared, target, lifetime }
        if named(target, name) && if permanent { lifetime == "'static" } else { is_elided(lifetime) })
}

const OBJECT: &str = "cpython_raw::Object";

impl std::fmt::Display for Want {
    /// As the source of an extension writes it.
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str(match self {
            Want::Python => "Python<'_>",
            Want::Object => "&Object",
            Want::MaybeObject => "Option<&Object>",
            Want::Objects => "&[&Object]",
            Want::Definition => "&'static ModuleDef",
            Want::Room => "&mut Slot<T>, where T is a type without arguments",
            Want::Buffer => "&mut Buffer",
            Want::I32 => "i32",
            Want::Isize => "isize",
            Want::Made => "Result<Owned, Raised>",
            Want::MaybeStatic => "Option<&'static Object>",
            Want::Nothing => "()",
        })
    }
}

impl Want {
    fn is(self, ty: &Type) -> bool {
        let of = |name: &str| match ty {
            Type::Named {
                path, arguments, ..
            } if path == name => &arguments[..],
            _ => &[],
        };
        let changed = |is: &dyn Fn(&Type) -> bool| matches!(ty, Type::Reference { access: Access::Unique, target, lifetime } if is_elided(lifetime) && is(target));
        match self {
            Want::Python => {
                matches!(ty, Type::Named { path, arguments, lifetimes }
                if path == "cpython_raw::Python" && arguments.is_empty()
                    && matches!(&lifetimes[..], [it] if is_elided(it)))
            }
            Want::Object => shared(ty, OBJECT, false),
            Want::MaybeObject => matches!(of(OPTION), [it] if shared(it, OBJECT, false)),
            Want::Objects => {
                matches!(of("core::slice::RefSlice"), [it] if shared(it, OBJECT, false))
            }
            Want::Definition => shared(ty, "cpython_raw::ModuleDef", true),
            Want::Room => changed(&|it| {
                matches!(it, Type::Named { path, arguments, .. }
                    if path == "core::slot::Slot" && matches!(&arguments[..], [Type::Named { arguments, .. }] if arguments.is_empty()))
            }),
            Want::Buffer => changed(&|it| named(it, "cpython_raw::Buffer")),
            Want::I32 => *ty == Type::Scalar("i32".into()),
            Want::Isize => *ty == Type::Scalar("isize".into()),
            Want::Made => {
                matches!(of(RESULT), [ok, error] if named(ok, "cpython_raw::Owned") && named(error, "cpython_raw::Raised"))
            }
            Want::MaybeStatic => matches!(of(OPTION), [it] if shared(it, OBJECT, true)),
            Want::Nothing => *ty == Type::Unit,
        }
    }
}

/// Where the bytes of a class's slots go in the table, by the number that CPython has for each.
struct Slot(u32, String);

struct Writer<'a> {
    binding: &'a Binding,
    interface: &'a Interface,
    abi: Abi,
    out: String,
    /// Texts and calls so far, for their names.
    count: usize,
    /// What it calls of CPython's, or reads there.
    host: BTreeSet<String>,
}

fn is_name(it: &str) -> bool {
    !it.is_empty()
        && !it.starts_with(|c: char| c.is_ascii_digit())
        && it.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

/// Why CPython can't call a function with these arguments for this result, if it can't.
fn mismatch(function: &Signature, takes: &[Want], gives: Want) -> Option<String> {
    if function.is_unsafe {
        return Some("it is `unsafe`".into());
    }
    if let Some(it) = &function.receiver {
        return Some(format!("it has the receiver `self: {it}`"));
    }
    if !function.generics.is_empty() {
        let all = function.generics.join(", ");
        return Some(format!("it has the generic parameters <{all}>"));
    }
    let own = &function.parameters;
    if own.len() != takes.len() {
        let (expected, found) = (takes.len(), own.len());
        return Some(format!(
            "expected {expected} parameters, and it has {found}"
        ));
    }
    for (number, (own, want)) in own.iter().zip(takes).enumerate() {
        if !want.is(&own.ty) {
            let (name, found) = (&own.name, &own.ty);
            return Some(format!(
                "parameter #{number} `{name}`: expected `{want}`, not `{found}`"
            ));
        }
    }
    if !gives.is(&function.result) {
        let found = &function.result;
        return Some(format!("the result: expected `{gives}`, not `{found}`"));
    }
    // Each instance has a value from the start, as `mir2llvm_py_store` makes it, until its end. That is all a `requires` can ask.
    let has_requires = function.clauses.iter().any(|it| it == "requires");
    if has_requires && !matches!(takes, [_, Want::Room]) {
        return Some("it has a `requires`, which CPython doesn't keep".into());
    }
    None
}

impl Writer<'_> {
    /// Checks the types of a function before LLVM has only addresses. In particular, one that takes ownership can't be called with a
    /// borrowed argument.
    fn symbol(&self, path: &str, takes: &[Want], gives: Want) -> Result<&str> {
        let wrong =
            |why: String| format!("unsupported CPython callback signature for {path}: {why}");
        let function = self.interface.functions.get(path);
        let function = function
            .ok_or_else(|| wrong("the crate's interface has no such public function".into()))?;
        let symbol = self.binding.exports.get(path);
        let symbol = symbol.ok_or_else(|| wrong("`[c.exports]` has no symbol for it".into()))?;
        match mismatch(function, takes, gives) {
            None => Ok(symbol),
            Some(why) => Err(wrong(why)),
        }
    }

    fn text(&mut self, text: &str) -> Result<String> {
        if text.as_bytes().contains(&0) {
            return Err(format!("embedded null in the CPython text {text:?}"));
        }
        self.count += 1;
        let name = format!("@py.text.{}", self.count);
        let bytes: String = text.bytes().map(|it| format!("\\{it:02X}")).collect();
        let _ = writeln!(
            self.out,
            "{name} = private unnamed_addr constant [{} x i8] c\"{bytes}\\00\"",
            text.len() + 1
        );
        Ok(name)
    }

    /// The entries of a table of functions, and how many there are.
    fn methods(&mut self, all: &[Method], in_class: bool) -> Result<String> {
        let mut names = BTreeSet::new();
        let mut table = String::new();
        for it in all {
            if !is_name(&it.name) || !names.insert(&it.name) {
                return Err(format!("invalid or repeated CPython method {:?}", it.name));
            }
            let (name, docs) = (self.text(&it.name)?, self.text(&it.docs)?);
            use Want::{Made, MaybeObject, Object, Objects, Python};
            let takes: &[Want] = match it.passes {
                Passes::Fast => &[Python, Object, Objects, MaybeObject],
                _ => &[Python, Object],
            };
            let own = self.symbol(&it.path, takes, Made)?.to_string();
            self.count += 1;
            let call = format!("@py.call.{}", self.count);
            // The attached token takes no bytes.
            let flags = match it.passes {
                Passes::Alone => {
                    let _ = writeln!(
                        self.out,
                        "define internal ptr {call}(ptr %this, ptr %none) {{\n  %r = call ptr @{own}(ptr %this)\n  ret ptr %r\n}}"
                    );
                    4
                }
                Passes::One => {
                    let _ = writeln!(
                        self.out,
                        "define internal ptr {call}(ptr %module, ptr %it) {{\n  %r = call ptr @{own}(ptr %it)\n  ret ptr %r\n}}"
                    );
                    8
                }
                // The values of the names, a tuple, follow those that come by position.
                Passes::Fast => {
                    self.host.insert("PyTuple_Size".into());
                    let _ = writeln!(
                        self.out,
                        "define internal ptr {call}(ptr %this, ptr %given, i64 %count, ptr %names) {{
  %has = icmp ne ptr %names, null
  br i1 %has, label %more, label %go
more:
  %n = call i64 @PyTuple_Size(ptr %names)
  %sum = add i64 %count, %n
  br label %go
go:
  %all = phi i64 [ %count, %0 ], [ %sum, %more ]
  %r = call ptr @{own}(ptr %this, ptr %given, i64 %all, ptr %names)
  ret ptr %r
}}"
                    );
                    0x82
                }
            };
            let flags = flags | if it.is_static && in_class { 0x20 } else { 0 };
            let _ = writeln!(
                table,
                "  %py.method {{ ptr {name}, ptr {call}, i32 {flags}, ptr {docs} }},"
            );
        }
        Ok(table)
    }

    fn table(&mut self, name: &str, all: &[Method], in_class: bool) -> Result<()> {
        let table = self.methods(all, in_class)?;
        // CPython takes it by a pointer that could write.
        let _ = writeln!(
            self.out,
            "@{name} = private global [{} x %py.method] [\n{table}  %py.method zeroinitializer\n]",
            all.len() + 1
        );
        Ok(())
    }

    fn class(&mut self, n: usize, it: &Class, buffer: Option<&str>) -> Result<String> {
        use Want::{Buffer, I32, Isize, Made, Object, Python};
        self.table(&format!("py.methods.{n}"), &it.methods, true)?;
        let (name, docs) = (self.text(&it.name)?, self.text(&it.docs)?);
        let mut slots = vec![
            Slot(52, "@py.dealloc".into()),
            Slot(56, docs),
            Slot(64, format!("@py.methods.{n}")),
        ];
        let one: &[Want] = &[Python, Object];
        for (slot, path, takes, gives) in [
            (45, &it.len, one, Isize),
            (59, &it.hash, one, Isize),
            (66, &it.repr, one, Made),
            (67, &it.compare, &[Python, Object, Object, I32], Made),
        ] {
            if let Some(path) = path {
                let own = self.symbol(path, takes, gives)?;
                slots.push(Slot(slot, format!("@{own}")));
            }
        }
        if it.has_buffer {
            let path = buffer.ok_or("a class has a buffer that no function gives")?;
            let own = self.symbol(path, &[Python, Object, Buffer, I32], I32)?;
            // 3.15 gave it another number, as a module's slot had the same.
            let slot = match self.abi {
                Abi::Abi3 => 1,
                Abi::Abi3t => 88,
            };
            slots.push(Slot(slot, format!("@{own}")));
        }
        let table: String = slots
            .iter()
            .map(|Slot(n, it)| format!("  %py.slot {{ i32 {n}, ptr {it} }},\n"))
            .collect();
        let _ = writeln!(
            self.out,
            "@py.slots.{n} = private global [{} x %py.slot] [\n{table}  %py.slot zeroinitializer\n]",
            slots.len() + 1
        );
        // Only ours makes an instance, and nothing gives the class another method.
        let flags = 1 << 7 | 1 << 8 | if it.is_base { 1 << 10 } else { 0 };
        Ok(format!(
            "  %py.class {{ ptr {name}, i32 {flags}, ptr @py.slots.{n} }},\n"
        ))
    }

    /// Whether the crates have this import, which is ours to define.
    fn imports(&self, name: &str) -> bool {
        self.binding.imports.values().any(|it| it == name)
    }
}

/// The entry point of an extension, and what only its host has beside the binding's own.
#[derive(Clone, Debug)]
pub struct Entry {
    pub export: String,
    pub host: BTreeSet<String>,
}

impl Extension {
    /// Adds the tables to a translated module, and all that it imports as `mir2llvm_py_NAME`. `host` names what else it imports.
    pub fn add(
        &self,
        module: &mut Module,
        binding: &Binding,
        interface: &Interface,
        host: &BTreeSet<String>,
        abi: Abi,
    ) -> Result<Entry> {
        binding.check(Some(interface))?;
        // Nothing finds a wrong name later, as the linker leaves each to CPython, which only sees it as it loads the library.
        let mut imports = binding.imports.iter();
        if let Some((path, it)) =
            imports.find(|it| !it.1.starts_with(PREFIX) && !host.contains(it.1))
        {
            return Err(format!(
                "nothing has {it}, which {path} is: `host` doesn't say that CPython does"
            ));
        }
        if let Some(it) = host
            .iter()
            .find(|it| !binding.imports.values().any(|own| own == *it))
        {
            return Err(format!("`host` has {it}, which no import is"));
        }
        let name = &self.name;
        if !is_name(name) {
            return Err(format!("invalid CPython module name {name:?}"));
        }
        let export = match abi {
            Abi::Abi3 => format!("PyInit_{name}"),
            Abi::Abi3t => format!("PyModExport_{name}"),
        };
        let mut taken = binding.exports.values().chain(binding.imports.values());
        if taken.any(|it| *it == export) {
            return Err(format!("duplicate CPython entry point for {name}"));
        }
        let mut own = Writer {
            binding,
            interface,
            abi,
            out: TYPES.into(),
            count: 0,
            host: BTreeSet::new(),
        };
        let (title, docs) = (own.text(name)?, own.text(&self.docs)?);
        own.table("py.functions", &self.functions, false)?;
        let execute = match &self.execute {
            Some(it) => {
                let it = own.symbol(it, &[Want::Python, Want::Object], Want::I32)?;
                Some(it.to_string())
            }
            None => None,
        };
        match abi {
            Abi::Abi3 => {
                let init = own.symbol(
                    "cpython::init",
                    &[Want::Python, Want::Definition],
                    Want::MaybeStatic,
                )?;
                let init = init.to_string();
                let slots = match &execute {
                    Some(it) => format!(
                        "[2 x %py.slot] [%py.slot {{ i32 2, ptr @{it} }}, %py.slot zeroinitializer]"
                    ),
                    None => "[1 x %py.slot] zeroinitializer".into(),
                };
                let _ = writeln!(
                    own.out,
                    "@py.slots = private global {slots}
%py.def = type {{ i64, ptr, ptr, i64, ptr, ptr, ptr, i64, ptr, ptr, ptr, ptr, ptr }}
@py.def = private global %py.def {{ i64 1, ptr null, ptr null, i64 0, ptr null, ptr {title}, ptr {docs}, i64 0, ptr @py.functions, ptr @py.slots, ptr null, ptr null, ptr null }}
define ptr @{export}() {{
  %r = call ptr @{init}(ptr @py.def)
  ret ptr %r
}}"
                );
            }
            // STATIC_DATA for the ABI, the name, the documentation and the functions, and DATA for the rest. The flags of the ABI say
            // that it is the stable one, with a GIL or without.
            Abi::Abi3t => {
                let execute = execute.map_or(String::new(), |it| {
                    format!("  %py.wide {{ i16 85, i16 0, i32 0, ptr @{it} }},\n")
                });
                let count = 7 + usize::from(!execute.is_empty());
                let version = 0x030f_0000;
                let _ = writeln!(
                    own.out,
                    "%py.abi = type {{ i8, i8, i16, i32, i32 }}
@py.abi = private global %py.abi {{ i8 1, i8 0, i16 7, i32 {version}, i32 {version} }}
%py.wide = type {{ i16, i16, i32, ptr }}
@py.slots = private global [{count} x %py.wide] [
  %py.wide {{ i16 109, i16 2, i32 0, ptr @py.abi }},
  %py.wide {{ i16 100, i16 2, i32 0, ptr {title} }},
  %py.wide {{ i16 101, i16 2, i32 0, ptr {docs} }},
  %py.wide {{ i16 103, i16 2, i32 0, ptr @py.functions }},
{execute}  %py.wide {{ i16 86, i16 4, i32 0, ptr null }},
  %py.wide {{ i16 87, i16 4, i32 0, ptr inttoptr (i64 1 to ptr) }},
  %py.wide zeroinitializer
]
define ptr @{export}() {{ ret ptr @py.slots }}"
                );
            }
        }
        self.classes(&mut own)?;
        let methods = own.methods(&self.attached, true)?;
        let _ = writeln!(
            own.out,
            "@py.attached = private global [{} x %py.method] [\n{methods}  %py.method zeroinitializer\n]",
            self.attached.len() + 1
        );
        let mut exceptions = String::new();
        for it in &self.exceptions {
            let (name, docs) = (own.text(&it.name)?, own.text(&it.docs)?);
            let _ = writeln!(exceptions, "  %py.exception {{ ptr {name}, ptr {docs} }},");
        }
        let _ = writeln!(
            own.out,
            "@py.exceptions = private constant [{} x %py.exception] [\n{exceptions}  %py.exception zeroinitializer\n]",
            self.exceptions.len() + 1
        );
        for (symbol, ours) in OWN {
            if own.imports(symbol) {
                own.out += ours;
            }
        }
        for (ty, bytes) in NUMBERS {
            let symbol = format!("{PREFIX}items_{ty}");
            if own.imports(&symbol) {
                let text = ITEMS.replace("SYMBOL", &symbol);
                own.out += &text.replace("BYTES", &bytes.to_string());
            }
        }
        if !self.classes.is_empty()
            || own.imports("mir2llvm_py_value")
            || own.imports("mir2llvm_py_store")
        {
            own.out += match abi {
                Abi::Abi3 => DATA,
                Abi::Abi3t => DATA_T,
            };
        }
        if own.imports("mir2llvm_py_type") || own.out.contains("@mir2llvm_py_type(") {
            own.out += match abi {
                Abi::Abi3 => TYPE,
                Abi::Abi3t => TYPE_T,
            };
        }
        if own.imports("mir2llvm_py_class") {
            // What a class says of the size of its instances: of all, or of its data alone, as a negative number.
            let size = match abi {
                Abi::Abi3 => "add i32 %own, 16",
                Abi::Abi3t => "sub i32 0, %own",
            };
            own.out += &CLASS.replace("SIZE", size);
        }
        let known = binding.imports.values();
        let mut unknown =
            known.filter(|it| it.starts_with(PREFIX) && !own.out.contains(&format!("@{it}(")));
        if let Some(it) = unknown.next() {
            return Err(format!("nothing is known as {it}"));
        }
        join(&mut module.text, &own.out, &mut own.host);
        let theirs = binding.imports.values();
        own.host
            .extend(theirs.filter(|it| !it.starts_with(PREFIX)).cloned());
        Ok(Entry {
            export,
            host: own.host,
        })
    }

    fn classes(&self, own: &mut Writer) -> Result<()> {
        let mut table = String::new();
        for (n, it) in self.classes.iter().enumerate() {
            table += &own.class(n, it, self.buffer.as_deref())?;
        }
        let _ = writeln!(
            own.out,
            "@py.classes = private global [{} x %py.class] [\n{table}  %py.class zeroinitializer\n]",
            self.classes.len() + 1
        );
        if self.classes.is_empty() {
            return Ok(());
        }
        let end =
            (self.end.as_deref()).ok_or("nothing drops what the instances of the classes have")?;
        let end = own.symbol(end, &[Want::Python, Want::Room], Want::Nothing)?;
        let end = DEALLOC.replace("END", end);
        own.out += &end;
        Ok(())
    }
}

/// The start of the name of each import that this defines, and CPython has no function for.
pub const PREFIX: &str = "mir2llvm_py_";

const TYPES: &str = "
%py.method = type { ptr, ptr, i32, ptr }
%py.slot = type { i32, ptr }
%py.class = type { ptr, i32, ptr }
%py.exception = type { ptr, ptr }
%py.spec = type { ptr, i32, i32, i32, ptr }
";

/// CPython calls it once nothing else has the instance, whose class each instance of a class like ours keeps.
const DEALLOC: &str = "\
define internal void @py.dealloc(ptr %it) {
  %class = call ptr @mir2llvm_py_type(ptr %it)
  %at = call ptr @py.data(ptr %it, ptr %class)
  call void @END(ptr %at)
  %free = call ptr @PyType_GetSlot(ptr %class, i32 74)
  call void %free(ptr %it)
  call void @Py_DecRef(ptr %class)
  ret void
}
";

const TYPE: &str = "\
define ptr @mir2llvm_py_type(ptr %it) alwaysinline {
  %at = getelementptr i8, ptr %it, i64 8
  %class = load ptr, ptr %at, align 8
  ret ptr %class
}
";
const TYPE_T: &str = "\
define ptr @mir2llvm_py_type(ptr %it) alwaysinline {
  %class = call ptr @Py_TYPE(ptr %it)
  ret ptr %class
}
";

/// Where the value of an instance is: behind its header, whose size the stable ABI fixes where there is a GIL.
const DATA: &str = "\
define internal ptr @py.data(ptr %it, ptr %class) alwaysinline {
  %at = getelementptr i8, ptr %it, i64 16
  ret ptr %at
}
";
/// Without one, only CPython knows. It has to get the class that asked for the room: the instance's own, or its base if that isn't
/// `object`, as each class here is right below that or a class that is.
const DATA_T: &str = "\
define internal ptr @py.data(ptr %it, ptr %class) {
  %base = call ptr @PyType_GetSlot(ptr %class, i32 48)
  %is_own = icmp eq ptr %base, @PyBaseObject_Type
  %of = select i1 %is_own, ptr %class, ptr %base
  %at = call ptr @PyObject_GetTypeData(ptr %it, ptr %of)
  ret ptr %at
}
";

const CLASS: &str = "\
define ptr @mir2llvm_py_class(i64 %n, ptr %base, i64 %size) {
  %spec = alloca %py.spec, align 8
  %of = getelementptr %py.class, ptr @py.classes, i64 %n
  %name = load ptr, ptr %of, align 8
  %flags.at = getelementptr %py.class, ptr %of, i64 0, i32 1
  %flags = load i32, ptr %flags.at, align 8
  %slots.at = getelementptr %py.class, ptr %of, i64 0, i32 2
  %slots = load ptr, ptr %slots.at, align 8
  %own = trunc i64 %size to i32
  %all = SIZE
  %is_first = icmp eq ptr %base, null
  %bytes = select i1 %is_first, i32 %all, i32 0
  %below = select i1 %is_first, ptr @PyBaseObject_Type, ptr %base
  store ptr %name, ptr %spec, align 8
  %a = getelementptr %py.spec, ptr %spec, i64 0, i32 1
  store i32 %bytes, ptr %a, align 8
  %b = getelementptr %py.spec, ptr %spec, i64 0, i32 2
  store i32 0, ptr %b, align 4
  %c = getelementptr %py.spec, ptr %spec, i64 0, i32 3
  store i32 %flags, ptr %c, align 8
  %d = getelementptr %py.spec, ptr %spec, i64 0, i32 4
  store ptr %slots, ptr %d, align 8
  %r = call ptr @PyType_FromSpecWithBases(ptr %spec, ptr %below)
  ret ptr %r
}
";

/// What the crates can import, by its name. Each has the types in `cpython_raw`, and those of the instances in the extension's own
/// crate, as their value is of a type of its own.
const OWN: &[(&str, &str)] = &[
    (
        "mir2llvm_py_known",
        "\
@py.known = private constant [10 x ptr] [ptr @_Py_NoneStruct, ptr @_Py_TrueStruct, ptr @_Py_FalseStruct, ptr @_Py_NotImplementedStruct, ptr @PyExc_TypeError, ptr @PyExc_OverflowError, ptr @PyExc_IndexError, ptr @PyExc_ImportError, ptr @PyExc_RuntimeError, ptr @PyExc_Exception]
define ptr @mir2llvm_py_known(i32 %which) alwaysinline {
  %n = zext i32 %which to i64
  %at = getelementptr [10 x ptr], ptr @py.known, i64 0, i64 %n
  %it = load ptr, ptr %at, align 8
  %is_data = icmp ult i32 %which, 4
  br i1 %is_data, label %own, label %exception
own:
  ret ptr %it
exception:
  %class = load ptr, ptr %it, align 8
  ret ptr %class
}
",
    ),
    (
        "mir2llvm_py_is",
        "\
define zeroext i1 @mir2llvm_py_is(ptr %a, ptr %b) alwaysinline {
  %r = icmp eq ptr %a, %b
  ret i1 %r
}
",
    ),
    (
        "mir2llvm_py_is_main",
        "\
define zeroext i1 @mir2llvm_py_is_main() {
  %it = call ptr @PyInterpreterState_Get()
  %n = call i64 @PyInterpreterState_GetID(ptr %it)
  %r = icmp eq i64 %n, 0
  ret i1 %r
}
",
    ),
    (
        "mir2llvm_py_is_bytes",
        "\
define zeroext i1 @mir2llvm_py_is_bytes(ptr %it) alwaysinline {
  %class = call ptr @mir2llvm_py_type(ptr %it)
  %r = icmp eq ptr %class, @PyBytes_Type
  ret i1 %r
}
",
    ),
    (
        "mir2llvm_py_is_view",
        "\
define zeroext i1 @mir2llvm_py_is_view(ptr %it) alwaysinline {
  %class = call ptr @mir2llvm_py_type(ptr %it)
  %r = icmp eq ptr %class, @PyMemoryView_Type
  ret i1 %r
}
",
    ),
    (
        "mir2llvm_py_is_float",
        "\
define zeroext i1 @mir2llvm_py_is_float(ptr %it) alwaysinline {
  %class = call ptr @mir2llvm_py_type(ptr %it)
  %is = icmp eq ptr %class, @PyFloat_Type
  br i1 %is, label %yes, label %other
yes:
  ret i1 true
other:
  %n = call i32 @PyType_IsSubtype(ptr %class, ptr @PyFloat_Type)
  %r = icmp ne i32 %n, 0
  ret i1 %r
}
",
    ),
    (
        "mir2llvm_py_text",
        "\
define { ptr, i64 } @mir2llvm_py_text(ptr %it) {
  %len = alloca i64, align 8
  store i64 0, ptr %len, align 8
  %at = call ptr @PyUnicode_AsUTF8AndSize(ptr %it, ptr %len)
  %n = load i64, ptr %len, align 8
  %a = insertvalue { ptr, i64 } undef, ptr %at, 0
  %b = insertvalue { ptr, i64 } %a, i64 %n, 1
  ret { ptr, i64 } %b
}
",
    ),
    (
        "mir2llvm_py_method",
        "\
define ptr @mir2llvm_py_method(ptr %class, i64 %n) {
  %of = getelementptr %py.method, ptr @py.attached, i64 %n
  %at = getelementptr %py.method, ptr %of, i64 0, i32 2
  %flags = load i32, ptr %at, align 8
  %static = and i32 %flags, 32
  %is_static = icmp ne i32 %static, 0
  br i1 %is_static, label %alone, label %below
alone:
  %a = call ptr @PyCFunction_NewEx(ptr %of, ptr null, ptr null)
  ret ptr %a
below:
  %b = call ptr @PyDescr_NewMethod(ptr %class, ptr %of)
  ret ptr %b
}
",
    ),
    (
        "mir2llvm_py_exception",
        "\
define ptr @mir2llvm_py_exception(i64 %n, ptr %base) {
  %of = getelementptr %py.exception, ptr @py.exceptions, i64 %n
  %name = load ptr, ptr %of, align 8
  %at = getelementptr %py.exception, ptr %of, i64 0, i32 1
  %docs = load ptr, ptr %at, align 8
  %r = call ptr @PyErr_NewExceptionWithDoc(ptr %name, ptr %docs, ptr %base, ptr null)
  ret ptr %r
}
",
    ),
    // The letter of the numbers in a buffer, or 0 for any other format.
    (
        "mir2llvm_py_format",
        "\
define i32 @mir2llvm_py_format(ptr %buffer) {
  %at = getelementptr i8, ptr %buffer, i64 40
  %format = load ptr, ptr %at, align 8
  %is_none = icmp eq ptr %format, null
  br i1 %is_none, label %bytes, label %some
bytes:
  ret i32 66
some:
  %first = load i8, ptr %format, align 1
  %is_empty = icmp eq i8 %first, 0
  br i1 %is_empty, label %other, label %more
more:
  %after = getelementptr i8, ptr %format, i64 1
  %second = load i8, ptr %after, align 1
  %is_one = icmp eq i8 %second, 0
  %letter = zext i8 %first to i32
  %r = select i1 %is_one, i32 %letter, i32 0
  ret i32 %r
other:
  ret i32 0
}
",
    ),
    // Only an instance of a class here has our own `dealloc`.
    (
        "mir2llvm_py_value",
        "\
define ptr @mir2llvm_py_value(ptr %it) {
  %class = call ptr @mir2llvm_py_type(ptr %it)
  %dealloc = call ptr @PyType_GetSlot(ptr %class, i32 52)
  %is_ours = icmp eq ptr %dealloc, @py.dealloc
  br i1 %is_ours, label %ours, label %other
ours:
  %at = call ptr @py.data(ptr %it, ptr %class)
  ret ptr %at
other:
  ret ptr null
}
",
    ),
    (
        "mir2llvm_py_store",
        "\
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
define ptr @mir2llvm_py_store(ptr %class, ptr %value, i64 %size) {
  %it = call ptr @PyType_GenericAlloc(ptr %class, i64 0)
  %failed = icmp eq ptr %it, null
  br i1 %failed, label %none, label %made
made:
  %at = call ptr @py.data(ptr %it, ptr %class)
  call void @llvm.memcpy.p0.p0.i64(ptr %at, ptr %value, i64 %size, i1 false)
  ret ptr %it
none:
  ret ptr null
}
",
    ),
];

/// The numbers that a buffer can have, and the size of each.
const NUMBERS: [(&str, u64); 12] = [
    ("u8", 1),
    ("u16", 2),
    ("u32", 4),
    ("u64", 8),
    ("i8", 1),
    ("i16", 2),
    ("i32", 4),
    ("i64", 8),
    ("usize", 8),
    ("isize", 8),
    ("f32", 4),
    ("f64", 8),
];

/// All numbers of a buffer, or none if their address isn't aligned. Of no numbers there is always a slice, whose address isn't null.
const ITEMS: &str = "\
define { ptr, i64 } @SYMBOL(ptr %buffer) {
  %buf = load ptr, ptr %buffer, align 8
  %at = getelementptr i8, ptr %buffer, i64 16
  %bytes = load i64, ptr %at, align 8
  %n = udiv i64 %bytes, BYTES
  %is_empty = icmp eq i64 %n, 0
  %number = ptrtoint ptr %buf to i64
  %left = urem i64 %number, BYTES
  %is_aligned = icmp eq i64 %left, 0
  %some = select i1 %is_aligned, ptr %buf, ptr null
  %start = select i1 %is_empty, ptr inttoptr (i64 BYTES to ptr), ptr %some
  %a = insertvalue { ptr, i64 } undef, ptr %start, 0
  %b = insertvalue { ptr, i64 } %a, i64 %n, 1
  ret { ptr, i64 } %b
}
";

/// CPython's own that the functions above call, as LLVM declares each.
const HOST: &[(&str, &str)] = &[
    ("PyBaseObject_Type", "external global ptr"),
    ("PyBytes_Type", "external global ptr"),
    ("PyCFunction_NewEx", "ptr (ptr, ptr, ptr)"),
    ("PyDescr_NewMethod", "ptr (ptr, ptr)"),
    ("PyErr_NewExceptionWithDoc", "ptr (ptr, ptr, ptr, ptr)"),
    ("PyExc_Exception", "external global ptr"),
    ("PyExc_ImportError", "external global ptr"),
    ("PyExc_IndexError", "external global ptr"),
    ("PyExc_OverflowError", "external global ptr"),
    ("PyExc_RuntimeError", "external global ptr"),
    ("PyExc_TypeError", "external global ptr"),
    ("PyFloat_Type", "external global ptr"),
    ("PyInterpreterState_Get", "ptr ()"),
    ("PyInterpreterState_GetID", "i64 (ptr)"),
    ("PyMemoryView_Type", "external global ptr"),
    ("PyObject_GetTypeData", "ptr (ptr, ptr)"),
    ("PyTuple_Size", "i64 (ptr)"),
    ("PyType_FromSpecWithBases", "ptr (ptr, ptr)"),
    ("PyType_GenericAlloc", "ptr (ptr, i64)"),
    ("PyType_GetSlot", "ptr (ptr, i32)"),
    ("PyType_IsSubtype", "i32 (ptr, ptr)"),
    ("PyUnicode_AsUTF8AndSize", "ptr (ptr, ptr)"),
    ("Py_DecRef", "void (ptr)"),
    ("Py_TYPE", "ptr (ptr)"),
    ("_Py_FalseStruct", "external global ptr"),
    ("_Py_NoneStruct", "external global ptr"),
    ("_Py_NotImplementedStruct", "external global ptr"),
    ("_Py_TrueStruct", "external global ptr"),
];

/// Adds the text to the module, which may have declared what that defines, or what it only calls.
fn join(module: &mut String, own: &str, host: &mut BTreeSet<String>) {
    let is_ours =
        |line: &&str| line.starts_with("declare ") && line.contains(&format!("@{PREFIX}"));
    let kept: Vec<&str> = module.lines().filter(|it| !is_ours(it)).collect();
    let mut all = kept.join("\n") + "\n";
    let is_there = |all: &str, name: &str| {
        let mut lines = all.lines().filter(|it| it.starts_with("declare "));
        lines.any(|it| it.contains(&format!("@{name}(")))
    };
    for (name, ty) in HOST {
        let used = own.match_indices(&format!("@{name}")).any(|(at, it)| {
            let next = own.as_bytes().get(at + it.len());
            !next.is_some_and(|it| it.is_ascii_alphanumeric() || *it == b'_')
        });
        if !used {
            continue;
        }
        host.insert(name.to_string());
        if is_there(&all, name) {
            continue;
        }
        let _ = match ty.split_once(" (") {
            Some((result, takes)) => writeln!(all, "declare {result} @{name}({takes}"),
            None => writeln!(all, "@{name} = {ty}"),
        };
    }
    all += own;
    *module = all;
}

#[cfg(test)]
mod test;
