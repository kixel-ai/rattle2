//! Writes a whole crate's TypeScript, of which the `[js]` in its `snek.toml` says what it leaves out.

use crate::describe::{Describer, Description, Function};
use crate::emit::Emitter;
use crate::runtime;
use rattle_ir::interface::{self, Interface, Signature, Written};
use rattle_ir::parse;
use rattle_ir::proof::{self, read};
use rattle_ir::surface::Surface;
use rattle_ir::types::{Result, Type, Types};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// A crate's `snek.toml`. `snek` has the rest of it, and refuses a key that it doesn't know.
#[derive(Debug, Deserialize)]
struct Manifest {
    js: Option<Js>,
    rs: Option<Rs>,
}

#[derive(Debug, Deserialize)]
struct Js {
    /// Those of the exports of `[rs]` that this can't translate, each with a part of why.
    #[serde(default)]
    refused: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Rs {
    exports: Vec<String>,
}

/// The TypeScript of a crate.
#[derive(Debug)]
pub struct Output {
    /// The files, by their paths in its folder.
    pub files: Vec<(String, String)>,
    /// What the exports take and give, which only tests want.
    pub description: Description,
}

/// The exports of the crate in this folder that its `snek.toml` says to translate, and those that it says are refused, with
/// a part of why.
pub fn exports(folder: &Path) -> Result<(Vec<String>, BTreeMap<String, String>)> {
    let config = folder.join("snek.toml");
    let failed = |error: String| format!("{}: {error}", config.display());
    let manifest: Manifest =
        toml::from_str(&read(&config)?).map_err(|error| failed(error.to_string()))?;
    let js = manifest.js.ok_or_else(|| failed("it has no [js]".into()))?;
    let mut exports = manifest.rs.map(|it| it.exports).unwrap_or_default();
    for it in js.refused.keys() {
        if !exports.contains(it) {
            return Err(failed(format!(
                "[js.refused] has {it}, which [rs] doesn't export"
            )));
        }
    }
    exports.retain(|it| !js.refused.contains_key(it));
    Ok((exports, js.refused))
}

/// Writes the TypeScript of the crate in this folder.
pub fn write(folder: &Path, out: &Path, is_debug: bool) -> Result<()> {
    let failed = |error| format!("{}: {error}", folder.display());
    let (exports, _) = exports(folder)?;
    let (mir, interface) = (proof::mir(folder)?, proof::interface(folder)?);
    let output = generate(&mir, &interface, &exports, is_debug).map_err(failed)?;
    for (name, text) in output.files {
        let path = out.join(name);
        let failed = |error| format!("can't write {}: {error}", path.display());
        if let Some(it) = path.parent() {
            std::fs::create_dir_all(it).map_err(failed)?;
        }
        std::fs::write(&path, text).map_err(failed)?;
    }
    Ok(())
}

/// The TypeScript of the crate that has this MIR and this interface, with the functions at these paths as its exports.
pub fn generate(mir: &str, interface: &str, exports: &[String], is_debug: bool) -> Result<Output> {
    on_a_deep_stack(|| crate_of(mir, interface, exports, is_debug))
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

fn crate_of(mir: &str, interface: &str, exports: &[String], is_debug: bool) -> Result<Output> {
    let first = exports.first().ok_or("there is nothing to export")?;
    let (name, _) = first
        .split_once("::")
        .ok_or("an export has to be a path that starts at its crate")?;
    let interface = interface::parse(name, interface)?;
    let program = parse::parse(mir)?;
    let mut types = Types::new(&program);
    if !types.has_own_heap() {
        return Err("no translation for a program with an allocator of its own".into());
    }
    let mut emitter = Emitter::new(&mut types, is_debug);
    let mut describer = Describer::new(&interface);
    for path in exports {
        let function = export(&mut emitter, &mut describer, path)?;
        describer.description.functions.push(function);
    }
    for (path, numbers) in std::mem::take(&mut describer.drops) {
        let mut parts = path.rsplit("::").skip(2);
        let owner = parts
            .next()
            .ok_or_else(|| format!("{path} is no destructor of a type"))?;
        let (parameters, ..) = emitter.export(&path, &format!("{owner}_drop"))?;
        let is_address =
            |it: &_| matches!(emitter.types.get(*it), Type::NonNull | Type::RawPointer);
        if parameters.len() != 1 || !parameters.iter().all(is_address) {
            return Err(format!("{path} doesn't take just the address of a value"));
        }
        for number in numbers {
            describer
                .description
                .drops
                .insert(number, format!("{owner}_drop"));
        }
    }
    emitter.finish()?;
    let files = module(&emitter, is_debug);
    Ok(Output {
        files,
        description: describer.description,
    })
}

/// Translates the functions at these paths, whose pointers have to say themselves what they lead to. Tests want this, for MIR
/// of their own. The exports have the functions' paths as names, with a `_` for all that a name can't have.
pub fn translate(mir: &str, entries: &[&str], is_debug: bool) -> Result<Vec<(String, String)>> {
    on_a_deep_stack(|| module_of(mir, entries, is_debug))
}

fn module_of(mir: &str, entries: &[&str], is_debug: bool) -> Result<Vec<(String, String)>> {
    let program = parse::parse(mir)?;
    let mut types = Types::new(&program);
    let mut emitter = Emitter::new(&mut types, is_debug);
    for path in entries {
        let name = path
            .replace("::", "_")
            .replace(|it: char| !it.is_ascii_alphanumeric(), "_");
        emitter.export(path, &name)?;
    }
    emitter.finish()?;
    Ok(module(&emitter, is_debug))
}

/// All files of what this wrote.
fn module(emitter: &Emitter, is_debug: bool) -> Vec<(String, String)> {
    let index = format!(
        "// Written by mir2js. Don't edit it.\n\nimport * as rs from \"./rs.ts\";\n\n{}\n{}\n",
        emitter.constants,
        emitter.text.trim_end()
    );
    let mut files = runtime::files(is_debug);
    files.push(("index.ts".into(), index));
    let package = "{\n\t\"private\": true,\n\t\"type\": \"module\",\n\t\"sideEffects\": false,\n\t\"exports\": \"./index.ts\"\n}\n";
    files.push(("package.json".into(), package.into()));
    files
}

fn export(emitter: &mut Emitter, describer: &mut Describer, path: &str) -> Result<Function> {
    let interface: &Interface = describer.interface;
    let signature = interface.functions.get(path);
    let signature =
        signature.ok_or_else(|| format!("{path} isn't a public function of the crate"))?;
    check(signature).map_err(|error| format!("in {path}: {error}"))?;
    let last = path.rsplit("::").next().unwrap_or(path);
    let owner = match &signature.owner {
        Some(it) => Some(Surface::read(&it.ty, None)?),
        None => None,
    };
    let (call, name) = match &owner {
        Some(Surface::Named { name, .. }) => (format!("{name}::{last}"), format!("{name}_{last}")),
        Some(it) => return Err(format!("no translation for a method of `{}`", it.rust())),
        None => (last.to_string(), last.to_string()),
    };

    let (own, own_result, _) = emitter.export(path, &name)?;
    let mut surfaces = Vec::new();
    if let Some(it) = &signature.receiver {
        let refused = || format!("no translation for its receiver `{}`", it.text);
        let start = it.text.strip_suffix("self").ok_or_else(refused)?;
        let written = Written {
            text: format!("{start}Self"),
            paths: it.paths.clone(),
        };
        surfaces.push(Surface::read(&written, owner.as_ref())?);
    }
    for it in &signature.parameters {
        surfaces.push(Surface::read(&it.ty, owner.as_ref())?);
    }
    if surfaces.len() != own.len() {
        return Err(format!("{path} has {} parameters in its MIR", own.len()));
    }
    let mut parameters = Vec::new();
    let mut changes = Vec::new();
    for (at, (surface, id)) in surfaces.iter().zip(own).enumerate() {
        if let Surface::Reference { is_mut: true, .. } | Surface::Slice { is_mut: true, .. } =
            surface
        {
            changes.push(at);
        }
        parameters.push(describer.number(emitter, surface, id)?);
    }
    let result = match &signature.result {
        Some(it) => Surface::read(it, owner.as_ref())?,
        None => Surface::Unit,
    };
    let result = describer.number(emitter, &result, own_result)?;
    Ok(Function {
        call,
        export: name,
        parameters,
        result,
        changes,
    })
}

/// Refuses what a caller would have to prove.
fn check(signature: &Signature) -> Result<()> {
    if signature.is_unsafe {
        return Err("it is `unsafe`".into());
    }
    if let Some(it) = signature.generics.first() {
        return Err(format!(
            "no translation for its generic parameter or bound `{it}`"
        ));
    }
    for clause in &signature.clauses {
        match clause.as_str() {
            // Rattle proved that the function keeps to these.
            "ensures" | "total_if" | "panics_only_if" => {}
            _ => return Err(format!("it has a `{clause}`, which nothing here checks")),
        }
    }
    interface::refuse_alias(&signature.aliases)
}
