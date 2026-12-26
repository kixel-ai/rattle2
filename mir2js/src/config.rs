//! Writes the TypeScript of a crate and of the library that all crates share, each in a package of its own. The `[js]` in a crate's
//! `snek.toml` says what JavaScript gets of it.

use crate::describe::Description;
use crate::element::Element;
use crate::emit::Emitter;
use crate::library;
use crate::module::{Module, Plan, Planner};
use crate::runtime;
use rattle_ir::arms::Instance;
use rattle_ir::pkg;
use rattle_ir::proof::{self, read};
use rattle_ir::syntax::Program;
use rattle_ir::types::{Result, Types};
use rattle_lower::export::{self, ExportSchema};
use rattle_lower::mono::{Request, RuntimeHook, lower};
use rattle_typed::instead;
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
    #[serde(default)]
    refused: Vec<String>,
    #[serde(default)]
    exports: BTreeMap<String, String>,
    #[serde(default)]
    vec: OfVec,
}

#[derive(Debug, Deserialize)]
struct Rs {
    exports: Vec<String>,
}

/// The functions of a `Vec` in the library, and the elements that it has them for.
#[derive(Debug, Default, Deserialize)]
pub struct OfVec {
    /// The functions for any element, those for one that is `Copy`, and those for one that isn't.
    pub any: Vec<String>,
    pub copy: Vec<String>,
    pub other: Vec<String>,
    /// The elements that are `Copy`, and those that aren't.
    pub copied: Vec<String>,
    pub moved: Vec<String>,
}

/// What JavaScript gets of a crate.
#[derive(Debug, Default)]
pub struct Exports {
    /// The functions of `[rs]` that this translates, and those that `[js]` says it can't.
    pub plain: Vec<String>,
    pub refused: Vec<String>,
    /// The functions that only JavaScript gets, each with its name there.
    pub named: BTreeMap<String, String>,
    pub vec: OfVec,
}

/// A proven crate.
#[derive(Debug)]
pub struct Source {
    pub name: String,
    pub package: pkg::Package,
    pub exports: Exports,
}

impl Source {
    /// The crate in this folder.
    pub fn read(folder: &Path) -> Result<Source> {
        let name = folder.file_name().and_then(|it| it.to_str());
        Ok(Source {
            name: name.ok_or("a crate's folder has no name")?.into(),
            exports: Exports::read(folder)?,
            package: proof::package(folder)?,
        })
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
}

impl Exports {
    fn read(folder: &Path) -> Result<Exports> {
        let config = folder.join("snek.toml");
        let failed = |error: String| format!("{}: {error}", config.display());
        let manifest: Manifest =
            toml::from_str(&read(&config)?).map_err(|error| failed(error.to_string()))?;
        let js = manifest.js.ok_or_else(|| failed("it has no [js]".into()))?;
        let mut plain = manifest.rs.map(|it| it.exports).unwrap_or_default();
        for it in &js.refused {
            if !plain.contains(it) {
                return Err(failed(format!(
                    "[js] refuses {it}, which [rs] doesn't export"
                )));
            }
        }
        plain.retain(|it| !js.refused.contains(it));
        Ok(Exports {
            plain,
            refused: js.refused,
            named: js.exports,
            vec: js.vec,
        })
    }
}

/// A folder of TypeScript, for a bundler or an engine to take a module from.
#[derive(Debug)]
pub struct Package {
    /// The crate's name, which its folder has too.
    pub name: String,
    /// The files, by their paths in its folder.
    pub files: Vec<(String, String)>,
}

#[derive(Debug)]
pub struct Output {
    /// The library's, and then the crate's unless that is the library. They import each other as folders side by side.
    pub packages: Vec<Package>,
    /// What the exports of the last one take and give, which only tests want.
    pub description: Description,
}

/// Writes the package of the crate in a folder and that of the library in another one, side by side in `out`.
pub fn write(folder: &Path, library: &Path, out: &Path, is_debug: bool) -> Result<()> {
    let failed = |error| format!("{}: {error}", folder.display());
    let own = match folder == library {
        true => None,
        false => Some(Source::read(folder)?),
    };
    let output = generate(&Source::read(library)?, own.as_ref(), is_debug).map_err(failed)?;
    for package in output.packages {
        for (name, text) in package.files {
            let path = out.join(&package.name).join(name);
            let failed = |error| format!("can't write {}: {error}", path.display());
            if let Some(it) = path.parent() {
                std::fs::create_dir_all(it).map_err(failed)?;
            }
            std::fs::write(&path, text).map_err(failed)?;
        }
    }
    Ok(())
}

/// The packages of the library and of a crate that uses it, or of the library alone.
///
/// The library's is the same whichever crate it comes with, so that several crates can share it.
pub fn generate(library: &Source, own: Option<&Source>, is_debug: bool) -> Result<Output> {
    on_a_deep_stack(|| packages(library, own, is_debug))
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

fn packages(library: &Source, own: Option<&Source>, is_debug: bool) -> Result<Output> {
    let mut program = library.program()?;
    if let Some(own) = own {
        program.join(own.program()?)?;
    }
    let shared = &library.package.interface;
    let of_vec = &library.exports.vec;
    let mut modules = vec![crate_of(library)];
    modules.extend(own.map(crate_of));
    let mut types = Types::new(&program);
    let mut elements = Vec::new();
    for (texts, is_copy) in [(&of_vec.copied, true), (&of_vec.moved, false)] {
        for text in texts {
            elements.push(Element::read(&mut types, text, is_copy)?);
        }
    }

    // What both packages export, before anything is translated.
    let mut planner = Planner {
        types: &mut types,
        schema: ExportSchema::new(modules, None, &[]),
    };
    let mut library_plan = Plan::new(&elements);
    planner.exports(&mut library_plan, shared, &library.exports)?;
    for it in &elements {
        planner.export_vec(&mut library_plan, shared, of_vec, it)?;
    }
    let mut own_plan = Plan::new(&elements);
    if let Some(own) = own {
        if own.exports.plain.is_empty() && own.exports.named.is_empty() {
            return Err("there is nothing to export".into());
        }
        let interface = &own.package.interface;
        planner.exports(&mut own_plan, interface, &own.exports)?;
        planner.export_vecs(&mut own_plan, interface, (shared, of_vec))?;
    }
    let schema = planner.schema;
    let destructors = schema.destructors().into_iter();
    let entries: Vec<_> = destructors.map(|it| (it.to_string(), Vec::new())).collect();
    let unit = lower(types, schema, &request(&entries));

    let mut emitter = Emitter::new(&unit, is_debug);
    emitter.is_library = true;
    let (shells, mut description) = Module::write(&mut emitter, &library_plan)?;
    emitter.share();
    let shared_text = library::Text::new(&emitter, is_debug)?;
    let index = shared_text.index(&shells, &elements);
    let mut packages = vec![Package {
        name: library.name.clone(),
        files: shared_text.files(&library.name, index),
    }];

    if let Some(own) = own {
        let (shells, found) = Module::write(&mut emitter, &own_plan)?;
        description = found;
        let imports = shared_text.imports(&library.name, &emitter.taken);
        let index = format!(
            "{HEAD}{imports}\n{}\n{}\n{shells}",
            emitter.constants,
            emitter.text.trim_end()
        );
        packages.push(Package {
            name: own.name.clone(),
            files: vec![
                ("index.ts".into(), format!("{}\n", index.trim_end())),
                ("package.json".into(), manifest(&own.name)),
            ],
        });
    }
    Ok(Output {
        packages,
        description,
    })
}

fn crate_of(source: &Source) -> export::Module<'_> {
    export::Module {
        name: Some(&source.name),
        of: &source.package.interface.name,
        interface: &source.package.interface,
    }
}

/// What to lower beside the exports. A function that a crate only declares is refused, as the program's own definition of it may
/// be a model.
fn request(entries: &[Instance]) -> Request<'_> {
    Request {
        entries,
        hooks: &[RuntimeHook::HasKept, RuntimeHook::SkipValid],
        runs_models: false,
    }
}

pub const HEAD: &str = "// Written by mir2js. Don't edit it.\n\n\
    // The exports are for wrappers to call, and may change. They check nothing that a caller gives.\n\n";

pub fn manifest(name: &str) -> String {
    format!(
        "{{\n\t\"name\": {name:?},\n\t\"private\": true,\n\t\"type\": \"module\",\n\t\"sideEffects\": false,\n\t\"exports\": \"./index.ts\"\n}}\n"
    )
}

/// Translates the functions at these paths, whose pointers have to say themselves what they lead to. Tests want this, for MIR
/// of their own. The exports have the functions' paths as names, with a `_` for all that a name can't have.
pub fn translate(
    program: &Program,
    entries: &[&str],
    is_debug: bool,
) -> Result<Vec<(String, String)>> {
    on_a_deep_stack(|| module_of(program, entries, is_debug))
}

fn module_of(program: &Program, entries: &[&str], is_debug: bool) -> Result<Vec<(String, String)>> {
    let own = entries.iter().map(|it| (it.to_string(), Vec::new()));
    let own: Vec<Instance> = own.collect();
    let types = Types::new(program);
    let unit = lower(types, ExportSchema::default(), &request(&own));
    let mut emitter = Emitter::new(&unit, is_debug);
    for path in entries {
        let name = path
            .replace("::", "_")
            .replace(|it: char| !it.is_ascii_alphanumeric(), "_");
        emitter.export(unit.program.function(path, &[])?, &name)?;
    }
    emitter.finish()?;
    let index = format!(
        "{HEAD}import * as rs from \"./rs.ts\";\n\n{}\n{}\n",
        emitter.constants,
        emitter.text.trim_end()
    );
    let mut files = runtime::files(is_debug);
    files.push(("index.ts".into(), index));
    files.push(("package.json".into(), manifest("translated")));
    Ok(files)
}
