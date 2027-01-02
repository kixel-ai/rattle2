//! One program as several modules of LLVM, its codegen units, so that as many processes can make objects of them at once.
//!
//! Each function, table and static is in one unit. Another that uses it has a declaration, for which it is no longer `internal` but
//! `hidden`: the linker finds it, and no other library does. The names are the numbers that the program gives its items, after a tag of
//! the program's own, so that several programs can be in one image.
//!
//! Before ThinLTO, LLVM doesn't see into another unit, so each also has a copy
//! of the small functions of others that it calls, and of those that they call.
//! Optimized multi-unit builds now emit summary bitcode and let ThinLTO see all
//! units. The copies remain as a cheap pre-link inlining hint and for the
//! independent `Lto::None` path.

use crate::emit::{Definition, Emitter, Symbol, lowered};
use crate::tools::{self, Image, check_level, run_within, save};
use crate::{Lto, Module, NativeOptions, Options, Request, Scalarized, symbol, whole};
use rattle_ir::marks;
use rattle_ir::syntax::Inline;
use rattle_ir::types::{Id, Result, Types};
use rattle_lower::mono::{FuncKind, Item, MonoProgram, MonoSignature, VTableId, ValidatedUnit};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

/// The most statements of a function that other units have a copy of. Five programs of `mir2llvm/bench` in 64 units at -O3 on ARM64
/// Linux took 2.0 to 12.7 times as long as in one without any copies, 1.0 to 1.2 times with these, and 1.2 to 3.8 with half as many
/// statements. Twice as many made none but one more than 4% faster, for a tenth to twice as much text.
const SMALL: usize = 64;

/// How many statements an item has, or arms.
fn statements(program: &MonoProgram, it: Item) -> usize {
    match it {
        Item::Function(id) => {
            let own = &program[id];
            let mut count = 0;
            if let (FuncKind::Body, Ok(body)) = (&own.kind, &own.source.body) {
                marks::walk(body, &mut |_| count += 1);
            }
            count
        }
        Item::Dispatch(id) => program[id].arms.as_ref().map_or(0, Vec::len),
        Item::Static(_) | Item::ThreadLocal(_) => 0,
    }
}

/// Precomputes statement/arm counts once for every item in `program`.
fn statement_counts(program: &MonoProgram) -> HashMap<Item, usize> {
    let mut counts = HashMap::with_capacity(program.items.len());
    for &it in &program.items {
        counts.insert(it, statements(program, it));
    }
    counts
}

/// Whether a unit that uses this gets a copy.
fn is_small(program: &MonoProgram, counts: &HashMap<Item, usize>, it: Item) -> bool {
    let may_inline = match it {
        Item::Function(id) => {
            let hint = program[id].source.hint;
            !hint.is_cold && hint.inline != Some(Inline::Never)
        }
        Item::Dispatch(_) => true,
        // A copy would be another place.
        Item::Static(_) | Item::ThreadLocal(_) => false,
    };
    may_inline && counts.get(&it).copied().unwrap_or(0) <= SMALL
}

/// Bounds parallel CGU emission to the ambient host budget (`QUEST_WORKERS` / `SNEK_JOBS` /
/// `CARGO_BUILD_JOBS`), never exceeding `available_parallelism` or `work`.
fn emit_workers(work: usize) -> usize {
    if work <= 1 {
        return 1;
    }
    let env_usize = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|&v| v > 0)
    };
    let available = std::thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let budget = if let Some(explicit) = env_usize("SNEK_JOBS") {
        explicit
    } else {
        let mut limit = available.min(16);
        for name in ["QUEST_WORKERS", "CARGO_BUILD_JOBS"] {
            if let Some(cap) = env_usize(name) {
                limit = limit.min(cap);
            }
        }
        limit
    };
    budget.min(work).max(1)
}

/// Splits the items by weight, so that each unit takes LLVM about as long. The order is that of their paths, which puts a crate's
/// modules together, and a generic function's copies too. It is the same each time.
fn split(
    program: &MonoProgram,
    counts: &HashMap<Item, usize>,
    count: NonZeroUsize,
) -> Vec<Vec<Item>> {
    let mut items: Vec<(&str, Item, usize)> = Vec::with_capacity(program.items.len());
    for &it in &program.items {
        let path = match it {
            Item::Function(id) => program[id].path,
            Item::Dispatch(id) => program[id].dispatch.trait_name.as_str(),
            Item::Static(id) => program[id].path,
            Item::ThreadLocal(id) => program[id].path,
        };
        let weight = counts.get(&it).copied().unwrap_or(0) + 1;
        items.push((path, it, weight));
    }
    items.sort_unstable();
    let count = count.get();
    let total: usize = items.iter().map(|it| it.2).sum();
    let mut units = vec![Vec::new(); count];
    let mut before = 0;
    for (_, it, weight) in items {
        // It is less than `count`, as `before` is less than `total`.
        units[(before as u128 * count as u128 / total as u128) as usize].push(it);
        before += weight;
    }
    units
}

/// Pre-emitted small callee shared across all CGUs when debug metadata is disabled.
struct CachedSmall {
    definition: Definition,
    uses: BTreeSet<Symbol>,
    imported: BTreeMap<String, String>,
    needs_wide: bool,
    scalarized: BTreeSet<Scalarized>,
}

type SmallCache = HashMap<Item, Result<CachedSmall>>;

fn pre_emit_small(
    own: &ValidatedUnit,
    request: &Request,
    options: &Options,
    image: Image,
    tag: &str,
    counts: &HashMap<Item, usize>,
    max_workers: usize,
) -> SmallCache {
    let small: Vec<Item> = own
        .program
        .items
        .iter()
        .copied()
        .filter(|&it| is_small(&own.program, counts, it))
        .collect();
    if small.is_empty() {
        return HashMap::new();
    }
    let workers = max_workers.min(small.len()).max(1);
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(Item, Result<CachedSmall>)>> =
        Mutex::new(Vec::with_capacity(small.len()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let small = &small;
            let next = &next;
            let results = &results;
            scope.spawn(move || {
                let mut emitter = Emitter::new(own, request, options, image);
                emitter.tag = tag.to_owned();
                let mut local = Vec::new();
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&it) = small.get(index) else {
                        break;
                    };
                    emitter.uses.take();
                    emitter.imported.clear();
                    emitter.needs_wide = false;
                    emitter.scalarized.clear();
                    let entry = emitter.write(it).map(|definition| CachedSmall {
                        definition,
                        uses: emitter.uses.take(),
                        imported: std::mem::take(&mut emitter.imported),
                        needs_wide: std::mem::take(&mut emitter.needs_wide),
                        scalarized: std::mem::take(&mut emitter.scalarized),
                    });
                    local.push((it, entry));
                }
                results
                    .lock()
                    .unwrap_or_else(|it| it.into_inner())
                    .extend(local);
            });
        }
    });
    results
        .into_inner()
        .unwrap_or_else(|it| it.into_inner())
        .into_iter()
        .collect()
}

/// The items of a unit, and what they use.
struct Unit {
    /// The module without them.
    module: Module,
    texts: Vec<(Symbol, Definition)>,
    /// The functions of other units that this has a copy of, and the text of those.
    copied: BTreeSet<Symbol>,
    copies: String,
    /// All that the texts and the copies name.
    uses: BTreeSet<Symbol>,
}

/// What tells the names of a program's units from those of another in the same image. Two programs can't be there with one public name,
/// so the names that C calls tell them apart. It is the same each time.
fn tag(request: &Request, main: Option<&str>) -> String {
    let bound = request.binding.iter().flat_map(|it| it.exports.values());
    let exports = request.exports.iter().map(|it| symbol(it));
    let names: BTreeSet<String> = exports.chain(bound.cloned()).collect();
    let parts: Vec<String> = main.map(String::from).into_iter().chain(names).collect();
    let hash = rattle_ir::proof::hash_of_parts(&parts);
    format!("p{}.", &hash[..16])
}

/// Writes this many modules. The first has the functions that C calls. A unit can be empty.
pub fn emit(
    types: Types,
    request: &Request,
    options: &Options,
    count: NonZeroUsize,
) -> Result<Vec<Module>> {
    emit_program(types, request, options, count, None)
}

pub(crate) fn emit_program(
    types: Types,
    request: &Request,
    options: &Options,
    count: NonZeroUsize,
    main: Option<&str>,
) -> Result<Vec<Module>> {
    emit_program_with_workers(
        types,
        request,
        options,
        count,
        main,
        emit_workers(usize::MAX),
    )
}

fn emit_program_with_workers(
    types: Types,
    request: &Request,
    options: &Options,
    count: NonZeroUsize,
    main: Option<&str>,
    max_workers: usize,
) -> Result<Vec<Module>> {
    let own = &lowered(types, request, main)?;
    let image = Image::of(main);
    let unit_tag = tag(request, main);
    let counts = statement_counts(&own.program);
    let partitioned = split(&own.program, &counts, count);
    // Pre-emit small callees once across all CGUs when debug metadata is off (debug IDs are per-unit).
    let small_cache = (!options.has_debug() && count.get() > 1).then(|| {
        pre_emit_small(
            own,
            request,
            options,
            image,
            &unit_tag,
            &counts,
            max_workers,
        )
    });

    let emit_one = |index: usize, items: &[Item], emitter: &mut Emitter| -> Result<Unit> {
        let mut exports = String::new();
        if index == 0 {
            exports = emitter.exports(request)?;
            // Register the calls from C before finding shared symbols, just like ordinary exports.
            if let Some(path) = main {
                exports += &emitter.hosted_entry(path)?;
            }
        }
        let mut texts = Vec::with_capacity(items.len());
        for &it in items {
            if let Some(cached) = small_cache.as_ref().and_then(|cache| cache.get(&it)) {
                let entry = cached.as_ref().map_err(Clone::clone)?;
                emitter.uses.borrow_mut().extend(entry.uses.iter().copied());
                emitter.merge_imported(&entry.imported)?;
                emitter.needs_wide |= entry.needs_wide;
                emitter.scalarized.extend(entry.scalarized.iter().cloned());
                texts.push((Symbol::Item(it), entry.definition.clone()));
            } else {
                texts.push((Symbol::Item(it), emitter.write(it)?));
            }
        }
        let scalarized = std::mem::take(&mut emitter.scalarized);
        let (copied, copies) = emitter.copies(items, &counts, small_cache.as_ref())?;
        // Only the unit whose function it is reports it.
        emitter.scalarized = scalarized;
        Ok(Unit {
            module: emitter.module([&exports, "", ""]),
            texts,
            copied,
            copies,
            uses: emitter.uses.take(),
        })
    };

    let workers = max_workers.min(partitioned.len()).max(1);
    let mut units = if workers <= 1 {
        let mut emitter = Emitter::new(own, request, options, image);
        emitter.tag = unit_tag.clone();
        let mut out = Vec::with_capacity(partitioned.len());
        for (index, items) in partitioned.iter().enumerate() {
            out.push(emit_one(index, items, &mut emitter)?);
        }
        emitter.check_whole()?;
        out
    } else {
        let next = AtomicUsize::new(0);
        let done: Mutex<BTreeMap<usize, Result<Unit>>> = Mutex::new(BTreeMap::new());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                let partitioned = &partitioned;
                let next = &next;
                let done = &done;
                let unit_tag = &unit_tag;
                scope.spawn(move || {
                    let mut emitter = Emitter::new(own, request, options, image);
                    emitter.tag = unit_tag.clone();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(items) = partitioned.get(index) else {
                            return;
                        };
                        let made = emit_one(index, items, &mut emitter);
                        if made.is_err() {
                            // Reset per-unit state on error so subsequent units stay isolated.
                            emitter = Emitter::new(own, request, options, image);
                            emitter.tag = unit_tag.clone();
                        }
                        done.lock()
                            .unwrap_or_else(|it| it.into_inner())
                            .insert(index, made);
                    }
                });
            }
        });
        let done = done.into_inner().unwrap_or_else(|it| it.into_inner());
        let units: Vec<Unit> = done.into_values().collect::<Result<_>>()?;
        let checker = Emitter::new(own, request, options, image);
        checker.check_whole()?;
        units
    };

    // Each table goes with the first unit that uses it.
    let mut homes: BTreeMap<VTableId, usize> = BTreeMap::new();
    let mut shared = BTreeSet::new();
    for (index, unit) in units.iter_mut().enumerate() {
        for (own, _) in &unit.texts {
            unit.uses.remove(own);
        }
        for &it in &unit.uses {
            let is_own = match it {
                Symbol::Item(_) => false,
                Symbol::Table(id) => *homes.entry(id).or_insert(index) == index,
            };
            if !is_own {
                shared.insert(it);
            }
        }
    }

    let assemble = |index: usize, unit: Unit, emitter: &mut Emitter| -> Result<Module> {
        let mut module = unit.module;
        for (it, text) in unit.texts {
            module.text += &text.linked(match shared.contains(&it) {
                true => "hidden",
                false => "internal",
            });
        }
        module.text += &unit.copies;
        module.text += "\n";
        for &it in unit.uses.difference(&unit.copied) {
            module.text += &match it {
                Symbol::Item(it) => emitter.declaration(it)?,
                // LLVM may read another unit's too.
                Symbol::Table(id) => emitter.table_text(
                    id,
                    match (homes.get(&id) == Some(&index), shared.contains(&it)) {
                        (true, false) => "internal",
                        (true, true) => "hidden",
                        (false, _) => COPY,
                    },
                )?,
            };
        }
        Ok(module)
    };

    let assemble_workers = max_workers.min(units.len()).max(1);
    if assemble_workers <= 1 {
        let mut emitter = Emitter::new(own, request, options, image);
        emitter.tag = unit_tag;
        let mut modules = Vec::with_capacity(units.len());
        for (index, unit) in units.into_iter().enumerate() {
            modules.push(assemble(index, unit, &mut emitter)?);
        }
        Ok(modules)
    } else {
        let indexed: Mutex<std::iter::Enumerate<std::vec::IntoIter<Unit>>> =
            Mutex::new(units.into_iter().enumerate());
        let done: Mutex<BTreeMap<usize, Result<Module>>> = Mutex::new(BTreeMap::new());
        std::thread::scope(|scope| {
            for _ in 0..assemble_workers {
                let indexed = &indexed;
                let done = &done;
                let unit_tag = &unit_tag;
                scope.spawn(move || {
                    let mut emitter = Emitter::new(own, request, options, image);
                    emitter.tag = unit_tag.clone();
                    loop {
                        let next = indexed.lock().unwrap_or_else(|it| it.into_inner()).next();
                        let Some((index, unit)) = next else {
                            return;
                        };
                        let made = assemble(index, unit, &mut emitter);
                        done.lock()
                            .unwrap_or_else(|it| it.into_inner())
                            .insert(index, made);
                    }
                });
            }
        });
        let done = done.into_inner().unwrap_or_else(|it| it.into_inner());
        done.into_values().collect()
    }
}

/// How a unit has what another unit defines, for LLVM to read and never to write out.
const COPY: &str = "available_externally hidden";

impl Emitter<'_> {
    /// Copies of the small functions that the code so far uses and that aren't in this unit, and of those that they use.
    fn copies(
        &mut self,
        own: &[Item],
        counts: &HashMap<Item, usize>,
        small_cache: Option<&SmallCache>,
    ) -> Result<(BTreeSet<Symbol>, String)> {
        let own: BTreeSet<Symbol> = own.iter().copied().map(Symbol::Item).collect();
        let (mut copied, mut text) = (BTreeSet::new(), String::new());
        loop {
            let uses = self.uses.borrow();
            let next: Vec<Item> = uses
                .iter()
                .filter(|it| !own.contains(it) && !copied.contains(*it))
                .filter_map(|it| match it {
                    Symbol::Item(it) if is_small(&self.unit.program, counts, *it) => Some(*it),
                    _ => None,
                })
                .collect();
            drop(uses);
            if next.is_empty() {
                return Ok((copied, text));
            }
            for it in next {
                copied.insert(Symbol::Item(it));
                if let Some(cached) = small_cache.and_then(|cache| cache.get(&it)) {
                    let entry = cached.as_ref().map_err(Clone::clone)?;
                    self.uses.borrow_mut().extend(entry.uses.iter().copied());
                    self.merge_imported(&entry.imported)?;
                    self.needs_wide |= entry.needs_wide;
                    text += &entry.definition.linked(COPY);
                } else {
                    text += &self.write(it)?.linked(COPY);
                }
            }
        }
    }

    /// What stands for an item in a unit that only uses it.
    fn declaration(&mut self, it: Item) -> Result<String> {
        let program = &self.unit.program;
        Ok(match it {
            Item::Function(id) => {
                let own = program[id].signature.as_ref().map_err(Clone::clone)?;
                let MonoSignature { parameters, result } = own;
                self.declared(&self.internal(id), &[], parameters, *result)?
            }
            Item::Dispatch(id) => {
                let (parameters, result) = self.dispatched(id);
                let name = self.dispatch_name(id);
                self.declared(&name, &["ptr"], parameters, result)?
            }
            Item::Static(id) => {
                let layout = self.layout(program[id].ty.clone()?)?;
                format!(
                    "{} = external hidden global [{} x i8], align {}\n",
                    self.static_name(id),
                    layout.size,
                    layout.align
                )
            }
            Item::ThreadLocal(id) => {
                let layout = self.layout(program[id].ty.clone()?)?;
                format!(
                    "{} = external hidden thread_local global [{} x i8], align {}\n",
                    self.thread_local_name(id),
                    layout.size,
                    layout.align
                )
            }
        })
    }

    fn declared(
        &mut self,
        name: &str,
        first: &[&str],
        parameters: &[Id],
        result: Id,
    ) -> Result<String> {
        let own = self.signature(parameters, result)?;
        let types: Vec<&str> = first
            .iter()
            .copied()
            .chain(own.parameters.iter().map(String::as_str))
            .collect();
        let (result, types) = (own.result, types.join(", "));
        Ok(format!(
            "declare hidden fastcc {result} @{name}({types}) #0\n"
        ))
    }
}

/// Makes an object of each module, this many at a time, in this folder. LLVM's programs have to be the pinned ones, and each may
/// take no longer than the limit. The options have to be those of the translation.
pub fn objects(
    modules: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let lto = Lto::fitting(level, modules.len(), options);
    objects_with_lto(modules, folder, level, options, jobs, limit, lto)
}

/// Makes objects of the modules, optionally combining optimized multi-CGU
/// bitcode with ThinLTO. `-O0` and sanitized builds always remain on the
/// independent object path because ThinLTO would move the validation boundary.
pub fn objects_with_lto(
    modules: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
    lto: Lto,
) -> Result<Vec<PathBuf>> {
    check_build(modules, level, options, Image::Library, lto)?;
    std::fs::create_dir_all(folder).map_err(|it| format!("{}: {it}", folder.display()))?;
    match lto {
        Lto::Thin => {
            let parts = bitcode(modules, folder, level, options, jobs, limit)?;
            let object = folder.join("thinlto.o");
            whole::thinlto(&parts, options.target(), jobs.get(), level, &object, limit)
        }
        Lto::None => independent(modules, folder, level, options, jobs, limit),
    }
}

/// Refuses what no way to compile takes, before any of it runs.
pub(crate) fn check_build(
    modules: &[Module],
    level: u32,
    options: &NativeOptions,
    image: Image,
    lto: Lto,
) -> Result<()> {
    check_level(level)?;
    modules.iter().try_for_each(|it| it.check(options, image))?;
    match lto == Lto::Thin && Lto::fitting(level, modules.len(), options) != Lto::Thin {
        true => {
            Err("ThinLTO requires an optimized, unsanitized build with more than one unit".into())
        }
        false => Ok(()),
    }
}

/// An object of each module, by itself.
pub(crate) fn independent(
    modules: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let passes = tools::pipeline(level, options);
    each(modules, jobs, |index, module| {
        let mut input = save(folder.join(format!("unit{index}.ll")), &module.text)?;
        let output = input.with_extension("o");
        if !passes.is_empty() {
            let better = input.with_extension("bc");
            run_within(&mut tools::passes(&passes, &input, &better), limit)?;
            input = better;
        }
        run_within(&mut tools::llc(&input, level, &output), limit)?;
        Ok(output)
    })
}

/// Emits optimized bitcode for each module. The files are kept in `folder` so
/// ThinLTO can read their summaries and diagnostics can inspect the exact
/// pre-link inputs.
pub(crate) fn bitcode(
    modules: &[Module],
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    jobs: NonZeroUsize,
    limit: Duration,
) -> Result<Vec<PathBuf>> {
    let passes = tools::pipeline(level, options);
    if passes.is_empty() {
        return Err("ThinLTO bitcode has no LLVM optimization pipeline".into());
    }
    each(modules, jobs, |index, module| {
        let input = save(folder.join(format!("unit{index}.ll")), &module.text)?;
        let output = input.with_extension("bc");
        run_within(&mut tools::thinlto_passes(&passes, &input, &output), limit)?;
        Ok(output)
    })
}

/// Makes a file of each module, this many at a time, and starts no more once one fails.
fn each(
    modules: &[Module],
    jobs: NonZeroUsize,
    make: impl Fn(usize, &Module) -> Result<PathBuf> + Sync,
) -> Result<Vec<PathBuf>> {
    let (next, has_failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let done = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs.get().min(modules.len()) {
            scope.spawn(|| {
                while !has_failed.load(Ordering::Relaxed) {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(module) = modules.get(index) else {
                        return;
                    };
                    let made = make(index, module);
                    has_failed.fetch_or(made.is_err(), Ordering::Relaxed);
                    let mut done = done.lock().unwrap_or_else(|it| it.into_inner());
                    done.insert(index, made);
                }
            });
        }
    });
    let done = done.into_inner().unwrap_or_else(|it| it.into_inner());
    done.into_values().collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::NativeTarget;
    use rattle_ir::pkg;

    #[test]
    fn parallel_units_match_single_worker_byte_for_byte() {
        let json = std::fs::read("tests/shims/example.json").expect("example hosted json");
        let program = pkg::hosted(&json).expect("hosted program");
        let exports = vec!["hosted_example::run".to_string()];
        let request = Request {
            exports: &exports,
            ..Request::default()
        };
        for has_debug in [false, true] {
            let native = NativeOptions {
                has_debug,
                ..NativeOptions::new(NativeTarget::LinuxArm64)
            };
            let options = Options::from(&native);
            for count in [1, 4, 16, 64] {
                let count = NonZeroUsize::new(count).expect("nonzero");
                let serial = emit_program_with_workers(
                    Types::new(&program),
                    &request,
                    &options,
                    count,
                    None,
                    1,
                )
                .expect("serial");
                let parallel = emit_program_with_workers(
                    Types::new(&program),
                    &request,
                    &options,
                    count,
                    None,
                    8,
                )
                .expect("parallel");
                assert_eq!(serial.len(), parallel.len());
                for (index, (a, b)) in serial.iter().zip(parallel.iter()).enumerate() {
                    assert_eq!(
                        a.text, b.text,
                        "mismatch in unit {index} (count={count}, has_debug={has_debug})"
                    );
                    assert_eq!(a.needs_wide, b.needs_wide);
                    assert_eq!(a.scalarized, b.scalarized);
                }
            }
        }
    }
}
