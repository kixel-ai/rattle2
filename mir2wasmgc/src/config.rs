//! Reads a proven crate, and writes its module. The `[rs]` in a crate's `snek.toml` says what a host gets of it.

use crate::describe::{Describer, Description, borrowed};
use crate::emit::{Emitter, first_of};
use crate::host::{self, Entry, Shared};
use crate::ir;
use crate::module::{self, Export};
use rattle_ir::interface::{self, Interface};
use rattle_ir::pkg::Package;
use rattle_ir::proof::{self, read};
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Program;
use rattle_ir::types::{Result, Types};
use rattle_ir::written::{check, id_of, whole};
use rattle_typed::instead;
use rattle_typed::vars::Part;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;

/// A crate's `snek.toml`. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Debug, Deserialize)]
struct Manifest {
    rs: Option<Rs>,
    js: Option<Js>,
}

#[derive(Debug, Deserialize)]
struct Rs {
    exports: Vec<String>,
}

/// Exports of a web test crate without an `[rs]` section.
#[derive(Debug, Default, Deserialize)]
struct Js {
    #[serde(default)]
    exports: BTreeMap<String, String>,
}

/// A proven crate.
#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub package: Package,
    /// The functions that a host can call.
    pub exports: Vec<String>,
}

impl Source {
    /// The crate in this folder.
    pub fn read(folder: &Path) -> Result<Source> {
        let name = folder.file_name().and_then(|it| it.to_str());
        let config = folder.join("snek.toml");
        let failed = |error: String| format!("{}: {error}", config.display());
        let manifest: Manifest =
            toml::from_str(&read(&config)?).map_err(|error| failed(error.to_string()))?;
        let exports = match (manifest.rs, manifest.js) {
            (Some(rs), _) => rs.exports,
            (None, Some(js)) if !js.exports.is_empty() => js.exports.into_keys().collect(),
            _ => return Err(failed("it has no exports in an [rs] or a [js]".into())),
        };
        let name = name.ok_or("a crate's folder has no name")?;
        Ok(Source {
            name: name.into(),
            exports,
            package: proof::package(folder)?,
        })
    }

    /// The paths a web package exposes, including the facade path of re-exports.
    pub fn public_exports(&self) -> Vec<String> {
        self.exports
            .iter()
            .map(|it| public_path(&self.name, it).unwrap_or_else(|| it.clone()))
            .collect()
    }

    /// Its MIR, whose heap has to be Rattle's own.
    fn program(&self) -> Result<Program> {
        let mut program = self.package.program.clone();
        if !Types::new(&program).has_own_heap() {
            return Err("no translation for a program with an allocator of its own".into());
        }
        instead::put(&mut program)?;
        Ok(program)
    }

    fn module(&self, options: Options, is_described: bool) -> Result<(Vec<u8>, Description)> {
        let program = self.program()?;
        let paths: Vec<&str> = self.exports.iter().map(|it| &**it).collect();
        module_of(
            &program,
            &paths,
            options,
            Some((&self.package.interface, is_described)),
            false,
            &BTreeMap::new(),
        )
    }
}

/// Return the public facade path for an export from another crate.
fn public_path(name: &str, path: &str) -> Option<String> {
    // `slab` historically exposed these dependency items under its own facade path.
    // Keep that one established WebAssembly API while leaving other cross-crate exports
    // at their MIR paths.
    (name == "slab")
        .then(|| path.strip_prefix("slab_store::store::"))
        .flatten()
        .map(|rest| format!("slab::store::{rest}"))
}

/// How to write a module.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Slices that a host lends are arrays of the garbage collector's too, so the module has no linear memory.
    pub is_pure: bool,
    /// Whether destructors that only free memory are left out.
    pub is_optimized: bool,
    /// Whether the module says what each function is a translation of.
    pub has_names: bool,
}

/// What a function's pointers lead to is found through all that it calls, a stack frame for each.
fn on_a_deep_stack<T: Send>(run: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|scope| {
        let deep = std::thread::Builder::new().stack_size(1 << 28);
        let thread = deep.spawn_scoped(scope, run);
        let thread = thread.map_err(|error| format!("can't start a thread: {error}"))?;
        thread
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The module of a crate.
pub fn generate(source: &Source, options: Options) -> Result<Vec<u8>> {
    on_a_deep_stack(|| Ok(source.module(options, false)?.0))
}

/// The module of a crate with functions for a test to make and read all that the exports take and give, and what those are, as
/// JSON.
pub fn describe(source: &Source, options: Options) -> Result<(Vec<u8>, String)> {
    on_a_deep_stack(|| {
        let (module, description) = source.module(options, true)?;
        let json = serde_json::to_string(&description).map_err(|error| error.to_string())?;
        Ok((module, json))
    })
}

/// Translates the functions at these paths. Tests want this, for MIR of their own.
pub fn translate(program: &Program, entries: &[&str], options: Options) -> Result<Vec<u8>> {
    on_a_deep_stack(|| Ok(module_of(program, entries, options, None, false, &BTreeMap::new())?.0))
}

/// The owner of the function at a path, if it is a method, and its name.
fn named(path: &str) -> (Option<&str>, &str) {
    let mut parts = path.rsplit("::");
    let last = parts.next().unwrap_or(path);
    (parts.next().and_then(|it| it.strip_prefix("impl-")), last)
}

/// The name of an export: its path but for the crate, with a `_` for all that a name can't have.
fn name_of(path: &str) -> String {
    let name = match named(path) {
        (Some(owner), last) => format!("{owner}_{last}"),
        (None, last) => last.to_string(),
    };
    name.replace(|it: char| !it.is_ascii_alphanumeric(), "_")
}

/// The types that a function's signature has: those of its parameters, and then its result's.
fn surfaces(interface: &Interface, path: &str) -> Result<Vec<Surface>> {
    let signature = interface.functions.get(path);
    let signature =
        signature.ok_or_else(|| format!("{path} isn't a public function of the crate"))?;
    check(signature, false)?;
    let owner = signature.owner.as_ref().map(|it| &it.ty);
    let mut all = Vec::new();
    if let Some(it) = &signature.receiver {
        all.push(Surface::read(it, owner)?);
    }
    let read = |it: &interface::Type| whole(it, |it| Surface::read(it, owner));
    for it in &signature.parameters {
        all.push(read(&it.ty)?);
    }
    all.push(read(&signature.result)?);
    Ok(all)
}

/// Which part of a signature this is, where the result comes after so many parameters.
fn part(index: usize, parameters: usize) -> Part {
    match index < parameters {
        true => Part::Parameter(index),
        false => Part::Result,
    }
}

/// The module, and what a test wants to know of it if `is_described`.
fn module_of(
    program: &Program,
    paths: &[&str],
    options: Options,
    interface: Option<(&Interface, bool)>,
    web: bool,
    aliases: &BTreeMap<String, String>,
) -> Result<(Vec<u8>, Description)> {
    let mut types = Types::new(program);
    let mut emitter = Emitter::new(&mut types, !options.is_pure, options.is_optimized);
    emitter.host_memory = web;
    let mut shared = Shared::default();
    let mut entries = Vec::new();
    for path in paths {
        let within = |error: String| match error.starts_with("in ") {
            true => error,
            false => format!("in {path}: {error}"),
        };
        let (parameters, result, all) = emitter.scheme(path, &[])?;
        let mut rest = &all[..];
        let mut vars = Vec::new();
        for &ty in parameters.iter().chain([&result]) {
            let (own, more) = first_of(rest, emitter.form(ty)?.pointers)?;
            rest = more;
            vars.push(own.to_vec());
        }
        let mut own = Vec::new();
        if let Some((interface, _)) = interface {
            own = surfaces(interface, path).map_err(within)?;
            if own.len() != vars.len() {
                return Err(within("its MIR has other parameters".into()));
            }
            let given = parameters.iter().chain([&result]).zip(&vars).zip(&own);
            for (index, ((&ty, vars), surface)) in given.enumerate() {
                emitter.says(&(*path).into(), part(index, parameters.len()));
                // A slice by itself can be on either heap.
                if host::lent(&mut emitter, ty)?.is_none() {
                    let bound = shared.bind(&mut emitter, interface, surface, ty, vars);
                    bound.map_err(within)?;
                }
            }
        }
        entries.push(Entry {
            path: path.to_string(),
            name: if web {
                aliases
                    .get(*path)
                    .map(String::as_str)
                    .unwrap_or(path)
                    .to_string()
            } else {
                name_of(path)
            },
            parameters,
            result,
            vars,
            surfaces: own,
        });
    }
    let mut known = HashMap::new();
    for it in &entries {
        if web {
            // The only pointers into host memory are slices lent directly for one call.
            // Anything a handle can keep (including a borrowed result) stays on the GC heap.
            for (i, vars) in it.vars.iter().enumerate() {
                let surface = &it.surfaces[i];
                if i < it.parameters.len() {
                    if let Surface::Reference {
                        target,
                        is_mut: false,
                        ..
                    } = surface
                    {
                        let target = id_of(emitter.types, target)?;
                        if emitter.can_change(target) {
                            return Err(format!(
                                "in {}: no web binding for shared reference to `{}` that can change",
                                it.path,
                                surface.rust()
                            ));
                        }
                    }
                    web_argument(surface).map_err(|err| format!("in {}: {err}", it.path))?;
                } else if borrowed_list(surface) {
                    return Err(format!(
                        "in {}: no web binding for a returned container of borrowed slices",
                        it.path
                    ));
                } else if surface.has_reference() {
                    return Err(format!(
                        "in {}: no web binding for a returned reference",
                        it.path
                    ));
                }
                let direct = i < it.parameters.len()
                    && matches!(&it.surfaces[i], Surface::Slice { .. } | Surface::Str { .. })
                    && host::lent(&mut emitter, it.parameters[i])?.is_some();
                if !direct {
                    for &var in vars {
                        emitter.is_on(var, crate::shape::Unit::Collected)?;
                    }
                }
            }
        }
        let function: Rc<str> = it.path.as_str().into();
        let given = it.parameters.iter().chain([&it.result]).zip(&it.vars);
        for (index, (&ty, vars)) in given.enumerate() {
            emitter.says(&function, part(index, it.parameters.len()));
            emitter.lead_by_type(ty, vars, &mut known)?;
        }
    }
    for it in &entries {
        it.lend(&mut emitter)?;
    }
    emitter.vars.say(None);
    emitter.vars.settle();
    let mut functions = Vec::new();
    for it in &entries {
        let vars = it.vars.concat();
        functions.push(emitter.function(&(it.path.clone(), Vec::new()), &vars));
    }
    emitter.finish()?;
    emitter.is_final = true;
    let mut exports = Vec::new();
    for (it, inner) in entries.iter().zip(functions) {
        let within = |error: String| format!("in the shell of {}: {error}", it.path);
        exports.push(Export {
            name: it.name.clone(),
            function: it.shell(&mut emitter, inner).map_err(within)?,
        });
    }
    if options.is_pure {
        exports.extend(host::arrays(&mut emitter, &entries)?);
    }
    let mut description = Description::default();
    if let Some((interface, true)) = interface {
        let mut describer = Describer::new(interface);
        for it in &entries {
            let call = match named(&it.path) {
                (Some(owner), last) => format!("{owner}::{last}"),
                (None, last) => last.to_string(),
            };
            let given = describer.function(&mut emitter, it, call);
            given.map_err(|error| format!("in what {} takes: {error}", it.path))?;
        }
        exports.append(&mut describer.exports);
        description = describer.description;
    }
    emitter.functions.iter_mut().for_each(ir::tidy);
    if web && !emitter.data.is_empty() {
        return Err("a static would be writable through the host's linear memory".into());
    }
    let module = module::write(emitter, &exports, options.has_names)?;
    Ok((module, description))
}

// A list whose elements borrow can retain a pointer into a directly lent region.
fn borrowed_list(surface: &Surface) -> bool {
    match surface {
        Surface::Vec(element) | Surface::Slice { element, .. } => {
            borrowed(element) || borrowed_list(element)
        }
        _ => surface.parts().into_iter().any(borrowed_list),
    }
}

// A mutable object may not store a reference to another argument. The binding does
// not track such changes of lifetime inside an existing handle.
fn web_argument(surface: &Surface) -> Result<()> {
    let supported = match surface {
        Surface::Reference { target, .. } => !crate::describe::borrowed(target),
        Surface::Slice {
            element, is_mut, ..
        } => match &**element {
            Surface::Scalar(name) => name == "u8",
            Surface::Named { .. } => !is_mut,
            _ if borrowed(element) => false,
            _ => false,
        },
        Surface::Vec(element) if borrowed(element) => false,
        _ => {
            for part in surface.parts() {
                web_argument(part)?;
            }
            !surface.has_reference()
        }
    };
    if !supported {
        return Err(format!("no web binding for `{}`", surface.rust()));
    }
    Ok(())
}

/// Link before inference, so shared values have one representation and one heap. A module's
/// export names are full paths, since different crates routinely export e.g. `read`.
pub fn web(sources: Vec<Source>) -> Result<(Vec<u8>, Description)> {
    on_a_deep_stack(move || {
        for source in &sources {
            if !Types::new(&source.package.program).has_own_heap() {
                return Err(format!("{} has its own allocator", source.name));
            }
        }
        let mut all_aliases = BTreeMap::new();
        let mut programs = sources.into_iter();
        let mut all = programs.next().ok_or("no crate for the web package")?;
        for export in &all.exports {
            if let Some(public) = public_path(&all.name, export) {
                all_aliases.insert(export.clone(), public);
            }
        }
        for source in programs {
            all.package.program.join(source.package.program)?;
            all.package.interface.join(source.package.interface)?;
            for export in &source.exports {
                if let Some(public) = public_path(&source.name, export) {
                    all_aliases.insert(export.clone(), public);
                }
            }
            all.exports.extend(source.exports);
        }
        all.exports.sort();
        all.exports.dedup();
        let paths: Vec<_> = all.exports.iter().map(String::as_str).collect();
        let options = Options {
            is_optimized: true,
            ..Options::default()
        };
        module_of(
            &all.program()?,
            &paths,
            options,
            Some((&all.package.interface, true)),
            true,
            &all_aliases,
        )
    })
}
