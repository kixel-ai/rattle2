//! Writes a program's types, functions, tables and statics as Rust.
//!
//! It starts with the exports and goes on to what they use, with every generic argument filled in. The whole program is
//! known, so a call through a `dyn` picks one of the functions that its tables can lead to.

use crate::body;
use crate::fold::{self, Written};
use crate::interface::Interface;
use crate::layout::{Abi, Layout, Width};
use crate::map::Map;
use crate::modules::{LibraryModules, Modules};
use crate::ops::{self, Scalar};
use crate::syntax::{Binary, Constant, Inline, Mode, Rvalue, Statement, Ty, Vector};
use crate::types::{Environment, Id, Result, Type, pick};
use rattle_lower::library::Avx2;
use rattle_lower::mono::effects::EffectFlags;
use rattle_lower::mono::share::Sharing;
use rattle_lower::mono::{
    ConstantTarget, DispatchArm, DispatchId, FuncKind, Item, MonoFuncId, Purpose, RuntimeHook,
    TypeTable, ValidatedUnit,
};
use rattle_lower::safe::Inspect;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;
use std::rc::Rc;

/// What a thread of Rattle's drops as it ends, such as the value of a `std::thread_local!` that has a drop. A whole program does
/// that itself.
const DROPPED_AT_EXIT: &str = "os::thread_local::REGISTERED";

pub struct Emitter<'t, 'p> {
    pub unit: &'t ValidatedUnit<'p>,
    pub types: &'t TypeTable,
    sharing: Sharing,
    pub interface: &'t Interface,
    /// The Rust module that takes the place of each of these crates.
    pub stand_ins: &'t BTreeMap<String, String>,
    pub modules: Modules<'t>,
    /// The types of which MIR gets a value while Rust still has its own, behind a `&`.
    pub shared: Vec<Id>,
    /// The types of which Rust gets a view while MIR still has the value.
    pub views: BTreeSet<Id>,
    /// The functions that keep their names, for unsafe Rust to call.
    entries: &'t [String],
    /// The names of all public items and exports, one of which may be what a conversion would be called.
    public: BTreeSet<String>,
    /// Whether the export or impl requesting a converter forbids allocations, even in another module.
    pub(crate) converters: HashMap<(Id, crate::boundary::Direction), bool>,
    pub(crate) no_boundary_alloc: bool,
    named: HashMap<Id, String>,
    seen_types: HashSet<Id>,
    non_zero_checks: HashMap<Id, Option<String>>,
    addressed: BTreeSet<MonoFuncId>,
    calls: Vec<Item>,
    callback_dispatches: BTreeSet<DispatchId>,
    roots: BTreeSet<Item>,
    /// The exports at which to start looking for SIMD leaves, grouped by module.
    leaf_exports: BTreeMap<usize, BTreeSet<Item>>,
    /// The callees at which the current ordinary body picks a set.
    picks: BTreeSet<Item>,
    clones: BTreeSet<Item>,
    definitions: Vec<Written>,
    goal: Goal,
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
    pub modules: &'t LibraryModules,
    /// What only unsafe Rust can.
    pub entries: &'t [String],
    pub goal: Goal,
}

/// The safe functions, and the module `mir` that they call.
pub struct Output {
    pub library: String,
    pub mir: String,
    /// Of the module `mir`.
    pub map: Map,
}

pub fn emit(unit: &ValidatedUnit, request: &Request) -> Result<Output> {
    let interface = request.interface;
    let exports = request.modules.iter().flat_map(|it| &it.exports);
    let paths = interface.functions.keys().chain(interface.types.keys());
    let named = unit.exports.named.iter().map(|it| it.name.clone());
    let public = paths
        .chain(exports)
        .map(|it| short(it))
        .chain(named)
        .collect();
    // A path selected as a boundary must stay distinct from identical functions elsewhere.
    let mut distinct = request.entries.to_vec();
    for module in request.modules.iter() {
        distinct.extend_from_slice(&module.avx2_roots);
    }
    let mut emitter = Emitter {
        unit,
        types: &unit.program.types,
        sharing: Sharing::new(unit, &distinct),
        interface,
        stand_ins: request.stand_ins,
        modules: Modules::new(request.modules, &unit.exports.named),
        shared: Vec::new(),
        views: BTreeSet::new(),
        entries: request.entries,
        public,
        no_boundary_alloc: false,
        converters: HashMap::new(),
        named: HashMap::new(),
        seen_types: HashSet::new(),
        non_zero_checks: HashMap::new(),
        addressed: BTreeSet::new(),
        calls: Vec::new(),
        callback_dispatches: unit.callback_dispatches()?,
        roots: BTreeSet::new(),
        leaf_exports: BTreeMap::new(),
        picks: BTreeSet::new(),
        clones: BTreeSet::new(),
        definitions: Vec::new(),
        goal: request.goal,
    };
    emitter.library()?;
    for path in request.entries {
        emitter.function(path, &[])?;
    }
    let mut items: Vec<(Item, Written)> = Vec::new();
    let mut indices = HashMap::new();
    for &item in &unit.program.items {
        emitter.calls.clear();
        let mut written = emitter.item(item)?;
        if let Item::Function(id) = item {
            let first = emitter.sharing.function(id);
            if id != first {
                // Check even an instance whose body another will supply. Never hide a refusal by sharing.
                let index: usize = *indices
                    .get(&first)
                    .ok_or("missing representative function")?;
                let other = &mut items[index].1;
                other.doc += &written.doc;
                other.paths.append(&mut written.paths);
                continue;
            }
            indices.insert(id, items.len());
        }
        if !matches!(item, Item::Function(_)) {
            emitter.roots.insert(item);
        }
        written.calls = std::mem::take(&mut emitter.calls);
        items.push((item, written));
    }
    emitter.outline(&mut items)?;
    let mut addressed = BTreeSet::new();
    for id in std::mem::take(&mut emitter.addressed) {
        let item = Item::Function(emitter.sharing.function(id));
        emitter.roots.insert(item);
        addressed.insert(item);
        let it = emitter.addressed_text(id)?;
        emitter.definitions.push(it);
    }
    if unit.program.thread_local_id(DROPPED_AT_EXIT).is_ok() {
        return Err(
            "no translation for a thread local with a drop, which a thread of Rust's wouldn't run"
                .into(),
        );
    }
    if request.modules.iter().any(|it| it.avx2 != Avx2::Off) && emitter.clones.is_empty() {
        let mut names = unit
            .program
            .functions()
            .filter(|(id, _)| unit.effects.has_direct_simd(*id))
            .map(|(_, it)| it.path)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ");
        if names.is_empty() {
            names = "none".into();
        }
        let mode = if request.modules.iter().any(|it| it.avx2 == Avx2::Leaves) {
            r#""leaves""#
        } else {
            "true"
        };
        return Err(format!(
            "no export that could use AVX2 or FMA, so `avx2 = {mode}` does nothing. Vector users without an eligible export: {names}"
        ));
    }
    let check = emitter.target_check()?;
    let library = emitter.modules_text();
    let (mir, map) = fold::write(
        check,
        emitter.definitions,
        items,
        emitter.roots,
        emitter.clones,
        addressed,
    )?;
    Ok(Output { library, mir, map })
}

pub use rattle_lower::library::short;

impl Emitter<'_, '_> {
    fn item(&mut self, item: Item) -> Result<Written> {
        Ok(match item {
            Item::Function(id) => {
                let function = &self.unit.program[id];
                let path = function.path;
                let name = self.function_name(id);
                let own = format!("{path}{}", self.types.names(&function.arguments));
                let (text, lines) = self
                    .function_text(&name, id)
                    .map_err(|error| format!("in {own}: {error}"))?;
                let first = self.sharing.narrow(id);
                Written {
                    text,
                    lines,
                    attributes: self.attributes(path),
                    alias: (first != id)
                        .then(|| (Item::Function(first), self.function_name(first), name)),
                    doc: format!("/// `{own}`\n"),
                    paths: vec![path.into()],
                    ..Written::default()
                }
            }
            Item::Dispatch(id) => self.dispatch_text(id)?,
            Item::Static(id) => {
                let path = self.unit.program[id].path;
                self.static_text(path)
                    .map_err(|error| format!("in the static {path}: {error}"))?
            }
            Item::ThreadLocal(id) => {
                let path = self.unit.program[id].path;
                self.thread_local_text(path)
                    .map_err(|error| format!("in the thread local {path}: {error}"))?
            }
        })
    }

    // ---- Functions

    /// The function's own attributes. Rust may ignore each of them, as Rattle may.
    fn attributes(&self, path: &str) -> String {
        let hint = self.unit.program.source.functions[path].hint;
        let is_shift_wrapper = self.unit.program.source.functions[path]
            .body
            .as_ref()
            .ok()
            .map(Vec::as_slice)
            .is_some_and(|body| {
                matches!(
                    body,
                    [
                        Statement::Vector(
                            _,
                            Vector::EachLane(Rvalue::Binary(
                                Binary::Shl(Mode::Wrapping) | Binary::Shr(Mode::Wrapping),
                                _,
                                _,
                                _,
                            )),
                        ),
                        Statement::Return(_)
                    ]
                )
            });
        let inline = match hint.inline {
            None => "",
            Some(Inline::Always) if self.goal == Goal::Speed => fold::INLINE_ALWAYS,
            Some(Inline::Hint) if self.goal == Goal::Speed && is_shift_wrapper => {
                fold::INLINE_ALWAYS
            }
            Some(Inline::Hint | Inline::Always) => "#[inline]\n",
            Some(Inline::Never) => "#[inline(never)]\n",
        };
        format!("{inline}{}", if hint.is_cold { "#[cold]\n" } else { "" })
    }

    fn is_entry(&self, path: &str) -> bool {
        self.entries.iter().any(|it| it == path)
    }

    fn function_name(&self, id: MonoFuncId) -> String {
        let first = self.sharing.function(id);
        let path = self.unit.program[first].path;
        match self.is_entry(path) {
            true => short(path),
            false => self.numbered(format!("f{}_{}", first.index(), short(path))),
        }
    }

    pub fn export_call(&mut self, id: MonoFuncId, values: &str, callback: bool) -> String {
        let item = Item::Function(self.sharing.function(id));
        self.roots.insert(item);
        let name = self.function_name(id);
        let module = &self.modules.all[self.modules.at];
        let pick = !callback
            && match module.avx2 {
                Avx2::Off => false,
                Avx2::Exports => self.unit.effects[id].contains(EffectFlags::USES_SIMD),
                Avx2::Leaves => {
                    self.leaf_exports
                        .entry(self.modules.at)
                        .or_default()
                        .insert(item);
                    self.unit.effects.has_direct_simd(id)
                        || module
                            .avx2_roots
                            .iter()
                            .any(|path| path == self.unit.program[id].path)
                }
            };
        if pick {
            self.clones.insert(item);
            format!("mir::pick!({name}({values}))")
        } else {
            format!("mir::{name}({values})")
        }
    }

    /// Follow only calls left after fusion, from the exports of each opted-in crate. Stop at the first
    /// dispatch on each path. The two bodies below it then call within their own set, even in a cycle.
    fn outline(&mut self, items: &mut [(Item, Written)]) -> Result<()> {
        if self.leaf_exports.is_empty() {
            return Ok(());
        }
        let found: HashMap<_, _> = items.iter().map(|(id, it)| (*id, it)).collect();
        let mut edges = BTreeMap::<Item, BTreeSet<Item>>::new();
        for (&at, exports) in &self.leaf_exports {
            let roots = &self.modules.all[at].avx2_roots;
            let direct = |item: Item| match item {
                Item::Function(id) => self.unit.effects.has_direct_simd(id),
                _ => false,
            };
            let mut explicit = BTreeSet::new();
            if !roots.is_empty() {
                let live = fold::reachable(&found, exports, false)?;
                for path in roots {
                    let named: BTreeSet<_> = live
                        .iter()
                        .copied()
                        .filter(|it| found[it].paths.contains(path))
                        .collect();
                    if !fold::reachable(&found, &named, false)?
                        .into_iter()
                        .any(direct)
                    {
                        return Err(format!(
                            "avx2-roots: `{path}` must be reachable from an export and reach a vector or mul_add"
                        ));
                    }
                    explicit.extend(named);
                }
            }
            let entry = |it| direct(it) || explicit.contains(&it);
            let mut seen = BTreeSet::new();
            let mut left: Vec<_> = exports.iter().copied().filter(|it| !entry(*it)).collect();
            while let Some(caller) = left.pop() {
                if !seen.insert(caller) {
                    continue;
                }
                let body = found
                    .get(&caller)
                    .ok_or_else(|| format!("no Rust body for {caller:?}"))?;
                for &callee in &body.calls {
                    if entry(callee) {
                        edges.entry(caller).or_default().insert(callee);
                    } else {
                        left.push(callee);
                    }
                }
            }
        }
        // A caller can itself be in another entry's AVX2 copy. Keep its direct calls for that copy.
        for (item, written) in items {
            if let Some(picks) = edges.remove(item) {
                self.clones.extend(&picks);
                self.picks = picks;
                self.calls.clear();
                let picked = self.item(*item)?;
                written.picked = Some((picked.text, picked.lines));
            }
        }
        self.picks.clear();
        Ok(())
    }

    pub fn call(&mut self, id: MonoFuncId, values: &str) -> String {
        let item = Item::Function(self.sharing.function(id));
        self.calls.push(item);
        let name = self.function_name(id);
        if self.picks.contains(&item) {
            format!("crate::mir::pick!({name}({values}))")
        } else {
            format!("{name}({values})")
        }
    }

    pub fn check_call(&self, id: MonoFuncId, parameters: &[Id], result: Id) -> Result<()> {
        let function = &self.unit.program[id];
        let own = function.signature.as_ref().map_err(Clone::clone)?;
        // The lowerer admits what Rattle takes for one on 64 bits. A Rust call must also work on 32.
        if own.parameters.len() != parameters.len() {
            return Err(format!(
                "a call of {} has {} arguments, expected {}",
                function.path,
                parameters.len(),
                own.parameters.len()
            ));
        }
        for (&a, &b) in own
            .parameters
            .iter()
            .chain([&own.result])
            .zip(parameters.iter().chain([&result]))
        {
            let pointer = |id| matches!(self.types.get(id), Type::RawPointer | Type::NonNull);
            if a != b && !(pointer(a) && pointer(b)) {
                return Err(format!(
                    "no translation for a call of {} with different MIR types on 32 bits (`{}` and `{}`)",
                    function.path,
                    self.types.name(a),
                    self.types.name(b)
                ));
            }
        }
        Ok(())
    }

    /// A name that starts with a kind and a number, or a longer one if an entry keeps that name.
    fn numbered(&self, mut name: String) -> String {
        while self.entries.iter().any(|it| short(it) == name) {
            name.push('_');
        }
        name
    }

    /// What converts a type with this name, which nothing public is called.
    pub fn converter(&self, ty: &str, how: &str) -> String {
        let mut name = format!("{ty}__{how}");
        while self.public.contains(&name) {
            name.push('_');
        }
        name
    }

    /// The same for the type of this value, from the module that the emitter writes in.
    pub fn converter_of(&self, id: Id, how: &str) -> Result<String> {
        let path = self.path_of(id)?;
        let name = self.converter(self.modules.name(&path)?, how);
        Ok(self.modules.beside(&name, &path))
    }

    pub fn function(&mut self, path: &str, arguments: &[Id]) -> Result<String> {
        let id = self.unit.program.function(path, arguments)?;
        self.roots.insert(Item::Function(self.sharing.function(id)));
        Ok(self.function_name(id))
    }

    /// All references lead to the one out-of-line entry in the ordinary set, including in optimized builds.
    pub fn address(&mut self, id: MonoFuncId) -> String {
        self.addressed.insert(id);
        let name = self.numbered(format!("ptr{}", id.index()));
        format!("crate::mir::{name} as *const () as *mut u8")
    }

    fn addressed_text(&mut self, id: MonoFuncId) -> Result<Written> {
        let it = &self.unit.program[id];
        let (path, own) = (it.path, &it.arguments);
        let function = self.function_name(id);
        let (types, result) = self.signature(path, own)?;
        let (mut parameters, mut arguments) = (Vec::new(), Vec::new());
        for (index, ty) in types.into_iter().enumerate() {
            parameters.push(format!("a{index}: {}", self.ty(ty)?));
            arguments.push(format!("a{index}"));
        }
        let name = self.numbered(format!("ptr{}", id.index()));
        Ok(Written {
            text: format!(
                "#[inline(never)]\npub unsafe fn {name}({}) -> {} {{\n    {function}({})\n}}\n",
                parameters.join(", "),
                self.ty(result)?,
                arguments.join(", ")
            ),
            doc: format!(
                "/// What each pointer to `{path}{}` leads to\n",
                self.types.names(own)
            ),
            ..Written::default()
        })
    }

    pub fn signature(&self, path: &str, arguments: &[Id]) -> Result<(Vec<Id>, Id)> {
        let id = self.unit.program.function(path, arguments)?;
        let own = self.unit.program[id]
            .signature
            .as_ref()
            .map_err(Clone::clone)?;
        Ok((own.parameters.clone(), own.result))
    }

    fn function_text(
        &mut self,
        name: &str,
        id: MonoFuncId,
    ) -> Result<(String, Vec<Option<usize>>)> {
        let it = &self.unit.program[id];
        let path = it.path;
        let text = match &it.kind {
            FuncKind::Body => return body::text(self, name, it),
            FuncKind::Heap(op) => self.allocator_text(name, path, op.name())?,
            FuncKind::Hook(RuntimeHook::HasKept) => {
                format!("pub unsafe fn {name}(_size: usize) -> bool {{\n    false\n}}\n")
            }
            FuncKind::StandIn(of) => self.stand_in(
                name,
                path,
                self.stand_ins.get(of).ok_or("missing stand-in")?,
            )?,
            FuncKind::Refused(error) => return Err(error.clone()),
            kind => return Err(format!("no translation for {kind:?}")),
        };
        Ok((text, Vec::new()))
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
        let pointer = self.types.known.pointer;
        let error = match arguments[..] {
            [first, error] if first == pointer => error,
            _ => return Err("the allocator's result has other types".into()),
        };
        if self.layouts(error)?.iter().any(|it| it.size != 0) {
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

    pub fn table_pointer(&mut self, witness: Id) -> Result<String> {
        let table = self.unit.program.table(witness)?;
        let ty = self.stored(self.unit.program[table].ty)?;
        Ok(format!("rt::table_for::<{ty}, {}>()", table.index()))
    }

    pub fn dispatch(&mut self, id: DispatchId) -> String {
        self.calls.push(Item::Dispatch(id));
        self.numbered(format!("dyn{}", id.index()))
    }

    fn dispatch_text(&mut self, id: DispatchId) -> Result<Written> {
        let it = &self.unit.program[id];
        let dispatch = &it.dispatch;
        let mut arms = if self.callback_dispatches.contains(&id) {
            self.external_arms(dispatch)?
        } else {
            String::new()
        };
        for &(table, target) in it.arms.as_ref().map_err(Clone::clone)? {
            let value = match (&dispatch.purpose, target) {
                (Purpose::Constant(_, ty), DispatchArm::Constant(target)) => {
                    self.constant_of(target, *ty)?
                }
                (Purpose::Pointer(_), DispatchArm::Function(id)) => self.address(id),
                (Purpose::Call(method), DispatchArm::Function(id)) => {
                    self.check_call(id, &method.parameters, method.result)?;
                    let names: Vec<_> = (0..method.parameters.len())
                        .map(|it| format!("a{it}"))
                        .collect();
                    self.call(id, &names.join(", "))
                }
                _ => return Err("a dispatch arm has another purpose".into()),
            };
            let _ = writeln!(arms, "        {} => {value},", table.index());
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
        let name = self.numbered(format!("dyn{}", id.index()));
        Ok(Written {
            text: format!(
                "pub unsafe fn {name}({parameters}) -> {result} {{\n    \
                 match rt::table(table).id {{\n{arms}        _ => rt::abort(),\n    }}\n}}\n"
            ),
            doc: format!(
                "/// The {kind} of a `dyn` of the trait `{}`\n",
                dispatch.trait_name
            ),
            ..Written::default()
        })
    }

    pub fn constant_of(&mut self, target: ConstantTarget, ty: Id) -> Result<String> {
        match target {
            ConstantTarget::Number(number) if ty == self.types.known.usize => self.word(number),
            ConstantTarget::Static(id) => {
                let it = &self.unit.program[id];
                let actual = it.ty.clone()?;
                if ty != actual && self.sharing.ty(ty) != self.sharing.ty(actual) {
                    return Err(format!(
                        "a constant of {} is a {}",
                        self.types.name(ty),
                        self.types.name(actual)
                    ));
                }
                let name = self.static_name(it.path)?;
                Ok(format!("{name}.get().cast::<{}>().read()", self.ty(ty)?))
            }
            _ => Err(format!(
                "no translation for a witness constant of {}",
                self.types.name(ty)
            )),
        }
    }

    pub fn word(&mut self, number: u64) -> Result<String> {
        self.scalar(number.into(), self.types.known.usize)
    }

    pub fn static_name(&self, path: &str) -> Result<String> {
        let id = self.unit.program.static_id(path)?;
        Ok(self.numbered(format!("S{}_{}", id.index(), short(path))))
    }

    pub fn thread_local_name(&self, path: &str) -> Result<String> {
        let id = self.unit.program.thread_local_id(path)?;
        Ok(self.numbered(format!("L{}_{}", id.index(), short(path))))
    }

    fn static_text(&mut self, path: &str) -> Result<Written> {
        let item = &self.unit.program[self.unit.program.static_id(path)?];
        let name = self.static_name(path)?;
        let ty = item.ty.clone()?;
        let mut initial = self.initial(
            &self.unit.program.source.statics[path].initial,
            &item.environment,
        )?;
        if self.is_wide(ty) {
            initial = format!("rt::Aligned16({initial})");
        }
        let ty = self.stored(ty)?;
        // Each static is a place of its own.
        Ok(Written {
            doc: format!("/// `{path}`\n"),
            text: format!(
                "pub static {name}: rt::Static<{ty}> = rt::Static::new(unsafe {{ {initial} }});\n"
            ),
            ..Written::default()
        })
    }

    fn thread_local_text(&mut self, path: &str) -> Result<Written> {
        let item = &self.unit.program[self.unit.program.thread_local_id(path)?];
        let name = self.thread_local_name(path)?;
        let ty = item.ty.clone()?;
        let ty = self.stored(ty)?;
        let text = format!(
            "std::thread_local! {{\n    /// `{path}`\n    pub static {name}: rt::Static<{ty}> = const {{ rt::Static::new(unsafe {{ rt::zeroed() }}) }};\n}}\n"
        );
        Ok(Written {
            doc: String::new(),
            text,
            ..Written::default()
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
                self.address(self.unit.program.function(path, &arguments)?)
            }
            Constant::Table(term) => {
                let witness = crate::types::lookup(environment, *term)?;
                self.table_pointer(witness)?
            }
            Constant::Static(path, 0) => format!("{}.get()", self.static_name(path)?),
            // The offset is one that Rattle computed for its own target.
            Constant::Static(path, offset) => {
                let name = self.static_name(path)?;
                let ty = self.unit.program[self.unit.program.static_id(path)?]
                    .ty
                    .clone()?;
                let offset = self.static_offset(ty, *offset)?;
                format!("{name}.get().wrapping_add({offset})")
            }
        })
    }

    /// A byte offset carries no field path. Even if a wrapper keeps its size,
    /// alignment and offsets, its fields can have moved inside it.
    fn static_offset(&mut self, ty: Id, offset: u64) -> Result<String> {
        let mut pending = vec![ty];
        let mut seen = HashSet::new();
        let mut needs_align8 = false;
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            let [narrow4, narrow8, wide] = self.layouts(id)?;
            // Inside another value the field's alignment is already accounted for
            // in its parent's offsets. Its own contents still have to match.
            let differs = |other: &Layout| {
                (id == ty && other.align != wide.align)
                    || other.size != wide.size
                    || other.offsets != wide.offsets
                    || other.tag != wide.tag
                    || other.tags != wide.tags
                    || other.untagged != wide.untagged
            };
            if differs(&narrow8) {
                return Ok(format!("rt::only_wide({offset})"));
            }
            needs_align8 |= differs(&narrow4);
            match self.types.get(id).clone() {
                Type::Named(..) => {
                    let variants = self.types.variants(id)?;
                    pending.extend(variants.iter().flatten().copied());
                }
                Type::Array(_, 0) => {}
                Type::Array(inner, _) | Type::MaybeUninit(inner) | Type::Simd(inner, _) => {
                    pending.push(inner);
                }
                _ => {}
            }
        }
        Ok(if needs_align8 {
            format!("rt::only_align8({offset})")
        } else {
            offset.to_string()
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
            Type::Named(..) => {
                let variants = self.types.variants(ty)?;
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

    /// Check MIR's plain integer storage before it can alias a live Rust NonZero.
    /// A projected store checks only the part being written: siblings may be uninitialized.
    pub fn check_non_zero_fields(
        &mut self,
        id: Id,
        value: String,
        projected: bool,
    ) -> Result<String> {
        let check = if projected {
            let field = match self.types.get(id) {
                Type::Usize | Type::Isize | Type::Int(_) => "it",
                Type::Named(..) if self.is_struct(id)? => "it.f0",
                _ => {
                    return Err(format!(
                        "unsupported field of NonZero: {}",
                        self.types.name(id)
                    ));
                }
            };
            format!("rt::non_zero({field} != 0);")
        } else if let Some(check) = self.non_zero_check(id)? {
            format!("{check}(&it);")
        } else {
            return Ok(value);
        };
        Ok(format!(
            "{{ let it = {value}; #[cfg(target_pointer_width = \"32\")] {{ {check} }} it }}"
        ))
    }

    /// One helper per type, even for deeply nested products with repeated fields.
    /// Only the active variant of an enum has initialized fields. Pointers and
    /// MaybeUninit storage contain no live fields to visit.
    fn non_zero_check(&mut self, id: Id) -> Result<Option<String>> {
        if let Some(check) = self.non_zero_checks.get(&id) {
            return Ok(check.clone());
        }
        let body = match *self.types.get(id) {
            Type::Named(..) if self.is_non_zero(id) => {
                self.non_zero(id)?;
                "rt::non_zero(it.f0.f0 != 0);".into()
            }
            Type::Named(..) if self.unit.non_zero_word(id)? => "rt::non_zero(it.f0 != 0);".into(),
            Type::Array(element, _) | Type::Simd(element, _) => {
                match self.non_zero_check(element)? {
                    Some(check) => {
                        let array = if matches!(self.types.get(id), Type::Array(..)) {
                            "it"
                        } else {
                            "&it.0"
                        };
                        format!("for field in {array} {{ {check}(field); }}")
                    }
                    None => String::new(),
                }
            }
            Type::Named(..) => {
                let is_struct = self.is_struct(id)?;
                let layouts = self.layouts(id)?;
                let mut body = String::new();
                for (variant, fields) in self.types.variants(id)?.iter().enumerate() {
                    let mut checks = String::new();
                    for (index, &field) in fields.iter().enumerate() {
                        let Some(check) = self.non_zero_check(field)? else {
                            continue;
                        };
                        if is_struct {
                            let _ = write!(checks, "{check}(&it.f{index}); ");
                        } else {
                            let offset =
                                number(layouts.each_ref().map(|it| it.offsets[variant][index]));
                            let _ =
                                write!(checks, "{check}(&rt::field(it, {variant}, {offset})); ");
                        }
                    }
                    if is_struct {
                        body = checks;
                    } else if !checks.is_empty() {
                        let _ = write!(body, "{variant} => {{ {checks} }}, ");
                    }
                }
                if !is_struct && !body.is_empty() {
                    body = format!("match rt::Enum::variant_of(it) {{ {body}_ => {{}} }}");
                }
                body
            }
            _ => String::new(),
        };
        let check = if body.is_empty() {
            None
        } else {
            let name = self.numbered(format!("check_non_zero_{}", id.index()));
            let ty = self.ty(id)?;
            self.definitions.push(Written {
                text: format!("#[cfg(target_pointer_width = \"32\")]\nunsafe fn {name}(it: &{ty}) {{ {body} }}\n"),
                ..Written::default()
            });
            Some(name)
        };
        self.non_zero_checks.insert(id, check.clone());
        Ok(check)
    }

    // ---- Types

    /// Whether a type is a Rust struct, and not bytes that an enum's tag is somewhere in.
    pub fn is_struct(&self, ty: Id) -> Result<bool> {
        self.unit.is_struct(ty)
    }

    pub fn layouts(&self, ty: Id) -> Result<[Rc<Layout>; 3]> {
        self.unit.layouts.all(ty)
    }

    pub fn is_wide(&self, id: Id) -> bool {
        self.unit.is_wide(id)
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
                blob(&layouts, self.sharing.has_pointer(id)?)?
            }
            Type::Simd(..) | Type::Named(..) => {
                let key = self.sharing.ty(id);
                let number = self.seen_types.len();
                if !self.seen_types.insert(id) {
                    return self
                        .named
                        .get(&key)
                        .cloned()
                        .ok_or_else(|| "missing storage type".into());
                }
                if let Some(name) = self.named.get(&key).cloned() {
                    // Keep first-use numbering stable for later types, including fields used here for the first time.
                    if matches!(self.types.get(id), Type::Named(..)) {
                        for &field in self.types.variants(id)?.iter().flatten() {
                            self.ty(field)?;
                        }
                    }
                    return Ok(name);
                }
                let own = self.types.name(id);
                let name = match self.types.get(id) {
                    Type::Named(path, _) => format!("T{number}_{}", short(path)),
                    _ => format!("V{number}"),
                };
                let name = self.numbered(name);
                self.named.insert(key, name.clone());
                let text = self
                    .definition(&name, id)
                    .map_err(|error| format!("in the type {own}: {error}"))?;
                self.definitions.push(Written {
                    doc: format!("/// `{own}`\n"),
                    text,
                    ..Written::default()
                });
                name
            }
            Type::Const(_) | Type::Witness(..) => {
                return Err(format!("{} isn't a type", self.types.name(id)));
            }
        })
    }

    fn definition(&mut self, name: &str, id: Id) -> Result<String> {
        let layouts = self.layouts(id)?;
        let size = number(layouts.each_ref().map(|it| it.size));
        let align = number(layouts.each_ref().map(|it| it.align));
        let check = format!("rt::check_layout::<{name}>({size}, {align});");
        let path = match self.types.get(id).clone() {
            Type::Named(path, _) => path,
            Type::Simd(lane, count) => {
                if layouts.iter().any(|it| it.align != layouts[0].align) {
                    return Err("a vector's alignment depends on the target".into());
                }
                return Ok(format!(
                    "#[derive(Clone, Copy)]\n#[repr(C, align({align}))]\npub struct {name}(pub [{}; {count}]);\nconst _: () = {{ {check} }};\n",
                    self.ty(lane)?
                ));
            }
            _ => return Err("it has no fields".into()),
        };
        let variants = self.types.variants(id)?;
        let mut names = Vec::new();
        for fields in variants {
            let fields: Result<Vec<String>> = fields.iter().map(|&it| self.ty(it)).collect();
            names.push(fields?);
        }
        let repr = &self.unit.program.source.definitions[&path].repr;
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
                let offset = number(layouts.each_ref().map(|it| it.offsets[0][index]));
                let _ = write!(
                    checks,
                    " assert!(core::mem::offset_of!({name}, f{index}) == {offset});"
                );
            }
            return Ok(format!("{text}}}\nconst _: () = {{ {checks} }};\n"));
        }

        let blob = blob(&layouts, self.sharing.has_pointer(id)?)?;
        let mut text = format!(
            "#[derive(Clone, Copy)]\n#[repr(transparent)]\npub struct {name}({blob});\nconst _: () = {{ {check} }};\n\nimpl {name} {{\n"
        );
        for (variant, fields) in names.iter().enumerate() {
            let parameters: Vec<String> = fields
                .iter()
                .enumerate()
                .map(|(index, ty)| format!("f{index}: {ty}"))
                .collect();
            let body = by_layout(layouts.each_ref().map(|it| writes(it, variant)));
            let _ = writeln!(
                text,
                "    #[inline(always)]\n    pub const unsafe fn v{variant}({}) -> Self {{\n        \
                 let mut it = rt::uninit::<Self>();\n        let start = (&raw mut it).cast::<u8>();\n        {}\n        it\n    }}\n",
                parameters.join(", "),
                body
            );
        }
        let read = by_layout(Abi::ALL.map(|abi| reads(&layouts[abi as usize], abi.width())));
        let _ = writeln!(
            text,
            "}}\n\nimpl rt::Enum for {name} {{\n    #[inline(always)]\n    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {{\n        {}\n    }}\n}}",
            read
        );
        Ok(text)
    }
}

/// Layout constants in the order of [`Abi::ALL`]. Most are the same everywhere.
pub fn number([narrow4, narrow8, wide]: [u64; 3]) -> String {
    if narrow4 != narrow8 {
        format!("const {{ rt::pick_layout({narrow4}, {narrow8}, {wide}) }}")
    } else if narrow8 == wide {
        wide.to_string()
    } else {
        format!("const {{ rt::pick({narrow8}, {wide}) }}")
    }
}

pub(crate) fn by_layout([narrow4, narrow8, wide]: [String; 3]) -> String {
    if narrow4 == narrow8 && narrow8 == wide {
        return wide;
    }
    let narrow = if narrow4 == narrow8 {
        narrow8
    } else if narrow8 == wide {
        return format!("if const {{ align_of::<u64>() == 4 }} {{ {narrow4} }} else {{ {wide} }}");
    } else {
        format!("if const {{ align_of::<u64>() == 4 }} {{ {narrow4} }} else {{ {narrow8} }}")
    };
    format!("if const {{ size_of::<usize>() == 4 }} {{ {narrow} }} else {{ {wide} }}")
}

/// The alignment of the last of `large_units!` in `rt.rs`.
const MAX_BLOB_ALIGN: u64 = 4096;

/// Bytes of a type's size and alignment. LLVM has to see a pointer as one, and copies integers better.
fn blob(layouts: &[Rc<Layout>; 3], has_pointer: bool) -> Result<String> {
    let most = layouts.iter().map(|it| it.align).max().unwrap_or(1);
    if most > MAX_BLOB_ALIGN {
        return Err(format!(
            "no translation for bytes that are aligned to {most}, which is more than {MAX_BLOB_ALIGN}"
        ));
    }
    let align = number(layouts.each_ref().map(|it| it.align));
    let count = number(layouts.each_ref().map(|it| it.size / it.align));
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
