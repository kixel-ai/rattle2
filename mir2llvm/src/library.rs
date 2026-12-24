//! Makes a library for C of some modules, the runtime and more C, in place of Cargo.
//!
//! All of it becomes one module, in which only the names on a list stay public. So a shared library exports those alone, and nothing
//! else of a static one can clash with a program's own. LLVM then drops what nothing uses.

use crate::tools::{self, run_within, save};
use crate::{AXIOMS, Binding, Options, RUNTIME, Request, Target, planted, translate};
use rattle_ir::interface::{self, Interface};
use rattle_ir::proof;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// What to make a library of.
#[derive(Clone, Debug)]
pub struct Library<'t> {
    /// `libNAME` is the start of its files' names.
    pub name: &'t str,
    /// What [`translate`](crate::translate) gave for each crate.
    pub modules: Vec<String>,
    /// More C files that are part of it, such as those with what the crates call.
    pub sources: Vec<PathBuf>,
    /// The names of all that it exports.
    pub exports: BTreeSet<String>,
    /// The names in C that it calls and only the process has which loads it. Any other that nothing has is refused.
    pub host: BTreeSet<String>,
    /// How far LLVM optimizes the modules, from 0 to 3.
    pub level: u32,
    /// How long each step may take.
    pub limit: Duration,
}

/// The module of a proven crate, by the texts that came of its proof. It is refused if [`AXIOMS`] in its folder isn't what the proof
/// takes as given of C.
pub fn module(folder: &Path, binding: &Binding, options: &Options) -> Result<String> {
    let name = folder.file_name().and_then(|it| it.to_str());
    let interface = interface::parse(name.unwrap_or_default(), &proof::interface(folder)?)?;
    check_axioms(folder, binding, &interface)?;
    let request = Request {
        binding: Some(binding),
        interface: Some(&interface),
        ..Request::default()
    };
    translate(&proof::mir(folder)?, &request, options)
}

/// Compares [`AXIOMS`] in this folder with this interface. A crate that calls nothing in C has no such file.
pub fn check_axioms(folder: &Path, binding: &Binding, interface: &Interface) -> Result<()> {
    let path = folder.join(AXIOMS);
    let is_there = path.exists();
    if binding.imports.is_empty() {
        return match is_there {
            true => Err(format!(
                "{} is of no use, as nothing is called in C",
                path.display()
            )),
            false => Ok(()),
        };
    }
    let committed = if is_there {
        proof::read(&path)?
    } else {
        String::new()
    };
    binding
        .check_axioms(interface, &committed)
        .map_err(|it| format!("{}: {it}", path.display()))
}

/// The files that [`Library::build`] made.
#[derive(Clone, Debug)]
pub struct Built {
    pub shared: PathBuf,
    pub archive: PathBuf,
}

impl Library<'_> {
    /// Writes the libraries to this folder, and all that comes before them to a folder in it. Only for this host, whose C library the
    /// shared one is linked with.
    pub fn build(&self, options: &Options, folder: &Path) -> Result<Built> {
        if Target::host() != Some(options.target) {
            return Err(format!(
                "a library for {} has to be linked there",
                options.target.triple()
            ));
        }
        let work = folder.join("work");
        std::fs::create_dir_all(&work).map_err(|it| format!("{}: {it}", work.display()))?;
        let run = |command: &mut Command| run_within(command, self.limit);

        let mut parts = Vec::new();
        for (index, text) in self.modules.iter().enumerate() {
            let module = save(work.join(format!("module{index}.ll")), text)?;
            let passes = tools::pipeline(self.level, options);
            if passes.is_empty() {
                parts.push(module);
                continue;
            }
            let output = module.with_extension("bc");
            run(&mut tools::passes(&passes, &module, &output))?;
            parts.push(output);
        }
        let runtime = save(work.join("runtime.c"), RUNTIME)?;
        for (index, source) in [&runtime].into_iter().chain(&self.sources).enumerate() {
            let output = work.join(format!("source{index}.bc"));
            let mut clang = tools::compile(source, options.target, options.is_sanitized, &output);
            run(clang.arg("-emit-llvm"))?;
            parts.push(output);
        }

        let (whole, only) = (work.join("whole.bc"), work.join("only.bc"));
        // It refuses two public functions of one name.
        run(Command::new("llvm-link").args(&parts).arg("-o").arg(&whole))?;
        let exports: Vec<&str> = self.exports.iter().map(String::as_str).collect();
        let passes = planted!(options, NotHidden => "globaldce", "internalize,globaldce");
        let mut opt = tools::passes(passes, &whole, &only);
        if passes.starts_with("internalize") {
            opt.arg(format!(
                "-internalize-public-api-list={}",
                exports.join(",")
            ));
        }
        run(&mut opt)?;
        let object = work.join("whole.o");
        run(&mut tools::llc(&only, self.level, &object))?;
        self.check_names(&run(Command::new("llvm-nm")
            .args(["--extern-only", "--defined-only", "--format=just-symbols"])
            .arg(&object))?)?;

        let undefined = names(&run(Command::new("llvm-nm")
            .args(["--undefined-only", "--format=just-symbols"])
            .arg(&object))?);
        if let Some(it) = self.host.difference(&undefined).next() {
            return Err(format!(
                "the library doesn't take {it} from the program that loads it"
            ));
        }

        let is_mac = options.target.triple().contains("apple");
        let end = if is_mac { "dylib" } else { "so" };
        let shared = folder.join(format!("lib{}.{end}", self.name));
        // A name that nothing has is an error now, and not when a program starts.
        let link = |more: &[&Path], refuses: bool, output: &Path| {
            let mut clang = tools::clang(options.target);
            // For `ceil` and the like, where the processor has no instruction.
            clang.arg("-shared").arg(&object).args(more).arg("-lm");
            if is_mac {
                clang.arg(format!("-Wl,-install_name,@rpath/lib{}.dylib", self.name));
                clang.args(self.host.iter().map(|it| format!("-Wl,-U,_{it}")));
            } else {
                clang.arg(format!("-Wl,-soname,lib{}.so", self.name));
                clang.args(refuses.then_some("-Wl,-z,defs"));
            }
            if options.is_sanitized {
                clang.args(["-fsanitize=address", "-shared-libasan"]);
            }
            run(clang.arg("-o").arg(output))
        };
        if is_mac || self.host.is_empty() {
            link(&[], true, &shared)?;
        } else {
            // Only a Mac's linker takes a list. This one first gets something for each name on ours, in a library that nobody loads.
            let all = self.host.iter().map(|it| format!("int {it};\n"));
            let source = save(work.join("host.c"), &all.collect::<String>())?;
            link(&[&source], true, &work.join("checked.so"))?;
            link(&[], false, &shared)?;
        }

        let archive = folder.join(format!("lib{}.a", self.name));
        if archive.exists() {
            // Otherwise it would keep what an older one had.
            std::fs::remove_file(&archive).map_err(|it| format!("{}: {it}", archive.display()))?;
        }
        run(Command::new("llvm-ar")
            .arg("rcs")
            .arg(&archive)
            .arg(&object))?;
        Ok(Built { shared, archive })
    }

    /// Compares what the object shows with the list.
    fn check_names(&self, printed: &str) -> Result<()> {
        let own = names(printed);
        if own == self.exports {
            return Ok(());
        }
        let of = |left: &BTreeSet<String>, right: &BTreeSet<String>| {
            let only: Vec<&str> = left.difference(right).map(String::as_str).collect();
            only.join(", ")
        };
        Err(format!(
            "the library exports other names than its list has. It lacks: {}. Nobody asked for: {}",
            of(&self.exports, &own),
            of(&own, &self.exports)
        ))
    }
}

/// The names of C's in what `llvm-nm` printed on this host.
fn names(printed: &str) -> BTreeSet<String> {
    // A Mac puts a `_` before each.
    let is_mac = Target::host().is_some_and(|it| it.triple().contains("apple"));
    let name = |it: &str| match is_mac {
        true => it.strip_prefix('_').unwrap_or(it).to_string(),
        false => it.to_string(),
    };
    printed.lines().map(|it| name(it.trim())).collect()
}
