//! Exports for JavaScript, from a module for wasm32: what each takes and gives, and where the parts of each value lie in its memory.
//!
//! Nothing copies a value to look into it. `web.mjs` reads and writes the module's memory by what [`Description`] says, and calls the
//! module only for the exports, for its allocator and for what drops a value.
//!
//! An export takes a number or a `bool` as it is, and a slice of numbers or a `str` that the caller lends as its address and length.
//! It takes any other value by its address. That is a reference's own, or one that only this call uses from then on. The result comes
//! back as it is if it is a number or a `bool`, and else goes to the address that comes before all others.
//!
//! Only tests check this. Rattle's proof ends at the MIR, and holds for 64 bits.

mod package;
mod simd128;
mod source;
#[cfg(test)]
mod test;
mod typescript;

use crate::abi;
use crate::code::{Scalar, U32};
use crate::emit::Emitter;
use crate::tools::Image;
use crate::value;
use crate::{Module, Options, Request, Target, Wasm32Options};
use rattle_ir::interface::Shape;
use rattle_ir::layout::Width;
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Format;
use rattle_ir::types::{Id, Result, Type, Types};
use rattle_lower::export::{
    self, ExportId, ExportSchema, ExportedField, ExportedTypeId, Structure,
};
use rattle_lower::library::{Avx2, LibraryModules, Module as LibraryModule};
use rattle_lower::mono::{self, Item, MonoSignature, RuntimeHook};
use rattle_lower::safe::{self, Boundary};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub use package::{Level, Package as Built, TOOLS, linker};
pub use simd128::{Simd128Bug, simd128_bug};
pub use source::Source;

fn refuse_non_exhaustive_value(path: &str, shape: &Shape, is_exposed: bool) -> Result<()> {
    if shape.is_non_exhaustive && is_exposed {
        Err(format!(
            "web bindings cannot preserve #[non_exhaustive] on {path}"
        ))
    } else {
        Ok(())
    }
}

/// The C that a module for wasm32 is linked with.
pub const RUNTIME: &str = include_str!("wasm32.c");

/// A module, and what its exports are.
#[derive(Debug)]
pub struct Web {
    pub module: Module,
    pub description: Description,
}

/// What `web.mjs` knows of a module.
#[derive(Debug, Default, Serialize)]
pub struct Description {
    pub functions: Vec<Function>,
    pub types: Vec<Is>,
    /// Where the parts of each type are.
    pub layouts: Vec<Layout>,
    pub memories: Vec<Memory>,
    /// Those of which JavaScript makes none: they have an invariant or a private field.
    pub opaque: Vec<usize>,
    /// Those that JavaScript doesn't take apart: they have a private field, or a `Drop` of their own.
    pub private: Vec<usize>,
    pub copy: Vec<usize>,
    pub borrowed: Vec<usize>,
    /// The slices that are a `&mut`.
    pub writable: Vec<usize>,
    /// Whether an arena can end: whether no static may keep the address of what was allocated in one.
    pub arena: bool,
    /// What only the declarations need, by the number of the type.
    #[serde(skip)]
    pub names: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Function {
    /// Its name in `mir/calls.txt`.
    pub call: String,
    /// The path that callers have, which is that of the crate that re-exports it.
    pub export: String,
    /// The path in MIR.
    #[serde(skip)]
    pub path: String,
    pub parameters: Vec<Parameter>,
    pub result: usize,
}

#[derive(Debug, Serialize)]
pub struct Parameter {
    pub of: usize,
    /// The number of the memory that a slice of the caller's is, if it goes as its address and length.
    pub lent: Option<usize>,
    /// Whether it is a `&mut`.
    pub is_changed: bool,
    /// Whether this is a nullable handle reference (`Option<&T>` or `Option<&mut T>`).
    pub optional: bool,
}

/// Elements that a slice, a list or a reference leads to.
#[derive(Debug, PartialEq, Serialize)]
pub struct Memory {
    pub of: usize,
    /// The bytes from one element to the next, if it has any. A slice of
    /// `usize` or `isize` has four bytes per element on wasm32, even though
    /// its MIR integer is 64 bits.
    pub linear: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct List {
    pub memory: usize,
}

/// A fixed-size array of numbers.
#[derive(Debug, Serialize)]
pub struct Array {
    pub of: usize,
    pub len: u64,
}

#[derive(Debug, Serialize)]
pub struct Variant {
    pub name: String,
    pub members: Vec<Member>,
    /// What tells it apart, with a sign, or `None` if nothing or any other number does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct Member {
    /// `None` if it has a number.
    pub name: Option<String>,
    pub of: usize,
    /// Its offset.
    pub at: u64,
}

/// The kinds that [`snek_ts`] and the native bindings have too.
#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Is {
    Unit,
    Boolean,
    /// How many bits it has, and whether it has a sign. An `usize` has 64 here, as in its MIR.
    Integer(u32, bool),
    Single,
    Double,
    #[serde(rename = "maybe_single")]
    MaybeSingle,
    #[serde(rename = "maybe_double")]
    MaybeDouble,
    Text(List),
    String(List),
    Slice(List),
    Vec(List),
    /// A typed array of JavaScript's, which is a copy.
    Array(Array),
    Reference(usize),
    /// A tuple is a struct whose fields have no names.
    Struct(Variant),
    Enum(Vec<Variant>),
    /// Only its crate looks into it, so its fields may be of any type.
    Hidden,
}

/// Where a type's parts are, which has its number.
#[derive(Debug, Default, Serialize)]
pub struct Layout {
    pub size: u64,
    pub align: u64,
    /// It is an `usize` or an `isize`, and so has 32 bits in memory and in a
    /// call on wasm32. Slices use four bytes per element for these types.
    #[serde(skip_serializing_if = "is_false")]
    pub word: bool,
    /// The offsets of a list's address, capacity and length, or of a slice's address and length.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub list: Vec<u64>,
    /// The offset and the size of an enum's tag, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<(u64, u64)>,
    /// The variant of any number that is no variant's tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untagged: Option<usize>,
    /// Whether somebody has to drop one.
    #[serde(skip_serializing_if = "is_false")]
    pub owns: bool,
    /// The export that does that for a type with a `Drop`, given its address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<String>,
}

fn is_false(it: &bool) -> bool {
    !*it
}

/// The name of a type. A list to write to has another one than a list to read, as its handle does more.
fn name_of(surface: &Surface) -> String {
    match surface {
        Surface::Named { path, .. } => path.clone(),
        Surface::Reference { target, .. } => format!("&{}", name_of(target)),
        Surface::Slice {
            element,
            is_mut: true,
            ..
        } => format!("[mut {}]", name_of(element)),
        Surface::Slice { element, .. } => format!("[{}]", name_of(element)),
        Surface::Str { .. } => "str".into(),
        // One of these may be NaN, so a list of them is another type than a list of the float.
        Surface::MaybeNan(it) => format!("MaybeNan<{}>", it.rust()),
        Surface::Array { element, len } => format!("[{}; {len}]", name_of(element)),
        Surface::Vec(it) => format!("Vec<{}>", name_of(it)),
        Surface::Option(it) => format!("Option<{}>", name_of(it)),
        Surface::Result(ok, err) => format!("Result<{}, {}>", name_of(ok), name_of(err)),
        Surface::Tuple(all) => {
            let all: Vec<String> = all.iter().map(name_of).collect();
            format!("({})", all.join(", "))
        }
        it => it.rust(),
    }
}

fn is_borrowed(surface: &Surface) -> bool {
    match surface {
        Surface::Named { lifetimes, .. } => !lifetimes.is_empty(),
        Surface::Reference { .. } | Surface::Str { .. } | Surface::Slice { .. } => true,
        _ => surface.parts().into_iter().any(is_borrowed),
    }
}

/// Whether it is a number or a `bool`, which JavaScript has itself.
fn is_plain(surface: &Surface) -> bool {
    matches!(surface, Surface::Scalar(name) if name != "char")
        || matches!(surface, Surface::Float(_) | Surface::MaybeNan(_))
}

/// Whether it is a slice of numbers or a `str`, which a caller lends by its address and length. `usize` and `isize` use their wasm32
/// layout here, so their regions have four bytes per element just like the module's memory.
fn is_lent(surface: &Surface) -> bool {
    match surface {
        Surface::Str { .. } => true,
        Surface::Slice { element, .. } => {
            is_plain(element) && !matches!(&**element, Surface::Scalar(name) if name == "bool")
        }
        _ => false,
    }
}

/// Refuses a parameter whose value could keep the address of another argument, which `web.mjs` wouldn't know of, and one that no
/// value of JavaScript's is.
fn check_parameter(surface: &Surface) -> Result<()> {
    let is_supported = match surface {
        Surface::Option(inner) => match &**inner {
            Surface::Reference { target, .. } => {
                !is_borrowed(target)
                    && !is_plain(target)
                    && matches!(
                        **target,
                        Surface::Named { .. } | Surface::Vec(_) | Surface::String
                    )
            }
            _ => {
                check_parameter(inner)?;
                !surface.has_reference()
            }
        },
        Surface::Reference { target, is_mut, .. } => {
            // A number of JavaScript's never changes, and `Option` crosses by value.
            !is_borrowed(target)
                && !(*is_mut && is_plain(target))
                && !matches!(**target, Surface::Option(_))
        }
        Surface::Slice {
            element, is_mut, ..
        } => is_lent(surface) || !is_mut && matches!(**element, Surface::Named { .. }),
        Surface::Str { .. } => true,
        Surface::Vec(element) => !is_borrowed(element),
        _ => {
            for part in surface.parts() {
                check_parameter(part)?;
            }
            !surface.has_reference()
        }
    };
    match is_supported {
        true => Ok(()),
        false => Err(format!("no web binding for `{}`", surface.rust())),
    }
}

/// Whether it is a list whose elements borrow.
fn has_borrowed_list(surface: &Surface) -> bool {
    match surface {
        Surface::Vec(element) | Surface::Slice { element, .. } => {
            is_borrowed(element) || has_borrowed_list(element)
        }
        _ => surface.parts().into_iter().any(has_borrowed_list),
    }
}

fn check_result(surface: &Surface) -> Result<()> {
    if has_borrowed_list(surface) {
        return Err("no web binding for a returned container of borrowed slices".into());
    }
    match surface.has_reference() {
        true => Err("no web binding for a returned reference".into()),
        false => Ok(()),
    }
}

/// Refuses an export that a caller could break, as one of JavaScript's proves nothing.
fn check_export(exports: &ExportSchema, id: ExportId) -> Result<()> {
    exports.check_safe(id)?;
    let own = exports.function(id);
    for it in &own.parameters {
        check_parameter(it.written.as_ref().map_err(Clone::clone)?)?;
    }
    let result = own.result.written.as_ref().map_err(Clone::clone)?;
    check_result(result)?;
    // The address of a number is of memory that is gone after the call.
    let is_number =
        |it: &Surface| matches!(it, Surface::Reference { target, .. } if is_plain(target));
    let parameters = own
        .parameters
        .iter()
        .filter_map(|it| it.written.as_ref().ok());
    if is_borrowed(result) && parameters.clone().any(is_number) {
        return Err("no web binding for a result that may borrow a number".into());
    }
    Ok(())
}

/// Translates the exports of a program, and all that they call, for JavaScript.
pub fn translate(source: &Source, options: &Wasm32Options) -> Result<Web> {
    emit(source, options, &[])
}

/// What JavaScript gets of the exports of a program, by the names in its declarations. It needs none of LLVM's tools.
pub fn declared(source: &Source) -> Result<BTreeMap<String, String>> {
    let web = translate(source, &Wasm32Options::default())?;
    let (_, bindings) = typescript::generate(&web.description)?;
    Ok(bindings.declared())
}

/// Include ordinary export shells in the same unit for translation validation.
/// Only the requested JavaScript exports contribute to the description.
pub fn emit(source: &Source, options: &Wasm32Options, plain: &[String]) -> Result<Web> {
    let program = &source.package.program;
    let interface = &source.package.interface;
    let modules = LibraryModules::Root(LibraryModule {
        of: interface.name.clone(),
        exports: source.exports.clone(),
        avx2: Avx2::Off,
        avx2_roots: Vec::new(),
        zeroed: Vec::new(),
        no_boundary_alloc: false,
        has_all_exports: true,
    });
    let stand_ins = BTreeMap::new();
    let names = BTreeMap::new();
    let mut types = Types::new(program);
    if !types.has_own_heap() {
        return Err("no translation for a program with an allocator of its own".into());
    }
    let request = Request {
        exports: &source.exports,
        interface: Some(interface),
        ..Request::default()
    };
    let options = Options::from(options);
    crate::check(program.into(), &request, &options, None)?;

    let own = export::Module {
        name: None,
        of: &interface.name,
        interface,
    };
    let mut exports = ExportSchema::new(vec![own], None, &[]);
    exports.aliases = source.aliases.clone();
    let boundary = Boundary {
        interface,
        modules: &modules,
        stand_ins: &stand_ins,
        names: &names,
    };
    let mut entries = safe::prepare_web(boundary, &mut types, &mut exports)?;
    entries.extend(plain.iter().map(|it| (it.clone(), vec![])));
    let mut ids = Vec::new();
    for path in &source.exports {
        let id = exports
            .functions()
            .find_map(|(id, it)| (it.path == *path).then_some(id))
            .ok_or_else(|| format!("can't export {path}: safe preparation omitted it"))?;
        check_export(&exports, id).map_err(|error| format!("can't export {path}: {error}"))?;
        ids.push(id);
    }
    let lowered = mono::lower(
        types,
        exports,
        &mono::Request {
            entries: &entries,
            hooks: &[RuntimeHook::HasKept],
            model_only: &source.model_only,
            ..mono::Request::default()
        },
    )
    .finalize()?;

    let unit = &lowered;
    let mut emitter = Emitter::new(unit, &request, &options, Image::Library);
    let mut describer = Describer {
        known: HashMap::new(),
        numbers: HashMap::new(),
        drops: Vec::new(),
        description: Description::default(),
    };
    let mut shells = String::new();
    for (id, path) in ids.into_iter().zip(&source.exports) {
        let within = |error: String| format!("can't export {path}: {error}");
        let function = describer.function(&emitter, id).map_err(within)?;
        shells += &shell(&mut emitter, &function).map_err(within)?;
        describer.description.functions.push(function);
    }
    for (number, path) in describer.drops.iter().enumerate() {
        shells += &drop_shell(&mut emitter, number, path)?;
    }
    if !plain.is_empty() {
        shells += &emitter.exports(&Request {
            exports: plain,
            ..request
        })?;
    }
    let mut description = describer.description;

    let module = emitter.whole(&shells)?;
    description.arena = true;
    for &it in &unit.program.items {
        description.arena &= match it {
            Item::Static(id) => !emitter.has_cell(unit.program[id].ty.clone()?)?,
            Item::ThreadLocal(_) => false,
            Item::Function(_) | Item::Dispatch(_) => true,
        };
    }
    Ok(Web {
        module,
        description,
    })
}

fn quoted(name: &str) -> String {
    crate::debug::quoted(name)
}

/// The function that JavaScript calls, which passes on what it gets.
fn shell(emitter: &mut Emitter, function: &Function) -> Result<String> {
    let path = &function.path;
    let id = emitter.unit.program.function(path, &[])?;
    let MonoSignature { parameters, result } = emitter.unit.program[id].signature.clone()?;
    if parameters.len() != function.parameters.len() {
        return Err("its MIR has other parameters".into());
    }
    let inner = emitter.function(id);
    let symbol = quoted(&format!("web {path}"));
    let mut code = emitter.code(&symbol, path, None);
    let (mut own, mut arguments) = (Vec::new(), Vec::new());
    let signature = emitter.signature(&parameters, result)?;
    let plain = by_value(emitter, result);
    if plain.is_none() && *emitter.types.get(result) != Type::Unit {
        own.push("ptr %result".to_string());
        if signature.is_result_in_memory {
            arguments.push("ptr %result".to_string());
        }
    }
    for (index, (&ty, described)) in parameters.iter().zip(&function.parameters).enumerate() {
        let form = emitter.form(ty)?;
        if let Some((text, extension)) = by_value(emitter, ty) {
            own.push(format!("{text} {extension}%a{index}"));
            arguments.push(format!("{text} %a{index}"));
        } else if described.lent.is_some() {
            if form.registers() != Some(vec!["ptr".into(), U32.text()]) {
                return Err("a slice has other registers".into());
            }
            for (ty, name) in [("ptr", "at"), ("i32", "len")] {
                own.push(format!("{ty} %a{index}.{name}"));
                arguments.push(format!("{ty} %a{index}.{name}"));
            }
        } else if described.optional {
            let layout = emitter.layout(ty)?;
            if layout.size != 4
                || layout.align != 4
                || layout.tag != (0, 4)
                || layout.tags != [Some(0), None]
                || layout.untagged != Some(1)
                || layout.offsets != [vec![], vec![0]]
                || form.registers() != Some(vec!["ptr".into()])
            {
                return Err("optional handle has other wasm32 niche layout or registers".into());
            }
            own.push(format!("ptr %a{index}"));
            arguments.push(format!("ptr %a{index}"));
        } else {
            own.push(format!("ptr %a{index}"));
            // The call has the memory of a value for itself, so it needs no copy of a large one.
            arguments.extend(value::passed(&mut code, &form, &format!("%a{index}")));
        }
    }
    let call = format!(
        "call fastcc {} {inner}({})",
        signature.result,
        arguments.join(", ")
    );
    let declared = match (&plain, signature.result.as_str()) {
        (_, "void") => {
            code.line(format_args!("{call}"));
            code.line(format_args!("ret void"));
            "void".to_string()
        }
        (Some((text, extension)), _) => {
            let value = code.value(format_args!("{call}"));
            code.line(format_args!("ret {text} {value}"));
            format!("{extension}{text}")
        }
        (None, whole) => {
            let value = code.value(format_args!("{call}"));
            let form = emitter.form(result)?;
            let count = form.registers().map_or(0, |it| it.len());
            let registers = value::split(&mut code, whole, count, value);
            value::put(&mut code, &form, &registers, "%result");
            code.line(format_args!("ret void"));
            "void".to_string()
        }
    };
    let head = format!(
        "\ndefine {declared} @{symbol}({}) #0 \"wasm-export-name\"={}",
        own.join(", "),
        quoted(&function.export)
    );
    Ok(emitter.defined(&head, code))
}

/// What drops the value at an address. The memory itself stays the caller's.
fn drop_shell(emitter: &mut Emitter, number: usize, path: &str) -> Result<String> {
    let id = emitter.unit.program.function(path, &[])?;
    let MonoSignature { parameters, result } = emitter.unit.program[id].signature.clone()?;
    let signature = emitter.signature(&parameters, result)?;
    if signature.parameters != ["ptr"] || signature.result != "void" {
        return Err(format!("{path} takes more than an address"));
    }
    let inner = emitter.function(id);
    let symbol = quoted(&format!("drop {path}"));
    let mut code = emitter.code(&symbol, path, None);
    code.line(format_args!("call fastcc void {inner}(ptr %value)"));
    code.line(format_args!("ret void"));
    let name = quoted(&drop_name(number));
    let head = format!("\ndefine void @{symbol}(ptr %value) #0 \"wasm-export-name\"={name}");
    Ok(emitter.defined(&head, code))
}

/// Whether one of JavaScript's typed arrays has these as its elements: a number of up to 64 bits, whose width isn't the target's.
fn is_element(emitter: &Emitter, id: ExportedTypeId) -> Result<bool> {
    let own = emitter.unit.exports.ty(id);
    let is_word = matches!(emitter.types.get(own.ty), Type::Usize | Type::Isize);
    Ok(match own.structure.clone()? {
        Structure::Integer { bits, .. } => bits <= 64 && !is_word,
        Structure::Float(_) | Structure::MaybeNan(_) => true,
        _ => false,
    })
}

fn drop_name(number: usize) -> String {
    format!("drop {number}")
}

fn visibility(shape: &Shape) -> (bool, bool) {
    let has_private = shape.has_private();
    let has_ghosts = {
        let mut all = shape.variants.iter().flatten();
        shape.has_owns || !shape.ghosts.is_empty() || all.any(|variant| !variant.ghosts.is_empty())
    };
    let opaque = has_private || has_ghosts;
    let own_drop = shape.drop.is_some() && !shape.derives.iter().any(|it| it == "Drop");
    (opaque, has_private || own_drop)
}

/// The register of a number, a `bool` or a reference, and how it is extended, with a space after that.
fn by_value(emitter: &Emitter, ty: Id) -> Option<(String, String)> {
    let is_plain = !matches!(emitter.types.get(ty), Type::Simd(..));
    let scalar: Scalar = emitter
        .scalar_of(ty)
        .filter(|it| is_plain && it.bits() <= 64)?;
    let extension = match abi::extension(Target::Wasm32, scalar.kind) {
        "" => String::new(),
        it => format!("{it} "),
    };
    Some((scalar.text(), extension))
}

/// Gives each type that the exports have a number.
struct Describer {
    /// By the schema's own number, of which there may be several for one type, as each lifetime has a name.
    known: HashMap<ExportedTypeId, usize>,
    numbers: HashMap<(String, Id), usize>,
    /// The functions that drop something, by the number of the export for it.
    drops: Vec<String>,
    description: Description,
}

impl Describer {
    fn function(&mut self, emitter: &Emitter, id: ExportId) -> Result<Function> {
        let own = emitter.unit.exports.function(id);
        let mut parameters = Vec::new();
        for it in &own.parameters {
            let written = it.written.as_ref().map_err(Clone::clone)?;
            let optional = matches!(written, Surface::Option(inner) if matches!(&**inner, Surface::Reference { .. }));
            let (of, is_changed) = if optional {
                let described = emitter.unit.exports.ty(it.described.clone()?);
                let Structure::Enum(variants) = described.structure.clone()? else {
                    return Err(export::differs(written));
                };
                let some = variants
                    .iter()
                    .find(|it| it.name == "Some")
                    .filter(|it| it.fields.len() == 1 && it.fields[0].name.is_none())
                    .ok_or_else(|| export::differs(written))?;
                let reference = emitter.unit.exports.ty(some.fields[0].of);
                if !matches!(reference.structure.clone()?, Structure::Reference(_)) {
                    return Err(export::differs(written));
                }
                let is_changed = matches!(written, Surface::Option(inner) if matches!(&**inner, Surface::Reference { is_mut: true, .. }));
                (self.number(emitter, some.fields[0].of)?, is_changed)
            } else {
                (
                    self.number(emitter, it.described.clone()?)?,
                    matches!(
                        written,
                        Surface::Reference { is_mut: true, .. }
                            | Surface::Slice { is_mut: true, .. }
                    ),
                )
            };
            let lent = match (is_lent(written), &self.description.types[of]) {
                (true, Is::Text(list) | Is::Slice(list)) => Some(list.memory),
                (true, _) => return Err(export::differs(written)),
                (false, _) => None,
            };
            parameters.push(Parameter {
                of,
                lent,
                is_changed,
                optional,
            });
        }
        let mut parts = own.path.rsplit("::");
        let last = parts.next().unwrap_or(&own.path);
        let owner = parts.next().and_then(|it| it.strip_prefix("impl-"));
        Ok(Function {
            call: owner.map_or(last.into(), |owner| format!("{owner}::{last}")),
            export: emitter.unit.exports.aliases.apply(&own.path),
            path: own.path.clone(),
            parameters,
            result: self.number(emitter, own.result.described.clone()?)?,
        })
    }

    fn number(&mut self, emitter: &Emitter, id: ExportedTypeId) -> Result<usize> {
        if let Some(&it) = self.known.get(&id) {
            return Ok(it);
        }
        let own = emitter.unit.exports.ty(id);
        let key = (name_of(&own.written), own.ty);
        if let Some(&it) = self.numbers.get(&key) {
            self.known.insert(id, it);
            return Ok(it);
        }
        let number = self.description.types.len();
        let name = emitter.unit.exports.aliases.apply(&key.0);
        self.description.names.push(name);
        self.known.insert(id, number);
        self.numbers.insert(key, number);
        self.description.types.push(Is::Hidden);
        self.description.layouts.push(Layout::default());
        self.mark(emitter, id, number);

        let structure = own.structure.clone()?;
        let own_layout = emitter.layout(own.ty)?;
        let mut layout = Layout {
            size: own_layout.size,
            align: own_layout.align,
            word: matches!(emitter.types.get(own.ty), Type::Usize | Type::Isize),
            ..Layout::default()
        };
        if own_layout.size > 0 && own_layout.tags.iter().any(Option::is_some) {
            layout.tag = Some(own_layout.tag);
            layout.untagged = own_layout.untagged;
        }
        let is = match structure {
            Structure::Unit => Is::Unit,
            Structure::Boolean => Is::Boolean,
            Structure::Integer { bits, is_signed } => Is::Integer(bits, is_signed),
            Structure::Float(Format::F32) => Is::Single,
            Structure::Float(Format::F64) => Is::Double,
            Structure::MaybeNan(Format::F32) => Is::MaybeSingle,
            Structure::MaybeNan(Format::F64) => Is::MaybeDouble,
            Structure::Hidden => Is::Hidden,
            Structure::Struct(_) if own.shape.is_some_and(Shape::has_private) => Is::Hidden,
            Structure::Array(it, len) if is_element(emitter, it)? => Is::Array(Array {
                of: self.number(emitter, it)?,
                len,
            }),
            Structure::Character | Structure::NonZero { .. } | Structure::Array(..) => {
                return Err(format!("no web binding for `{}`", own.written.rust()));
            }
            Structure::Text | Structure::String => {
                let byte = emitter.types.known.u8;
                let of = self.plain(emitter, "u8", byte, Is::Integer(8, false))?;
                let list = List {
                    memory: self.memory(emitter, of, byte)?,
                };
                match structure {
                    Structure::String => Is::String(list),
                    _ => Is::Text(list),
                }
            }
            Structure::Slice(it) | Structure::Vec(it) => {
                let of = self.number(emitter, it)?;
                let list = List {
                    memory: self.memory(emitter, of, emitter.unit.exports.ty(it).ty)?,
                };
                match own.written {
                    Surface::Vec(_) => Is::Vec(list),
                    _ => Is::Slice(list),
                }
            }
            Structure::Reference(it) => {
                let of = self.number(emitter, it)?;
                Is::Reference(self.memory(emitter, of, emitter.unit.exports.ty(it).ty)?)
            }
            Structure::Struct(fields) => {
                Is::Struct(self.variant(emitter, own.ty, 0, String::new(), &fields)?)
            }
            Structure::Enum(variants) => {
                let mut all = Vec::new();
                for (at, it) in variants.iter().enumerate() {
                    all.push(self.variant(emitter, own.ty, at, it.name.clone(), &it.fields)?);
                }
                Is::Enum(all)
            }
        };
        if let Some(shape) = own.shape {
            let path = emitter
                .unit
                .exports
                .named_type(own.ty)
                .map(|it| it.path.clone())
                .unwrap_or_else(|_| own.written.rust());
            refuse_non_exhaustive_value(
                &path,
                shape,
                matches!(is, Is::Struct(_) | Is::Enum(_))
                    && !self.description.private.contains(&number),
            )?;
        }
        layout.list = match is {
            Is::Vec(_) | Is::String(_) => words(emitter, own.ty, 3)?,
            Is::Slice(_) | Is::Text(_) => words(emitter, own.ty, 2)?,
            _ => Vec::new(),
        };
        if let Some(path) = own.shape.and_then(|it| it.drop.as_ref()) {
            let known = self.drops.iter().position(|it| it == path);
            let number = known.unwrap_or_else(|| {
                self.drops.push(path.clone());
                self.drops.len() - 1
            });
            layout.drop = Some(drop_name(number));
        }
        let owns = |it: &Member| self.description.layouts[it.of].owns;
        layout.owns = match &is {
            _ if own.shape.is_some() => layout.drop.is_some(),
            Is::Vec(_) | Is::String(_) => true,
            Is::Struct(it) => it.members.iter().any(owns),
            Is::Enum(all) => all.iter().flat_map(|it| &it.members).any(owns),
            _ => false,
        };
        self.description.types[number] = is;
        self.description.layouts[number] = layout;
        Ok(number)
    }

    /// The number of a type that no signature may have by itself.
    fn plain(&mut self, emitter: &Emitter, name: &str, ty: Id, is: Is) -> Result<usize> {
        let key = (name.to_string(), ty);
        if let Some(&it) = self.numbers.get(&key) {
            return Ok(it);
        }
        let number = self.description.types.len();
        let layout = emitter.layout(ty)?;
        self.numbers.insert(key, number);
        self.description.names.push(name.into());
        self.description.types.push(is);
        self.description.layouts.push(Layout {
            size: layout.size,
            align: layout.align,
            ..Layout::default()
        });
        Ok(number)
    }

    /// Says what a caller may do with a type.
    fn mark(&mut self, emitter: &Emitter, id: ExportedTypeId, number: usize) {
        let own = emitter.unit.exports.ty(id);
        let to = &mut self.description;
        if matches!(&own.written, Surface::Named { .. }) {
            // Nothing says what one is that no interface has, so nobody may look into it or make one.
            let named = emitter.unit.exports.named_type(own.ty).ok();
            let (is_opaque, is_private) = named.map_or((true, true), |it| visibility(it.shape));
            if is_opaque {
                to.opaque.push(number);
            }
            // Its crate's own `drop` may do more than to drop each field.
            if is_private {
                to.private.push(number);
            }
            if named.is_some_and(|it| it.is_copy) {
                to.copy.push(number);
            }
        }
        if let Surface::Slice { is_mut: true, .. } = &own.written {
            to.writable.push(number);
        }
        if is_borrowed(&own.written) {
            to.borrowed.push(number);
        }
    }

    fn memory(&mut self, emitter: &Emitter, of: usize, ty: Id) -> Result<usize> {
        let size = emitter.layout(ty)?.size;
        let own = Memory {
            of,
            linear: (size > 0).then_some(size),
        };
        let all = &mut self.description.memories;
        Ok(all.iter().position(|it| *it == own).unwrap_or_else(|| {
            all.push(own);
            all.len() - 1
        }))
    }

    fn variant(
        &mut self,
        emitter: &Emitter,
        ty: Id,
        at: usize,
        name: String,
        fields: &[ExportedField],
    ) -> Result<Variant> {
        let layout = emitter.layout(ty)?;
        let offsets = layout.offsets.get(at);
        let offsets = offsets.filter(|it| it.len() == fields.len());
        let offsets = offsets.ok_or("its MIR has other fields")?;
        let mut members = Vec::new();
        for (field, &at) in fields.iter().zip(offsets) {
            members.push(Member {
                name: field.name.clone(),
                of: self.number(emitter, field.of)?,
                at,
            });
        }
        let tag = layout.tags.get(at).copied().flatten();
        // JavaScript reads one as a number with a sign, as most of those in a niche are the last ones that fit.
        let unused = 128 - 8 * layout.tag.1.min(16) as u32;
        let tag = tag.map(|it| {
            let it = (it << unused) as i128 >> unused;
            match it.unsigned_abs() < 1 << 53 && layout.tag.1 <= 8 {
                true => Ok(it as i64),
                false => Err(format!("no web binding for a tag of {it}")),
            }
        });
        Ok(Variant {
            name,
            members,
            tag: tag.transpose()?,
        })
    }
}

/// The offsets of an address and the words after it, which are all that a list or a slice has.
fn words(emitter: &Emitter, ty: Id, count: usize) -> Result<Vec<u64>> {
    let mut found = Vec::new();
    let mut open = vec![(ty, 0)];
    while let Some((ty, at)) = open.pop() {
        let layout = emitter.layout(ty)?;
        match emitter.types.get(ty) {
            _ if layout.size == 0 => {}
            Type::NonNull if found.is_empty() => found.push(at),
            Type::Usize if !found.is_empty() => found.push(at),
            Type::Named(..) if emitter.is_struct(ty)? => {
                let fields = emitter.types.variants(ty)?[0]
                    .iter()
                    .zip(&layout.offsets[0]);
                let fields: Vec<_> = fields.map(|(&ty, offset)| (ty, at + offset)).collect();
                open.extend(fields.into_iter().rev());
            }
            _ => break,
        }
    }
    let word = Width::Bits32.bytes();
    let is_whole = emitter.layout(ty)?.size == count as u64 * word;
    match found.len() == count && is_whole {
        true => Ok(found),
        false => Err(format!(
            "{} isn't an address and {} words",
            emitter.types.name(ty),
            count - 1
        )),
    }
}
