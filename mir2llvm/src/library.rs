//! Makes a library for C of some modules, the runtime and more C, in place of Cargo.
//!
//! All of it becomes one module, in which only the names on a list stay public. So a shared library exports those alone, and nothing
//! else of a static one can clash with a program's own. LLVM then drops what nothing uses.

use crate::system::{Part, linker, stand_ins};
use crate::tools::{self, run_within, save};
use crate::{AXIOMS, Binding, Module, Options, RUNTIME, Request, Target, WIDE, WINDOWS, translate};
use rattle_ir::interface::Interface;
use rattle_ir::proof;
use rattle_lower::lines::{LINES, Lines};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// What to make a library of.
#[derive(Clone, Debug)]
pub struct Library<'t> {
    /// `libNAME` is the start of its files' names, but on Windows, where that is `NAME`.
    pub name: &'t str,
    /// What [`translate`](crate::translate) gave for each crate.
    pub modules: Vec<Module>,
    /// More C files that are part of it, such as those with what the crates call.
    pub sources: Vec<PathBuf>,
    /// The names of all that it exports.
    pub exports: BTreeSet<String>,
    /// The names in C that it calls and only the process has which loads it. Any other that nothing has is refused, and on Windows
    /// each of these too, as a library there says which file has a name.
    pub host: BTreeSet<String>,
    /// More of these, of which it may take only some, as an extension of CPython's does of what its tables and its crates know.
    pub may_take: BTreeSet<String>,
    /// Where the paths in debug information start. Those of the sources have to be below it.
    pub root: &'t Path,
    /// How far LLVM optimizes the modules, from 0 to 3.
    pub level: u32,
    /// How long each step may take.
    pub limit: Duration,
}

/// The module of a proven crate, by the package that came of its proof. It is refused if [`AXIOMS`] in its folder isn't what the proof
/// takes as given of C.
pub fn module(folder: &Path, binding: &Binding, options: &Options) -> Result<Module> {
    let package = proof::package(folder)?;
    check_axioms(folder, binding, &package.interface)?;
    // A report does without them, and most crates have none.
    let has_lines = options.has_simd_report && folder.join(LINES).exists();
    let lines = (options.has_debug || has_lines).then(|| Lines::read(folder));
    let lines = lines.transpose()?;
    let request = Request {
        binding: Some(binding),
        interface: Some(&package.interface),
        lines: lines.as_ref(),
        ..Request::default()
    };
    translate(&package.program, &request, options)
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
    /// What a program on Windows is linked with to call the shared one.
    pub import: Option<PathBuf>,
    /// What debuggers and symbolizers know of the shared one, if the options want that. It isn't for users: the library has only what
    /// says that the two belong together. The static one has its own in it, as the program that it goes into gets that.
    pub symbols: Option<PathBuf>,
}

impl Library<'_> {
    /// Writes the libraries for the options' target to this folder, and all that comes before them to a folder in it. This needs
    /// nothing of that target's, and only sanitized ones have to be for this host.
    pub fn build(&self, options: &Options, folder: &Path) -> Result<Built> {
        let target = options.target;
        if options.is_sanitized && Target::host() != Some(target) {
            return Err(format!(
                "only a library for this host is sanitized, and not one for {}",
                target.name()
            ));
        }
        // Linkers write the paths that they get into debug information, so they run there and get none that starts elsewhere.
        let folder = &std::path::absolute(folder).map_err(|it| it.to_string())?;
        let work = folder.join("work");
        std::fs::create_dir_all(&work).map_err(|it| format!("{}: {it}", work.display()))?;
        let run = |command: &mut Command| run_within(command, self.limit);

        let mut parts = Vec::new();
        for (index, own) in self.modules.iter().enumerate() {
            let module = save(work.join(format!("module{index}.ll")), &own.text)?;
            let passes = tools::pipeline(self.level, options);
            if passes.is_empty() {
                parts.push(module);
                continue;
            }
            let output = module.with_extension("bc");
            run(&mut tools::passes(&passes, &module, &output))?;
            parts.push(output);
        }
        let mut sources = vec![save(work.join("runtime.c"), RUNTIME)?];
        if self.modules.iter().any(|it| it.needs_wide) {
            sources.push(save(work.join("wide.c"), WIDE)?);
        }
        let headers = match options.has_debug {
            true => run(tools::plain_clang(target).arg("-print-resource-dir"))?,
            false => String::new(),
        };
        for (index, source) in sources.iter().chain(&self.sources).enumerate() {
            let output = work.join(format!("source{index}.bc"));
            let mut clang = tools::compile(source, target, options.is_sanitized, &output);
            if options.has_debug {
                // Its types would lead to the headers of this host.
                clang.args(["-gline-tables-only", "-fdebug-compilation-dir=."]);
                // As `Target::traceable` has them for the rest.
                clang.arg("-fasynchronous-unwind-tables");
                clang.arg(match target.is_windows() {
                    true => "-gcodeview",
                    false => "-gdwarf-5",
                });
                let folders = [
                    (self.root, ""),
                    (work.as_path(), "mir2llvm/src/"),
                    (Path::new(headers.trim()), "clang/"),
                ];
                for (from, to) in folders {
                    clang.arg(format!("-ffile-prefix-map={}/={to}", from.display()));
                }
            }
            run(clang.arg("-emit-llvm"))?;
            parts.push(output);
        }

        let (whole, only) = (work.join("whole.bc"), work.join("only.bc"));
        // It refuses two public functions of one name.
        run(Command::new("llvm-link").args(&parts).arg("-o").arg(&whole))?;
        let exports: Vec<&str> = self.exports.iter().map(String::as_str).collect();
        let mut opt = tools::passes("internalize,globaldce", &whole, &only);
        opt.arg(format!(
            "-internalize-public-api-list={}",
            exports.join(",")
        ));
        run(&mut opt)?;
        let object = work.join("whole.o");
        let mut llc = tools::llc(Path::new("only.bc"), self.level, Path::new("whole.o"));
        if options.has_debug && !target.is_apple() && !target.is_windows() {
            // GDB passes over what has no line, and shows the last one before it. So no function may follow another in one table.
            llc.arg("--function-sections");
        }
        run(llc.current_dir(&work))?;
        let names = |of: &str| -> Result<BTreeSet<String>> {
            let mut nm = Command::new("llvm-nm");
            nm.args(["--extern-only", "--format=just-symbols", of]);
            let printed = run(nm.arg(&object))?;
            // Apple's compilers put a `_` before each.
            let name = |it: &str| match target.is_apple() {
                true => it.strip_prefix('_').unwrap_or(it).to_string(),
                false => it.to_string(),
            };
            // On Windows, LLVM names a constant of floats after its bits, so that a linker keeps one of each. No DLL exports them, and C
            // has no such name.
            let is_constant = |it: &str| {
                let kinds = ["__real@", "__xmm@", "__ymm@", "__zmm@"];
                target.is_windows() && kinds.iter().any(|kind| it.starts_with(kind))
            };
            let all = printed.lines().map(str::trim);
            Ok(all.filter(|it| !is_constant(it)).map(name).collect())
        };
        self.check_names(names("--defined-only")?)?;
        self.check_calls(options, &names("--undefined-only")?)?;

        let shared = self.link(options, folder)?;
        let symbols = match options.has_debug {
            true => Some(self.split(target, folder, &shared)?),
            false => None,
        };
        let archive = folder.join(match target.is_windows() {
            true => format!("{}.lib", self.name),
            false => format!("lib{}.a", self.name),
        });
        if archive.exists() {
            // Otherwise it would keep what an older one had.
            std::fs::remove_file(&archive).map_err(|it| format!("{}: {it}", archive.display()))?;
        }
        // Windows' format has the name of the object as it is given here.
        run(Command::new("llvm-ar")
            .current_dir(&work)
            // Without the time and the user, so that the same input gives the same file.
            .arg("rcsD")
            .arg(&archive)
            .arg("whole.o"))?;
        Ok(Built {
            import: target.is_windows().then(|| import(&shared)),
            shared,
            archive,
            symbols,
        })
    }

    /// Moves what debuggers know out of the shared library, into a file beside it.
    fn split(&self, target: Target, folder: &Path, shared: &Path) -> Result<PathBuf> {
        let file = shared.file_name().unwrap_or_default().to_string_lossy();
        let run = |name: &str, arguments: &[&str]| {
            let mut tool = Command::new(name);
            run_within(tool.args(arguments).current_dir(folder), self.limit)
        };
        if target.is_windows() {
            // The linker did.
            return Ok(shared.with_extension("pdb"));
        }
        if target.is_apple() {
            let symbols = format!("{file}.dSYM");
            // It lies in the object, and the library has a map to that.
            run("dsymutil", &["--quiet", "-o", &symbols, &file])?;
            run("llvm-strip", &["--strip-debug", &file])?;
            return Ok(folder.join(symbols));
        }
        let symbols = format!("{file}.debug");
        run("llvm-objcopy", &["--only-keep-debug", &file, &symbols])?;
        let link = format!("--add-gnu-debuglink={symbols}");
        run("llvm-objcopy", &["--strip-debug", &link, &file])?;
        Ok(folder.join(symbols))
    }

    /// Makes the shared library of the object in this folder.
    fn link(&self, options: &Options, folder: &Path) -> Result<PathBuf> {
        let (target, name) = (options.target, self.name);
        let work = folder.join("work");
        let mut linker = linker(options);
        linker.current_dir(folder).arg("work/whole.o");
        for it in stand_ins(target, &system(options), &work, self.limit)? {
            linker.arg(it.strip_prefix(folder).unwrap_or(&it));
        }
        // Elsewhere the program that loads the library has it, which may be another compiler's. Two of them can't be in one process.
        if options.is_sanitized && target.is_apple() {
            // What loads the library may lack the path to it.
            let sanitizer = PathBuf::from(tools::address_sanitizer()?);
            let folder = sanitizer.parent().ok_or("it is in no folder")?;
            linker.arg("-rpath").arg(folder).arg(&sanitizer);
        }
        let file = match target {
            _ if target.is_apple() => {
                let file = format!("lib{name}.dylib");
                // A packager may give it a longer name.
                linker.args(["-dylib", "-dead_strip", "-headerpad_max_install_names"]);
                linker.args(["-install_name", &format!("@rpath/{file}")]);
                for it in self.host.iter().chain(&self.may_take) {
                    linker.args(["-U", &format!("_{it}")]);
                }
                if options.has_debug {
                    // The map to the object has its time otherwise, and its path from the root.
                    linker.env("ZERO_AR_DATE", "1");
                    linker.args(["-oso_prefix", &format!("{}/", folder.display())]);
                }
                file
            }
            _ if target.is_windows() => {
                let file = format!("{name}.dll");
                let source = save(work.join("windows.c"), WINDOWS)?;
                let support = work.join("windows.o");
                run_within(
                    &mut tools::compile(&source, target, false, &support),
                    self.limit,
                )?;
                linker.args(["/dll", "/noentry", "work/windows.o"]);
                linker.args(self.exports.iter().map(|it| format!("/export:{it}")));
                linker.arg(format!("/implib:{}", import(Path::new(&file)).display()));
                if options.has_debug {
                    // It would keep what nothing uses, and write where this host has the file.
                    linker.args(["/debug", "/opt:ref", "/opt:icf", "/pdbsourcepath:."]);
                    let symbols = format!("{name}.pdb");
                    linker.arg(format!("/pdb:{symbols}"));
                    linker.arg(format!("/pdbaltpath:{symbols}"));
                }
                file
            }
            _ => {
                let file = format!("lib{name}.so");
                linker.args(["-shared", "-soname", &file]);
                if options.has_debug {
                    // By this a crash report says which library it is of. No system finds the tables without their index.
                    linker.args(["--build-id=sha1", "--eh-frame-hdr"]);
                }
                file
            }
        };
        match target.is_windows() {
            true => linker.arg(format!("/out:{file}")),
            false => linker.arg("-o").arg(&file),
        };
        run_within(&mut linker, self.limit)?;
        Ok(folder.join(file))
    }

    /// Refuses what neither the system nor the process that loads the library has, and a name of the latter's that nothing calls.
    fn check_calls(&self, options: &Options, undefined: &BTreeSet<String>) -> Result<()> {
        let target = options.target;
        if let Some(it) = self.host.difference(undefined).next() {
            return Err(format!(
                "the library doesn't take {it} from the program that loads it"
            ));
        }
        let theirs = self.host.first().or(self.may_take.first());
        if let (true, Some(it)) = (target.is_windows(), theirs) {
            return Err(format!(
                "a library for Windows has to say which file has {it}, and not only that its process does"
            ));
        }
        let system = system(options);
        let system: BTreeSet<&str> = system.iter().flat_map(|it| it.1).copied().collect();
        let is_there = |it: &&String| {
            system.contains(it.as_str())
                || self.host.contains(*it)
                || self.may_take.contains(*it)
                || (options.is_sanitized
                    && (it.starts_with("__asan_") || LINKER_NAMES.contains(&it.as_str())))
                || (target.is_windows() && WINDOWS_NAMES.contains(&it.as_str()))
        };
        let missing: Vec<&str> = undefined
            .iter()
            .filter(|it| !is_there(it))
            .map(String::as_str)
            .collect();
        match missing[..] {
            [] => Ok(()),
            _ => Err(format!(
                "nothing on {} has what the library calls: {}",
                target.name(),
                missing.join(", ")
            )),
        }
    }

    /// Compares what the object shows with the list.
    fn check_names(&self, own: BTreeSet<String>) -> Result<()> {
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

/// What a library may take of its target's system.
fn system(options: &Options) -> Vec<Part> {
    let mut all = options.target.system().to_vec();
    if options.is_sanitized && options.target.is_apple() {
        // AddressSanitizer forgets the library's variables with it.
        all.push(("/usr/lib/libSystem.B.dylib", &["__cxa_atexit"]));
    }
    all
}

/// What a linker makes for AddressSanitizer: the library's own address, and the ends of its list of variables.
const LINKER_NAMES: [&str; 3] = [
    "__dso_handle",
    "__start_asan_globals",
    "__stop_asan_globals",
];

/// The names of [`WINDOWS`].
const WINDOWS_NAMES: [&str; 2] = ["__chkstk", "_fltused"];

/// What a program is linked with to call this DLL. The static library has the name without `.dll`.
fn import(shared: &Path) -> PathBuf {
    shared.with_extension("dll.lib")
}
