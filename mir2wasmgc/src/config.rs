//! Reads a proven crate, and writes its module. The `[rs]` in a crate's `snek.toml` says what a host gets of it.

use crate::describe::{Describer, Description};
use crate::emit::Emitter;
use crate::host::{self, Entry, Shared};
use crate::ir;
use crate::module::{self, Export};
use rattle_ir::interface::{self, Interface, Written};
use rattle_ir::parse;
use rattle_ir::proof::{self, read};
use rattle_ir::surface::Surface;
use rattle_ir::syntax::Program;
use rattle_ir::typed::instead;
use rattle_ir::typed::written::{check, whole};
use rattle_ir::types::{Result, Types};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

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

/// The exports of a crate that has no `[rs]`, as one that is only a test of `mir2js`. Those have names here that this crate gives
/// them too.
#[derive(Debug, Default, Deserialize)]
struct Js {
    #[serde(default)]
    exports: BTreeMap<String, String>,
}

/// A proven crate.
#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub mir: String,
    pub interface: String,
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
        Ok(Source {
            name: name.ok_or("a crate's folder has no name")?.into(),
            exports,
            mir: proof::mir(folder)?,
            interface: proof::interface(folder)?,
        })
    }

    /// Its MIR, whose heap has to be Rattle's own.
    fn program(&self) -> Result<Program> {
        let mut program = parse::parse(&self.mir)?;
        if !Types::new(&program).has_own_heap() {
            return Err("no translation for a program with an allocator of its own".into());
        }
        instead::put(&mut program)?;
        Ok(program)
    }

    fn module(&self, options: Options, is_described: bool) -> Result<(Vec<u8>, Description)> {
        let program = self.program()?;
        let interface = interface::parse(&self.name, &self.interface)?;
        let paths: Vec<&str> = self.exports.iter().map(|it| &**it).collect();
        module_of(&program, &paths, options, Some((&interface, is_described)))
    }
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
pub fn translate(mir: &str, entries: &[&str], options: Options) -> Result<Vec<u8>> {
    on_a_deep_stack(|| {
        let program = parse::parse(mir)?;
        Ok(module_of(&program, entries, options, None)?.0)
    })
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
    let owner = signature
        .owner
        .as_ref()
        .map(|it| Surface::read(&it.ty, None));
    let owner = owner.transpose()?;
    let mut all = Vec::new();
    if let Some(it) = &signature.receiver {
        let start = it.text.strip_suffix("self");
        let start =
            start.ok_or_else(|| format!("no translation for its receiver `{}`", it.text))?;
        let written = Written {
            text: format!("{start}Self"),
            paths: it.paths.clone(),
        };
        all.push(Surface::read(&written, owner.as_ref())?);
    }
    let read = |it: &Written| whole(it, |it| Surface::read(it, owner.as_ref()));
    for it in &signature.parameters {
        all.push(read(&it.ty)?);
    }
    all.push(match &signature.result {
        Some(it) => read(it)?,
        None => Surface::Unit,
    });
    Ok(all)
}

/// The module, and what a test wants to know of it if `is_described`.
fn module_of(
    program: &Program,
    paths: &[&str],
    options: Options,
    interface: Option<(&Interface, bool)>,
) -> Result<(Vec<u8>, Description)> {
    let mut types = Types::new(program);
    let mut emitter = Emitter::new(&mut types, !options.is_pure, options.is_optimized);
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
            let (own, more) = rest.split_at(emitter.form(ty)?.pointers);
            rest = more;
            vars.push(own.to_vec());
        }
        let mut own = Vec::new();
        if let Some((interface, _)) = interface {
            own = surfaces(interface, path).map_err(within)?;
            if own.len() != vars.len() {
                return Err(within("its MIR has other parameters".into()));
            }
            for ((&ty, vars), surface) in parameters.iter().chain([&result]).zip(&vars).zip(&own) {
                // A slice by itself can be on either heap.
                if host::lent(&mut emitter, ty)?.is_none() {
                    let bound = shared.bind(&mut emitter, interface, surface, ty, vars);
                    bound.map_err(within)?;
                }
            }
        }
        entries.push(Entry {
            path: path.to_string(),
            name: name_of(path),
            parameters,
            result,
            vars,
            surfaces: own,
        });
    }
    let mut known = HashMap::new();
    for it in &entries {
        it.lend(&mut emitter)?;
        for (&ty, vars) in it.parameters.iter().chain([&it.result]).zip(&it.vars) {
            emitter.lead_by_type(ty, vars, &mut known)?;
        }
    }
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
    let module = module::write(emitter, &exports, options.has_names)?;
    Ok((module, description))
}
