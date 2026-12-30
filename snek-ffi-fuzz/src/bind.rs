//! Has `snek-ffi` and `mir2llvm` make the bindings of a crate, as `snek ffi`, `snek c` and `snek js` do of a proven one.

use crate::rattle::{Compiled, Crates, Rattle};
use crate::{Error, write};
use mir2llvm::library::Library;
use mir2llvm::node::Host;
use mir2llvm::python::Abi as PythonAbi;
use mir2llvm::web::{Built, Level, Source};
use mir2llvm::{
    Binding, Facts, Features, Module, NativeOptions, NativeTarget, Request, UnprovedProgram,
};
use mir2llvm_tv::subject::Subject;
use mir2llvm_tv::verdict::{self, Kind};
use rattle_ir::pkg::Package;
use snek_ffi::rattle::names::Names;
use snek_ffi::{Caller, Files, glue};
use snek_manifest::Aliases;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Far more than a library takes.
const LIMIT: Duration = Duration::from_secs(600);
/// What a solver gets for one goal.
const SECONDS: u64 = 20;
/// LLVM's level, as the sanitized libraries of the other tests have it.
const LEVEL: u32 = 1;

/// Changes a file that a generator wrote, by its path, as a bug in it would.
pub type Tamper = fn(&str, &mut String);

/// A crate as one kind of caller sees it.
pub struct Bound {
    pub library: snek_ffi::Library,
    /// The crate of Rattle that the caller calls, and its functions.
    glue: Compiled,
    name: String,
    folder: PathBuf,
}

/// What a crate exports, for its `snek.toml`.
pub fn exports(entry: &snek_manifest::Entry) -> Vec<String> {
    let rs = entry.rs.iter().flat_map(|it| it.exports.iter());
    let c = entry.c.iter().flat_map(|it| it.exports.keys());
    rs.chain(c).cloned().collect()
}

/// Writes the files of a generator, each with the bug that a test wants.
pub fn write_all(out: &Path, files: Files, tamper: Option<Tamper>) -> Result<(), Error> {
    for (path, mut text) in files {
        if let Some(tamper) = tamper {
            tamper(&path, &mut text);
        }
        write(&out.join(path), &text)?;
    }
    Ok(())
}

impl Bound {
    /// Writes and compiles the crates between this one and its caller. `crates` has this one's own `snek.toml` for that caller.
    pub fn new(
        rattle: &Rattle,
        mut crates: Crates,
        own: &Compiled,
        caller: Caller,
        exports: &[String],
        tamper: Option<Tamper>,
    ) -> Result<Bound, Error> {
        let folder = &crates.folder.join(crate::check::NAME);
        let source =
            rattle_lower::library::Library::for_testing(folder, own.unverified(), Some(exports))?;
        let library = snek_ffi::from_source(folder, source, caller, None)?;
        let mut names = Names::default();
        names.add(&library.name, folder)?;
        let files = glue::crossing(&library, &names, caller)?;
        let glued = glue::crate_of(&library.name, caller);
        let raw: BTreeSet<String> = (files.iter())
            .filter_map(|it| it.0.strip_suffix("/src/lib.rt").map(str::to_owned))
            .collect();
        write_all(&crates.folder, files, tamper)?;
        for it in raw {
            let below = rattle.library(&it, &crates)?;
            crates.libraries.insert(it, below);
        }
        let glue = rattle.program(&glued, &crates, &[], self::exports)?;
        Ok(Bound {
            library,
            glue,
            folder: crates.folder.join(&glued),
            name: glued,
        })
    }

    fn c(&self) -> Result<&snek_manifest::C, Error> {
        let c = self.glue.entry.c.as_ref();
        Ok(c.ok_or_else(|| format!("{} has no [c]", self.name))?)
    }

    /// Its facts are taken for granted, as no proof is of a random crate.
    fn module(&self, options: &NativeOptions) -> Result<(Binding, Module), Error> {
        let Package { program, interface } = &self.glue.package;
        let binding = Binding::from(self.c()?);
        let checked = binding.clone().verify(&self.folder, program, interface)?;
        let request = Request {
            binding: Some(&checked),
            interface: Some(interface),
            ..Request::default()
        };
        let program = UnprovedProgram::new(program).assume_proven_for_testing();
        let module = mir2llvm::translate(program, &request, *options)?;
        Ok((binding, module))
    }

    /// Makes the library that a program loads, with AddressSanitizer if it can have that. `kind` is what the caller needs beside the
    /// functions.
    pub fn build(&self, out: &Path, kind: Extra, is_sanitized: bool) -> Result<PathBuf, Error> {
        let target = NativeTarget::host().ok_or("no library is for this host")?;
        let options = NativeOptions {
            facts: Facts::ALL,
            is_sanitized,
            ..NativeOptions::new(target)
        };
        let c = self.c()?;
        let (binding, mut module) = self.module(&options)?;
        let name = match kind {
            Extra::Node => &self.library.name,
            _ => &self.name,
        };
        let mut made = Library {
            name,
            modules: Vec::new(),
            sources: Vec::new(),
            drivers: BTreeSet::new(),
            exports: BTreeSet::new(),
            host: BTreeSet::new(),
            may_take: BTreeSet::new(),
            dlls: BTreeMap::new(),
            root: Path::new("."),
            level: LEVEL,
            limit: LIMIT,
        };
        match kind {
            Extra::None => {
                made.host.extend(c.host.iter().cloned());
                made.exports.extend(binding.exports.into_values());
            }
            Extra::Python(abi) => {
                let tables = c.python.as_ref().ok_or("no [c.python]")?;
                let package = &self.glue.package;
                let entry = mir2llvm::python::add(
                    tables,
                    &mut module,
                    target,
                    &binding,
                    package,
                    &c.host,
                    abi,
                )?;
                made.extend(entry)?;
            }
            Extra::Node => {
                let addon = c.node.as_ref().ok_or("no [c.node]")?;
                let interface = &self.glue.package.interface;
                let calls = mir2llvm::node::add(
                    addon,
                    &mut module,
                    target,
                    &binding,
                    interface,
                    Host::Process,
                )?;
                made.may_take.extend(calls);
                made.exports.extend(Host::Process.entries());
            }
        }
        made.modules.push(module);
        Ok(made.build(&options, out)?.shared)
    }

    /// Has `mir2llvm-tv` compare what C calls with its MIR.
    pub fn validate(&self) -> Result<Validated, Error> {
        let target = NativeTarget::host().ok_or("no library is for this host")?;
        settle(Subject::of_crate(
            &self.folder,
            self.glue.package.clone(),
            target.into(),
            &[],
        )?)
    }
}

/// What a library has beside its functions.
#[derive(Clone, Copy)]
pub enum Extra {
    None,
    Python(PythonAbi),
    Node,
}

/// How many functions the validator compared, and those of which it doesn't know.
#[derive(Default)]
pub struct Validated {
    pub functions: usize,
    pub open: usize,
}

fn settle(subject: Subject) -> Result<Validated, Error> {
    let reports = subject.reports()?;
    let (all, _) = verdict::settle(&[reports], SECONDS, None)?;
    let mut done = Validated::default();
    let mut wrong = Vec::new();
    for it in all.iter().flatten() {
        match it.kind {
            Kind::Validated => done.functions += 1,
            Kind::Timeout | Kind::Refused => done.open += 1,
            Kind::Unreached => {}
            Kind::Failed => {
                let why: Vec<&str> = it.findings.iter().map(|it| it.why.as_str()).collect();
                wrong.push(format!("{}: {}", it.path, why.join("; ")));
            }
        }
    }
    match wrong.is_empty() {
        true if done.functions == 0 => Err("the validator compared nothing".into()),
        true => Ok(done),
        false => Err(wrong.join("\n").into()),
    }
}

/// Writes the package that `snek js` makes for a browser.
pub fn web(
    own: &Compiled,
    exports: &[String],
    work: &Path,
    out: &Path,
    tamper: Option<Tamper>,
) -> Result<(), Error> {
    let source = Source::new(
        own.package.clone(),
        exports.to_vec(),
        Vec::new(),
        Aliases::default(),
    )?;
    std::fs::create_dir_all(work)?;
    Built::new(&source, Features::default(), Level::Speed, work)?.write(out)?;
    if let Some(tamper) = tamper {
        for name in ["index.mjs", "index.json"] {
            let mut text = std::fs::read_to_string(out.join(name))?;
            tamper(&format!("web/{name}"), &mut text);
            write(&out.join(name), &text)?;
        }
    }
    Ok(())
}

/// Has `mir2llvm-tv` compare what JavaScript calls of that with its MIR.
pub fn validate_web(own: &Compiled, exports: &[String]) -> Result<Validated, Error> {
    let source = Source::new(
        own.package.clone(),
        exports.to_vec(),
        Vec::new(),
        Aliases::default(),
    )?;
    settle(Subject::of_web_source(own.package.clone(), source, exports))
}
