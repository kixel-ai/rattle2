//! Writes a program's types, functions, tables and statics as Rust.
//!
//! It starts with the exports and goes on to what they use, with every generic argument filled in. The whole program is
//! known, so a call through a `dyn` picks one of the functions that its tables can lead to.

use crate::api::Api;
use crate::arms::Instance;
use crate::body;
use crate::fold::{self, Item as Written};
use crate::interface::Interface;
use crate::layout::{Layout, Width};
use crate::map::Map;
use crate::modules::{Module, Modules};
use crate::ops::{self, Scalar};
use crate::surface::Kind;
use crate::syntax::{Constant, Inline, Term, Ty};
use crate::types::{Environment, HEAP, Held, Id, Result, Type, Types, pick};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;
use std::rc::Rc;

/// Whether Rattle's own heap keeps a freed block of this size. It is only a hint, whose contract allows any answer, and
/// a program with Rust's allocator has none.
const HAS_KEPT: &str = "heap::alloc::kept::has";
/// What a thread of Rattle's drops as it ends, such as the value of a `std::thread_local!` that has a drop. A whole program does
/// that itself.
const DROPPED_AT_EXIT: &str = "os::thread_local::REGISTERED";

/// What a pointer to a table is for. The code tells the tables apart at run time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    Call(Method),
    Pointer(Method),
    Constant(usize, Id),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Method {
    pub index: usize,
    /// The method's own generic arguments.
    pub more: Vec<Id>,
    pub parameters: Vec<Id>,
    pub result: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Dispatch {
    pub trait_name: String,
    /// The part of the table's own witness that is of this trait, if it isn't that itself.
    pub part: Option<usize>,
    pub purpose: Purpose,
}

enum Item {
    Function(usize, Instance),
    /// What a pointer to a function leads to.
    Addressed(usize, Instance),
    Dispatch(usize, Dispatch),
    Static(String),
    ThreadLocal(String),
}

/// Numbers in the order in which something first asks for a name.
struct Names<K>(HashMap<K, usize>);

impl<K: Clone + Eq + std::hash::Hash> Names<K> {
    /// The number, and whether it is new.
    fn number(&mut self, key: &K) -> (usize, bool) {
        let next = self.0.len();
        match self.0.get(key) {
            Some(&number) => (number, false),
            None => {
                self.0.insert(key.clone(), next);
                (next, true)
            }
        }
    }
}

pub struct Emitter<'t, 'p> {
    pub types: &'t mut Types<'p>,
    /// Every witness that has had a table. A pass that finds more has to be done again.
    pub tables: &'t mut Vec<Id>,
    /// The functions that `arms::fits` found to use each witness as one of its own trait.
    pub fits: &'t mut HashSet<Instance>,
    pub interface: &'t Interface,
    /// The Rust module that takes the place of each of these crates.
    pub stand_ins: &'t BTreeMap<String, String>,
    pub modules: Modules<'t>,
    /// The types of which MIR gets a value while Rust still has its own, behind a `&`.
    pub shared: Vec<Id>,
    /// The impls in the interface that have become Rust.
    pub converted: BTreeSet<usize>,
    /// The library's items so far.
    pub api: Api,
    /// What each public type of the crate is in Rust. `None` while that is being decided.
    pub kinds: HashMap<Id, Option<Result<Rc<Kind>>>>,
    /// The functions that keep their names, for unsafe Rust to call.
    entries: &'t [String],
    functions: Names<Instance>,
    addressed: Names<Instance>,
    dispatches: Names<Dispatch>,
    named: Names<Id>,
    /// What `has_pointer` found.
    pointers: HashMap<Id, bool>,
    statics: Names<String>,
    thread_locals: Names<String>,
    queue: VecDeque<Item>,
    pub crates: BTreeSet<String>,
    definitions: Vec<Written>,
    items: Vec<Written>,
    goal: Goal,
    /// Whether the function that it writes does anything for which AVX2 or FMA has an instruction.
    pub has_vectors: bool,
}

/// What rustc optimizes the translation for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// It inlines all that the Rattle source says to always inline.
    Speed,
    /// It takes that for a hint, and may refuse. Many callers would each have a copy.
    Size,
}

/// What to translate.
pub struct Request<'t> {
    pub interface: &'t Interface,
    pub stand_ins: &'t BTreeMap<String, String>,
    /// What safe Rust can call.
    pub modules: &'t [Module],
    /// What only unsafe Rust can.
    pub entries: &'t [String],
    pub goal: Goal,
    /// Whether to compile what reaches a vector for AVX2 and FMA too, and to pick as the program runs.
    pub avx2: bool,
}

/// The safe functions, and the module `mir` that they call.
pub struct Output {
    pub library: String,
    pub mir: String,
    /// Of the module `mir`.
    pub map: Map,
    pub api: Api,
}

pub fn emit(types: &mut Types, request: &Request) -> Result<Output> {
    let mut tables = Vec::new();
    let mut fits = HashSet::new();
    loop {
        let before = tables.len();
        let mut emitter = Emitter {
            types,
            tables: &mut tables,
            fits: &mut fits,
            interface: request.interface,
            stand_ins: request.stand_ins,
            modules: Modules::new(request.modules),
            shared: Vec::new(),
            converted: BTreeSet::new(),
            api: Api::default(),
            kinds: HashMap::new(),
            entries: request.entries,
            functions: Names(HashMap::new()),
            addressed: Names(HashMap::new()),
            dispatches: Names(HashMap::new()),
            named: Names(HashMap::new()),
            pointers: HashMap::new(),
            statics: Names(HashMap::new()),
            thread_locals: Names(HashMap::new()),
            queue: VecDeque::new(),
            crates: BTreeSet::new(),
            definitions: Vec::new(),
            items: Vec::new(),
            goal: request.goal,
            has_vectors: false,
        };
        emitter.library()?;
        for path in request.entries {
            emitter.function(path, &[])?;
        }
        while let Some(item) = emitter.queue.pop_front() {
            let item = emitter.item(item)?;
            emitter.items.push(item);
        }
        if !request.modules.is_empty() && emitter.thread_locals.0.contains_key(DROPPED_AT_EXIT) {
            let why = "no translation for a thread local with a drop, which a thread of Rust's wouldn't run";
            return Err(why.to_string());
        }
        let check = match request.modules {
            [] => String::new(),
            _ => emitter.target_check()?,
        };
        let library = emitter.modules_text()?;
        let mut items = std::mem::take(&mut emitter.definitions);
        items.append(&mut emitter.items);
        let api = std::mem::take(&mut emitter.api);
        if tables.len() == before {
            let mut folded = fold::fold(items)?;
            return Ok(Output {
                library: folded.library(&library, request.avx2)?,
                mir: format!("{check}{}", folded.items),
                map: folded.map.after(check.lines().count()),
                api,
            });
        }
    }
}

/// The end of a path as a Rust name.
pub fn short(path: &str) -> String {
    let end = path.rsplit("::").next().unwrap_or(path);
    end.chars()
        .map(|it| if it.is_ascii_alphanumeric() { it } else { '_' })
        .collect()
}

impl Emitter<'_, '_> {
    fn item(&mut self, item: Item) -> Result<Written> {
        Ok(match item {
            Item::Function(number, (path, arguments)) => {
                let name = self.function_name(number, &path);
                let own = format!("{path}{}", self.types.names(&arguments));
                self.has_vectors = false;
                let text = self
                    .function_text(&name, &path, &arguments)
                    .map_err(|error| format!("in {own}: {error}"))?;
                Written {
                    text: self.attributes(&path) + &text,
                    // Unsafe Rust calls an entry by its own name.
                    name: (!self.is_entry(&path)).then_some(name),
                    doc: format!("/// `{own}`\n"),
                    path: Some(path),
                    kind: fold::Kind::Function {
                        has_vectors: self.has_vectors,
                    },
                }
            }
            Item::Addressed(number, instance) => self.addressed_text(number, &instance)?,
            Item::Dispatch(number, dispatch) => self.dispatch_text(number, &dispatch)?,
            Item::Static(path) => self
                .static_text(&path)
                .map_err(|error| format!("in the static {path}: {error}"))?,
            Item::ThreadLocal(path) => self
                .thread_local_text(&path)
                .map_err(|error| format!("in the thread local {path}: {error}"))?,
        })
    }

    // ---- Functions

    /// The function's own attributes. Rust may ignore each of them, as Rattle may.
    fn attributes(&self, path: &str) -> String {
        let hint = self.types.program.functions[path].hint;
        let inline = match hint.inline {
            None => "",
            Some(Inline::Always) if self.goal == Goal::Speed => fold::INLINE_ALWAYS,
            Some(Inline::Hint | Inline::Always) => "#[inline]\n",
            Some(Inline::Never) => "#[inline(never)]\n",
        };
        format!("{inline}{}", if hint.is_cold { "#[cold]\n" } else { "" })
    }

    fn is_entry(&self, path: &str) -> bool {
        self.entries.iter().any(|it| it == path)
    }

    fn function_name(&self, number: usize, path: &str) -> String {
        match self.is_entry(path) {
            true => short(path),
            false => fold::name(&format!("f{number}_{}", short(path))),
        }
    }

    /// The name of a function with these arguments, which it adds to the output.
    pub fn function(&mut self, path: &str, arguments: &[Id]) -> Result<String> {
        if !self.types.program.functions.contains_key(path) {
            // No crate has it, so it has only a number.
            if path.starts_with('#') {
                return Err("no translation for a call of foreign code".into());
            }
            return Err(format!("the function {path} isn't in the input"));
        }
        if arguments.iter().any(|&it| self.types.nests_too_deeply(it)) {
            return Err(format!(
                "no translation for {path}, which needs a copy for each of endless types"
            ));
        }
        let key = (path.to_string(), arguments.to_vec());
        let (number, is_new) = self.functions.number(&key);
        if is_new {
            self.queue.push_back(Item::Function(number, key));
        }
        Ok(self.function_name(number, path))
    }

    /// A pointer to this function, which MIR may compare with another. rustc can give a function that it may inline another
    /// address in each part of the crate, so this leads to one that it never inlines, and that only calls the function.
    pub fn address(&mut self, path: &str, arguments: &[Id]) -> Result<String> {
        self.function(path, arguments)?;
        let key = (path.to_string(), arguments.to_vec());
        let (number, is_new) = self.addressed.number(&key);
        if is_new {
            self.queue.push_back(Item::Addressed(number, key));
        }
        Ok(fold::pointer(&fold::name(&format!("ptr{number}"))))
    }

    fn addressed_text(&mut self, number: usize, (path, own): &Instance) -> Result<Written> {
        let function = self.function(path, own)?;
        let (types, result) = self.signature(path, own)?;
        let (mut parameters, mut arguments) = (Vec::new(), Vec::new());
        for (index, ty) in types.into_iter().enumerate() {
            parameters.push(format!("a{index}: {}", self.ty(ty)?));
            arguments.push(format!("a{index}"));
        }
        let name = fold::name(&format!("ptr{number}"));
        Ok(Written {
            text: format!(
                "#[inline(never)]\npub unsafe fn {name}({}) -> {} {{\n    {function}({})\n}}\n",
                parameters.join(", "),
                self.ty(result)?,
                arguments.join(", ")
            ),
            name: Some(name),
            doc: format!(
                "/// What each pointer to `{path}{}` leads to\n",
                self.types.names(own)
            ),
            path: None,
            kind: fold::Kind::Function { has_vectors: false },
        })
    }

    pub fn signature(&mut self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let program = self.types.program;
        let function = program
            .functions
            .get(path)
            .ok_or(format!("the function {path} isn't in the input"))?;
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        let parameters = &function.locals[..function.parameters];
        let parameters: Result<Vec<Id>> = parameters
            .iter()
            .map(|&it| self.types.resolve(it, &environment))
            .collect();
        Ok((
            parameters?,
            self.types.resolve(function.result, &environment)?,
        ))
    }

    fn function_text(&mut self, name: &str, path: &str, arguments: &[Id]) -> Result<String> {
        let program = self.types.program;
        let function = &program.functions[path];
        let environment = self.types.instantiate(&function.generics, arguments, 0)?;
        if let Some(operation) = path.strip_prefix(HEAP) {
            return self.allocator_text(name, path, operation);
        }
        if path == HAS_KEPT {
            return Ok(format!(
                "pub unsafe fn {name}(_size: usize) -> bool {{\n    false\n}}\n"
            ));
        }
        if let Some((first, _)) = path.split_once("::") {
            self.crates.insert(first.to_string());
            if let Some(module) = self.stand_ins.get(first) {
                return self.stand_in(name, path, module);
            }
        }
        body::text(self, name, function, environment)
    }

    fn allocator_text(&mut self, name: &str, path: &str, operation: &str) -> Result<String> {
        let (parameters, result) = self.signature(path, &[])?;
        let mut words = Vec::new();
        for parameter in &parameters {
            words.push(self.types.name(*parameter));
        }
        // The first is `&self`, which says nothing.
        let has = |expected: &[&str]| {
            words
                .split_first()
                .is_some_and(|(first, rest)| first == "non_null" && rest == expected)
        };
        let call = match operation {
            "allocate" if has(&["usize", "usize"]) => "rt::allocate(a, b, false)",
            "allocate_zeroed" if has(&["usize", "usize"]) => "rt::allocate(a, b, true)",
            "reallocate" if has(&["raw_pointer", "usize", "usize", "usize"]) => {
                "rt::reallocate(a, b, c, d)"
            }
            "deallocate" if has(&["raw_pointer", "usize", "usize"]) => {
                return Ok(format!(
                    "pub unsafe fn {name}(_: *mut u8, a: *mut u8, b: usize, c: usize) {{\n    rt::deallocate(a, b, c)\n}}\n"
                ));
            }
            _ => return Err(format!("no translation for the allocator's `{operation}`")),
        };
        // It gives `Result<raw_pointer, AllocError>`.
        let Type::Named(_, arguments) = self.types.get(result).clone() else {
            return Err("the allocator's result isn't a `Result`".into());
        };
        let pointer = self.types.intern(Type::RawPointer);
        let error = match arguments[..] {
            [first, error] if first == pointer => error,
            _ => return Err("the allocator's result has other types".into()),
        };
        if self.types.layout(error, Width::Bits64)?.size != 0 {
            return Err("the allocator's error has a size".into());
        }
        let result = self.ty(result)?;
        let mut parameters = String::new();
        for (parameter, name) in words.iter().zip(["_", "a", "b", "c", "d"]) {
            let ty = if parameter == "usize" {
                "usize"
            } else {
                "*mut u8"
            };
            let _ = write!(parameters, "{name}: {ty}, ");
        }
        Ok(format!(
            "pub unsafe fn {name}({parameters}) -> {result} {{\n    let block = {call};\n    \
             if block.is_null() {{ {result}::v1(rt::zeroed()) }} else {{ {result}::v0(block) }}\n}}\n"
        ))
    }

    // ---- Tables

    /// The number of a witness's table.
    pub fn table(&mut self, witness: Id) -> usize {
        match self.tables.iter().position(|&it| it == witness) {
            Some(number) => number,
            None => {
                self.tables.push(witness);
                self.tables.len() - 1
            }
        }
    }

    /// The address of a witness's table.
    pub fn table_pointer(&mut self, witness: Id) -> Result<String> {
        // A trait's first part is its `Self`.
        let ty = self.types.part(witness, 0, 0)?;
        let number = self.table(witness);
        let name = self.types.name(witness);
        let ty = match self.types.get(ty) {
            Type::Witness(..) | Type::Const(_) => {
                return Err(format!("the table of {name} has no type"));
            }
            _ => self.stored(ty)?,
        };
        Ok(format!("rt::table_for::<{ty}, {number}>()"))
    }

    /// The tables that can be where one of this trait is asked for, with the witness of the trait in each.
    pub fn candidates(
        &mut self,
        trait_name: &str,
        part: Option<usize>,
    ) -> Result<Vec<(usize, Id)>> {
        let mut found = Vec::new();
        for (number, table) in self.tables.clone().into_iter().enumerate() {
            let witness = match part {
                None => table,
                // Another trait may have fewer parts, or something else there.
                Some(index) => match self.types.part(table, index, 0) {
                    Ok(it) if matches!(self.types.get(it), Type::Witness(..)) => it,
                    _ => continue,
                },
            };
            if self.types.trait_of(witness)? == trait_name {
                found.push((number, witness));
            }
        }
        Ok(found)
    }

    pub fn dispatch(&mut self, dispatch: Dispatch) -> String {
        let (number, is_new) = self.dispatches.number(&dispatch);
        if is_new {
            self.queue.push_back(Item::Dispatch(number, dispatch));
        }
        fold::name(&format!("dyn{number}"))
    }

    fn dispatch_text(&mut self, number: usize, dispatch: &Dispatch) -> Result<Written> {
        let mut arms = self.external_arms(dispatch)?;
        for (table, witness) in self.candidates(&dispatch.trait_name, dispatch.part)? {
            let value = match &dispatch.purpose {
                Purpose::Constant(index, ty) => {
                    let ty = *ty;
                    self.constant_of(witness, &dispatch.trait_name, *index, ty)?
                }
                Purpose::Call(method) | Purpose::Pointer(method) => {
                    let (path, arguments) = self.types.method(
                        witness,
                        &dispatch.trait_name,
                        method.index,
                        &method.more,
                    )?;
                    let (parameters, result) = self.signature(&path, &arguments)?;
                    if let Purpose::Pointer(_) = dispatch.purpose {
                        self.address(&path, &arguments)?
                    } else {
                        let own = [&parameters[..], &[result]].concat();
                        let asked = [&method.parameters[..], &[method.result]].concat();
                        if own != asked {
                            // A call with other types would be undefined, so this table never gets here. But Rattle
                            // takes `usize` and `u64` for one type.
                            let [own, asked] = [own, asked].map(|it| -> Vec<Id> {
                                it.into_iter().map(|it| self.types.in_rattle(it)).collect()
                            });
                            if own == asked {
                                return Err(format!(
                                    "no translation for a call of {path} that takes a `usize` for a `u64`"
                                ));
                            }
                            continue;
                        }
                        let name = self.function(&path, &arguments)?;
                        let names: Vec<String> =
                            (0..parameters.len()).map(|it| format!("a{it}")).collect();
                        format!("{name}({})", names.join(", "))
                    }
                }
            };
            let _ = writeln!(arms, "        {table} => {value},");
        }
        let mut parameters = "table: *mut u8".to_string();
        let (kind, result) = match &dispatch.purpose {
            Purpose::Call(method) => {
                for (index, &ty) in method.parameters.iter().enumerate() {
                    let _ = write!(parameters, ", a{index}: {}", self.ty(ty)?);
                }
                (format!("method {}", method.index), self.ty(method.result)?)
            }
            Purpose::Pointer(method) => (
                format!("pointer to method {}", method.index),
                "*mut u8".into(),
            ),
            Purpose::Constant(index, ty) => (format!("constant {index}"), self.ty(*ty)?),
        };
        let name = fold::name(&format!("dyn{number}"));
        Ok(Written {
            text: format!(
                "pub unsafe fn {name}({parameters}) -> {result} {{\n    \
                 match rt::table(table).id {{\n{arms}        _ => rt::abort(),\n    }}\n}}\n"
            ),
            name: Some(name),
            doc: format!(
                "/// The {kind} of a `dyn` of the trait `{}`\n",
                dispatch.trait_name
            ),
            path: None,
            kind: fold::Kind::Function { has_vectors: false },
        })
    }

    /// `is_same` compares tables. That is wrong if two of `Any` are for types that Rattle takes for one.
    pub fn check_types_differ(&mut self) -> Result<()> {
        let mut seen = HashMap::new();
        for table in self.tables.clone() {
            if let Some(other) = seen.insert(self.types.in_rattle(table), table) {
                return Err(format!(
                    "no translation for `is_same` with both {} and {}",
                    self.types.name(other),
                    self.types.name(table)
                ));
            }
        }
        Ok(())
    }

    /// The value of a witness's constant.
    pub fn constant_of(
        &mut self,
        witness: Id,
        trait_name: &str,
        index: usize,
        ty: Id,
    ) -> Result<String> {
        match self.types.constant(witness, trait_name, index)? {
            Held::Number(number) => self.word(number),
            Held::Static(path) => {
                let name = self.static_name(&path)?;
                Ok(format!("{name}.get().cast::<{}>().read()", self.ty(ty)?))
            }
        }
    }

    pub fn word(&mut self, number: u64) -> Result<String> {
        let usize = self.types.intern(Type::Usize);
        self.scalar(number.into(), usize)
    }

    // ---- Statics

    pub fn static_name(&mut self, path: &str) -> Result<String> {
        if !self.types.program.statics.contains_key(path) {
            // An item of Rattle's runtime, such as its arguments, is in no crate, so it has only a number.
            if path.starts_with('#') {
                return Err("no translation for a static of Rattle's runtime".into());
            }
            return Err(format!("the static {path} isn't in the input"));
        }
        let (number, is_new) = self.statics.number(&path.to_string());
        if is_new {
            self.queue.push_back(Item::Static(path.to_string()));
        }
        Ok(format!("S{number}_{}", short(path)))
    }

    pub fn thread_local_name(&mut self, path: &str) -> Result<String> {
        if !self.types.program.thread_locals.contains_key(path) {
            return Err(format!("the thread local {path} isn't in the input"));
        }
        let (number, is_new) = self.thread_locals.number(&path.to_string());
        if is_new {
            self.queue.push_back(Item::ThreadLocal(path.to_string()));
        }
        Ok(format!("L{number}_{}", short(path)))
    }

    fn static_environment(&mut self, terms: &[Term]) -> Environment {
        let mut environment = Vec::new();
        self.types.add_terms(terms, &mut environment, 0);
        environment
    }

    fn static_text(&mut self, path: &str) -> Result<Written> {
        let item = &self.types.program.statics[path];
        let name = self.static_name(path)?;
        let environment = self.static_environment(&item.terms);
        let ty = self.types.resolve(item.ty, &environment)?;
        let mut initial = self.initial(&item.initial, &environment)?;
        if self.is_wide(ty) {
            initial = format!("rt::Aligned16({initial})");
        }
        let ty = self.stored(ty)?;
        // Each static is a place of its own.
        Ok(Written {
            name: None,
            doc: format!("/// `{path}`\n"),
            path: None,
            kind: fold::Kind::Other,
            text: format!(
                "pub static {name}: rt::Static<{ty}> = rt::Static::new(unsafe {{ {initial} }});\n"
            ),
        })
    }

    fn thread_local_text(&mut self, path: &str) -> Result<Written> {
        let item = &self.types.program.thread_locals[path];
        let name = self.thread_local_name(path)?;
        let environment = self.static_environment(&item.terms);
        let ty = self.types.resolve(item.ty, &environment)?;
        let ty = self.stored(ty)?;
        let text = format!(
            "std::thread_local! {{\n    /// `{path}`\n    pub static {name}: rt::Static<{ty}> = const {{ rt::Static::new(unsafe {{ rt::zeroed() }}) }};\n}}\n"
        );
        Ok(Written {
            name: None,
            doc: String::new(),
            path: None,
            kind: fold::Kind::Other,
            text,
        })
    }

    fn initial(&mut self, constant: &Constant, environment: &Environment) -> Result<String> {
        Ok(match constant {
            Constant::Scalar(bits, ty) => {
                let ty = self.types.resolve(*ty, environment)?;
                self.scalar(*bits, ty)?
            }
            Constant::Aggregate(ty, variant, fields) => {
                let ty = self.types.resolve(*ty, environment)?;
                let fields: Result<Vec<String>> = fields
                    .iter()
                    .map(|it| self.initial(it, environment))
                    .collect();
                self.construct(ty, *variant, &fields?)?
            }
            Constant::Bytes(ty, 0, bytes) => {
                let ty = self.types.resolve(*ty, environment)?;
                let byte = self
                    .types
                    .resolve(Ty::Int(crate::syntax::Int::U8), environment)?;
                if *self.types.get(ty) != Type::Array(byte, bytes.len() as u64) {
                    return Err("some bytes aren't an array's".into());
                }
                format!("*b\"{}\"", bytes.escape_ascii())
            }
            Constant::Bytes(..) => return Err("an array has the one variant 0".into()),
            Constant::Repeat(ty, count, element) => {
                let ty = self.types.resolve(*ty, environment)?;
                if !matches!(self.types.get(ty), Type::Array(_, own) if own == count) {
                    return Err("a repeated constant isn't an array".into());
                }
                format!("[{}; {count}]", self.initial(element, environment)?)
            }
            Constant::Function(path, arguments) => {
                let arguments = pick(environment, arguments)?;
                self.address(path, &arguments)?
            }
            Constant::Table(term) => {
                let witness = crate::types::lookup(environment, *term)?;
                self.table_pointer(witness)?
            }
            Constant::Static(path, 0) => format!("{}.get()", self.static_name(path)?),
            // The offset is one that Rattle computed for its own target.
            Constant::Static(path, offset) => {
                let item = &self.types.program.statics[path];
                let environment = self.static_environment(&item.terms);
                let ty = self.types.resolve(item.ty, &environment)?;
                let layouts = [Width::Bits32, Width::Bits64].map(|it| self.types.layout(ty, it));
                let name = self.static_name(path)?;
                let offset = match layouts {
                    [Ok(narrow), Ok(wide)] if narrow == wide => offset.to_string(),
                    _ => format!("rt::only_wide({offset})"),
                };
                format!("{name}.get().wrapping_add({offset})")
            }
        })
    }

    // ---- Values

    pub fn scalar(&mut self, bits: u128, ty: Id) -> Result<String> {
        let own = self.types.get(ty).clone();
        let is_unit = bits == 0 && matches!(own, Type::Unit | Type::MaybeUninit(_));
        Ok(match (&own, Scalar::of(&own)) {
            (Type::Unit, _) if is_unit => "()".into(),
            (Type::MaybeUninit(_), _) if is_unit => {
                format!("rt::uninit::<{}>()", self.ty(ty)?)
            }
            (_, Some(Scalar::Bool)) if bits < 2 => (bits == 1).to_string(),
            (_, Some(Scalar::Number(number))) => ops::literal(number, bits)?,
            (_, Some(Scalar::Float(format))) => match format {
                crate::syntax::Format::F32 if bits >> 32 == 0 => {
                    format!("f32::from_bits({bits:#x})")
                }
                crate::syntax::Format::F64 if bits >> 64 == 0 => {
                    format!("f64::from_bits({bits:#x})")
                }
                _ => return Err(format!("{bits} doesn't fit in a float")),
            },
            (Type::RawPointer, _) if bits >> 64 == 0 => {
                let address = self.word(bits as u64)?;
                format!("core::ptr::without_provenance_mut::<u8>({address})")
            }
            _ => return Err(format!("{bits} isn't a {}", self.types.name(ty))),
        })
    }

    pub fn construct(&mut self, ty: Id, variant: usize, fields: &[String]) -> Result<String> {
        let name = self.ty(ty)?;
        let own = self.types.name(ty);
        let mut wide = Vec::new();
        let expected = match self.types.get(ty).clone() {
            Type::Array(_, len) | Type::Simd(_, len) if variant == 0 => len,
            Type::Named(path, arguments) => {
                let variants = self.types.variants(&path, &arguments)?;
                let types = variants
                    .get(variant)
                    .ok_or(format!("{own} has no variant {variant}"))?;
                wide.extend(types.iter().map(|&it| self.is_wide(it)));
                types.len() as u64
            }
            _ => return Err(format!("{own} has no variant {variant}")),
        };
        if fields.len() as u64 != expected {
            return Err(format!("{own} has another number of fields"));
        }
        let list = fields.join(", ");
        Ok(match self.types.get(ty) {
            Type::Array(..) => format!("[{list}]"),
            Type::Simd(..) => format!("{name}([{list}])"),
            _ if self.is_struct(ty)? => {
                let fields: Vec<String> = fields
                    .iter()
                    .enumerate()
                    .map(|(index, it)| {
                        let marker = match wide.get(index) {
                            Some(true) => format!("a{index}: [], "),
                            _ => String::new(),
                        };
                        format!("{marker}f{index}: {it}")
                    })
                    .collect();
                format!("{name} {{ {} }}", fields.join(", "))
            }
            _ => format!("{name}::v{variant}({list})"),
        })
    }

    // ---- Types

    /// Whether a type is a Rust struct, and not bytes that an enum's tag is somewhere in.
    pub fn is_struct(&self, ty: Id) -> Result<bool> {
        let Type::Named(path, _) = self.types.get(ty) else {
            return Ok(false);
        };
        let definition = self
            .types
            .program
            .definitions
            .get(path)
            .ok_or(format!("the type {path} isn't in the input"))?;
        Ok(definition.variants.len() == 1 && definition.repr.tag.is_none())
    }

    pub fn layouts(&mut self, ty: Id) -> Result<[Rc<Layout>; 2]> {
        Ok([
            self.types.layout(ty, Width::Bits32)?,
            self.types.layout(ty, Width::Bits64)?,
        ])
    }

    /// Whether any of the type's bytes are a pointer's.
    fn has_pointer(&mut self, id: Id) -> Result<bool> {
        // Types that share a part could have it more often than we can count.
        if let Some(&it) = self.pointers.get(&id) {
            return Ok(it);
        }
        let found = match self.types.get(id).clone() {
            Type::RawPointer | Type::NonNull => true,
            Type::Array(inner, _) | Type::Simd(inner, _) | Type::MaybeUninit(inner) => {
                self.has_pointer(inner)?
            }
            Type::Named(path, arguments) => {
                let mut any = false;
                for ty in self.types.variants(&path, &arguments)?.concat() {
                    if self.has_pointer(ty)? {
                        any = true;
                    }
                }
                any
            }
            _ => false,
        };
        self.pointers.insert(id, found);
        Ok(found)
    }

    /// Whether Rust may align the type to less than Rattle does, as ARM's `u128` is.
    pub fn is_wide(&self, id: Id) -> bool {
        match *self.types.get(id) {
            Type::Int(int) => int.bits() == 128,
            Type::Array(element, _) => self.is_wide(element),
            _ => false,
        }
    }

    /// The type of a place that holds one. It has Rattle's alignment on each target, and the same address.
    pub fn stored(&mut self, id: Id) -> Result<String> {
        let ty = self.ty(id)?;
        Ok(match self.is_wide(id) {
            true => format!("rt::Aligned16<{ty}>"),
            false => ty,
        })
    }

    /// The Rust type, which has the size that Rattle gives the MIR one, and its alignment unless it `is_wide`.
    pub fn ty(&mut self, id: Id) -> Result<String> {
        Ok(match self.types.get(id).clone() {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Usize => "usize".into(),
            Type::Isize => "isize".into(),
            Type::RawPointer | Type::NonNull => "*mut u8".into(),
            Type::Int(int) => int.rust().into(),
            Type::Float(format) | Type::MaybeNan(format) => match format {
                crate::syntax::Format::F32 => "f32".into(),
                crate::syntax::Format::F64 => "f64".into(),
            },
            Type::Array(element, len) => {
                self.layouts(id)?;
                format!("[{}; {len}]", self.ty(element)?)
            }
            Type::MaybeUninit(_) => {
                let layouts = self.layouts(id)?;
                blob(&layouts, self.has_pointer(id)?)?
            }
            Type::Simd(..) | Type::Named(..) => {
                let (number, is_new) = self.named.number(&id);
                let own = self.types.name(id);
                let name = match self.types.get(id) {
                    Type::Named(path, _) => format!("T{number}_{}", short(path)),
                    _ => format!("V{number}"),
                };
                let name = fold::name(&name);
                if is_new {
                    let text = self
                        .definition(&name, id)
                        .map_err(|error| format!("in the type {own}: {error}"))?;
                    self.definitions.push(Written {
                        name: Some(name.clone()),
                        doc: format!("/// `{own}`\n"),
                        path: None,
                        kind: fold::Kind::Other,
                        text,
                    });
                }
                name
            }
            Type::Const(_) | Type::Witness(..) => {
                return Err(format!("{} isn't a type", self.types.name(id)));
            }
        })
    }

    fn definition(&mut self, name: &str, id: Id) -> Result<String> {
        let layouts = self.layouts(id)?;
        let size = number(layouts[0].size, layouts[1].size);
        let align = number(layouts[0].align, layouts[1].align);
        let check = format!("rt::check_layout::<{name}>({size}, {align});");
        let (path, arguments) = match self.types.get(id).clone() {
            Type::Named(path, arguments) => (path, arguments),
            Type::Simd(lane, count) => {
                if layouts[0].align != layouts[1].align {
                    return Err("a vector's alignment depends on the target".into());
                }
                return Ok(format!(
                    "#[derive(Clone, Copy)]\n#[repr(C, align({align}))]\npub struct {name}(pub [{}; {count}]);\nconst _: () = {{ {check} }};\n",
                    self.ty(lane)?
                ));
            }
            _ => return Err("it has no fields".into()),
        };
        let variants = self.types.variants(&path, &arguments)?;
        let mut names = Vec::new();
        for fields in &variants {
            let fields: Result<Vec<String>> = fields.iter().map(|&it| self.ty(it)).collect();
            names.push(fields?);
        }
        let repr = &self.types.program.definitions[&path].repr;
        if self.is_struct(id)? {
            let fields = &names[0];
            let order = match repr.orders.first() {
                Some(order) if !order.is_empty() => order.clone(),
                _ => (0..fields.len()).collect(),
            };
            let mut text = "#[derive(Clone, Copy)]\n".to_string();
            text += &match repr.align {
                1 => "#[repr(C)]\n".to_string(),
                align => format!("#[repr(C, align({align}))]\n"),
            };
            let _ = writeln!(text, "pub struct {name} {{");
            let mut checks = check;
            for index in order {
                if self.is_wide(variants[0][index]) {
                    let _ = writeln!(text, "    pub a{index}: [rt::Aligned16<()>; 0],");
                }
                let _ = writeln!(text, "    pub f{index}: {},", fields[index]);
                let offset = number(layouts[0].offsets[0][index], layouts[1].offsets[0][index]);
                let _ = write!(
                    checks,
                    " assert!(core::mem::offset_of!({name}, f{index}) == {offset});"
                );
            }
            return Ok(format!("{text}}}\nconst _: () = {{ {checks} }};\n"));
        }

        let blob = blob(&layouts, self.has_pointer(id)?)?;
        let mut text = format!(
            "#[derive(Clone, Copy)]\n#[repr(transparent)]\npub struct {name}({blob});\nconst _: () = {{ {check} }};\n\nimpl {name} {{\n"
        );
        for (variant, fields) in names.iter().enumerate() {
            let parameters: Vec<String> = fields
                .iter()
                .enumerate()
                .map(|(index, ty)| format!("f{index}: {ty}"))
                .collect();
            let [narrow, wide] = [&layouts[0], &layouts[1]].map(|it| writes(it, variant));
            let _ = writeln!(
                text,
                "    #[inline(always)]\n    pub const unsafe fn v{variant}({}) -> Self {{\n        \
                 let mut it = rt::uninit::<Self>();\n        let start = (&raw mut it).cast::<u8>();\n        {}\n        it\n    }}\n",
                parameters.join(", "),
                by_width(&narrow, &wide)
            );
        }
        let [narrow, wide] = [(&layouts[0], Width::Bits32), (&layouts[1], Width::Bits64)]
            .map(|(it, width)| reads(it, width));
        let _ = writeln!(
            text,
            "}}\n\nimpl rt::Enum for {name} {{\n    #[inline(always)]\n    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {{\n        {}\n    }}\n}}",
            by_width(&narrow, &wide)
        );
        Ok(text)
    }
}

/// A number that may depend on the size of a pointer.
pub fn number(narrow: u64, wide: u64) -> String {
    if narrow == wide {
        wide.to_string()
    } else {
        format!("rt::pick({narrow}, {wide})")
    }
}

fn by_width(narrow: &str, wide: &str) -> String {
    if narrow == wide {
        wide.to_string()
    } else {
        format!("if size_of::<usize>() == 4 {{ {narrow} }} else {{ {wide} }}")
    }
}

/// The alignment of the last of `large_units!` in `rt.rs`.
const MAX_BLOB_ALIGN: u64 = 4096;

/// Bytes of a type's size and alignment. LLVM has to see a pointer as one, and copies integers better.
fn blob(layouts: &[Rc<Layout>; 2], has_pointer: bool) -> Result<String> {
    let [narrow, wide] = layouts;
    let most = narrow.align.max(wide.align);
    if most > MAX_BLOB_ALIGN {
        return Err(format!(
            "no translation for bytes that are aligned to {most}, which is more than {MAX_BLOB_ALIGN}"
        ));
    }
    let align = number(narrow.align, wide.align);
    let count = number(narrow.size / narrow.align, wide.size / wide.align);
    if layouts.iter().all(|it| it.align == 1 && it.size == 2) {
        return Ok("rt::TwoBytes".to_owned());
    }
    Ok(format!(
        "rt::Blob<{{ {align} }}, {{ {count} }}, {has_pointer}>"
    ))
}

/// Whether an aligned value has its tag at an address that suits an integer of the tag's size. One that is made of a
/// struct's valid numbers may not.
fn tag_is_aligned(layout: &Layout) -> bool {
    let (start, size) = layout.tag;
    size == 0 || (start % size == 0 && layout.align >= size)
}

/// Stores a variant's fields and its tag.
fn writes(layout: &Layout, variant: usize) -> String {
    let mut text = String::new();
    for (index, offset) in layout.offsets[variant].iter().enumerate() {
        let _ = write!(text, "rt::put(start, {offset}, f{index}); ");
    }
    let (start, size) = layout.tag;
    match layout.tags[variant] {
        Some(tag) => {
            let _ = write!(
                text,
                "rt::put_tag(start, {start}, {size}, {tag}, {});",
                tag_is_aligned(layout)
            );
        }
        None if layout.untagged == Some(variant) => {}
        // It has a field with no values.
        None => text += "rt::unreachable();",
    }
    text.trim_end().to_string()
}

/// Which variant is there, from its tag.
fn reads(layout: &Layout, width: Width) -> String {
    let (start, size) = layout.tag;
    let otherwise = match layout.untagged {
        Some(variant) => format!("{variant}"),
        None => "rt::unreachable()".to_string(),
    };
    let mut arms = String::new();
    for (variant, tag) in layout.tags.iter().enumerate() {
        if let Some(tag) = tag {
            let _ = write!(arms, "{tag} => {variant}, ");
        }
    }
    if arms.is_empty() {
        return otherwise;
    }
    // Rattle proves no more than a pointer's alignment of where it reads a tag.
    let is_aligned = match tag_is_aligned(layout) && size <= width.bytes() {
        true => "is_aligned",
        false => "false",
    };
    format!("match rt::tag(start, {start}, {size}, {is_aligned}) {{ {arms}_ => {otherwise} }}")
}
