//! Makes a library for C of some modules, the runtime and more C, optionally linked with Cargo drivers.
//!
//! All of it becomes one module, in which only the names on a list stay public. So a shared library exports those alone, and nothing
//! else of a static one can clash with a program's own. LLVM then drops what nothing uses, and optimizes the rest as a whole.

mod drivers;

use crate::libcall::{self, Reach};
use crate::python::Entry;
use crate::system::{Part, import_library, linker, stand_ins};
use crate::tools::{self, Image, run_within, save};
use crate::{
    Binding, Module, NativeOptions, NativeTarget, ProvenProgram, Request, WINDOWS, translate, whole,
};
use rattle_ir::pkg::VerifiedPackage;
use rattle_ir::proof;
use rattle_lower::lines::{LINES, Lines};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// What a library for Windows may take of a DLL that isn't the system's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dll {
    pub functions: BTreeSet<String>,
    /// Its variables, which the module has to declare as `dllimport`.
    pub data: BTreeSet<String>,
}

/// The programs that a library with these options takes to build, for [`tools::probe`]. One with [`Library::drivers`] is linked by the
/// target's SDK, whose own programs no bundle has.
pub fn needs(options: &NativeOptions, has_drivers: bool) -> Vec<&'static str> {
    let target = options.target();
    let (linker, more, debug): (_, &[_], &[_]) = if target.is_apple() {
        ("ld64.lld", &[], &["dsymutil", "llvm-strip"])
    } else if target.is_windows() {
        ("lld-link", &["llvm-dlltool"], &[])
    } else {
        ("ld.lld", &[], &["llvm-objcopy"])
    };
    let mut all = vec![
        tools::PLAIN_CLANG,
        "opt",
        "llc",
        "llvm-link",
        "llvm-ar",
        "llvm-nm",
        linker,
    ];
    all.extend(more);
    if options.has_debug {
        all.extend(debug);
    }
    if has_drivers && target.is_windows() {
        all.push("llvm-readobj");
    } else if has_drivers {
        all.push("llvm-objcopy");
        if target.is_apple() {
            all.retain(|it| *it != linker);
        } else if !target.is_android() {
            all.push("clang");
        }
    }
    if options.is_sanitized && target.is_apple() {
        // It says where its sanitizer is.
        all.push("clang");
    }
    all
}

/// What to make a library of.
#[derive(Clone, Debug)]
pub struct Library<'t> {
    /// `libNAME` is the start of its files' names, but on Windows, where that is `NAME`.
    pub name: &'t str,
    /// What [`translate`](crate::translate) gave for each crate.
    pub modules: Vec<Module>,
    /// More C files that are part of it, such as those with what the crates call.
    pub sources: Vec<PathBuf>,
    /// Cargo manifests of companion static libraries, relative to the repository root.
    /// An empty set selects the SDK-free linker.
    pub drivers: BTreeSet<PathBuf>,
    /// The names of all that it exports.
    pub exports: BTreeSet<String>,
    /// The names in C that it calls and only the process has which loads it. Any other that nothing has is refused, and on Windows
    /// each of these too, as a library there says which file has a name: `dlls` has those.
    pub host: BTreeSet<String>,
    /// More of these, of which it may take only some, as an extension of CPython's does of what its tables and its crates know.
    pub may_take: BTreeSet<String>,
    /// The same on Windows, by the name of the DLL that has them.
    pub dlls: BTreeMap<String, Dll>,
    /// Where the paths in debug information start. Those of the sources have to be below it.
    pub root: &'t Path,
    /// How far LLVM optimizes the modules, from 0 to 3.
    pub level: u32,
    /// How long each step may take.
    pub limit: Duration,
}

/// The module of a proven crate, by the package that came of its proof. It is refused if [`AXIOMS`] in its folder isn't what the proof
/// takes as given of C.
pub fn module(folder: &Path, binding: &Binding, options: &NativeOptions) -> Result<Module> {
    let package = proof::load(folder)?;
    // A report does without them, and most crates have none.
    let has_lines = options.has_simd_report && folder.join(LINES).exists();
    let lines = (options.has_debug || has_lines).then(|| Lines::read(folder));
    let lines = lines.transpose()?;
    let model_only = rattle_lower::library::config::model_only(package.folder())?;
    module_from(&package, binding, options, &model_only, lines.as_ref())
}

/// Like [`module`], reusing a preloaded [`VerifiedPackage`], `model_only` list, and optional [`Lines`]
/// across targets and binding kinds.
pub fn module_from(
    package: &VerifiedPackage,
    binding: &Binding,
    options: &NativeOptions,
    model_only: &[String],
    lines: Option<&Lines>,
) -> Result<Module> {
    let binding = binding
        .clone()
        .verify(package.folder(), &package.program, &package.interface)?;
    let request = Request {
        binding: Some(&binding),
        interface: Some(&package.interface),
        model_only,
        lines,
        ..Request::default()
    };
    translate(ProvenProgram::from(package), &request, options)
}

/// Compiles and settles `runtime.c` to LLVM IR once for `options` inside `work`, so multiple
/// library builds targeting the same platform can share the resulting `runtime.ll`.
pub fn compile_runtime(
    options: &NativeOptions,
    root: &Path,
    work: &Path,
    limit: Duration,
) -> Result<PathBuf> {
    std::fs::create_dir_all(work).map_err(|it| format!("{}: {it}", work.display()))?;
    let target = options.target();
    let source = work.join("runtime.c");
    let output = work.join("runtime.ll");
    let mut clang = whole::runtime(&source, options, Image::Library, &output)?;
    if options.has_debug {
        let headers = run_within(tools::plain_clang(target).arg("-print-resource-dir"), limit)?;
        clang.args(["-gline-tables-only", "-fdebug-compilation-dir=."]);
        clang.arg("-fasynchronous-unwind-tables");
        clang.arg(match target.is_windows() {
            true => "-gcodeview",
            false => "-gdwarf-5",
        });
        let folders = [
            (root, ""),
            (work, "mir2llvm/src/"),
            (Path::new(headers.trim()), "clang/"),
        ];
        for (from, to) in folders {
            clang.arg(format!("-ffile-prefix-map={}/={to}", from.display()));
        }
    }
    run_within(&mut clang, limit)?;
    whole::settle(&output)?;
    Ok(output)
}

pub use rattle_lower::binding::{AXIOMS, check_axioms};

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
    /// Has it be the extension of CPython's whose tables [`python::add`](crate::python::add) wrote to one of its modules.
    pub fn extend(&mut self, entry: Entry) -> Result<()> {
        if !self.exports.insert(entry.export.clone()) {
            return Err(format!("duplicate library export {}", entry.export));
        }
        match entry.dll {
            Some(it) => {
                let dll = self.dlls.entry(it.into()).or_default();
                for name in entry.functions {
                    if !dll.functions.insert(name.clone()) || dll.data.contains(&name) {
                        return Err(format!("duplicate DLL symbol {name}"));
                    }
                }
                for name in entry.data {
                    if !dll.data.insert(name.clone()) || dll.functions.contains(&name) {
                        return Err(format!("duplicate DLL symbol {name}"));
                    }
                }
            }
            None => {
                for name in entry.functions.into_iter().chain(entry.data) {
                    if !self.may_take.insert(name.clone()) {
                        return Err(format!("duplicate library symbol {name}"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Writes the libraries for the options' target, which have to be those of each module's translation, to this folder, and all that comes before them to a folder in it. This needs
    /// nothing of that target for a pure library, and drivers use the target SDK. Only sanitized ones have to be for this host.
    pub fn build(&self, options: &NativeOptions, folder: &Path) -> Result<Built> {
        self.build_with_runtime(options, folder, None)
    }

    /// Like [`Library::build`], optionally reusing a precompiled, pre-settled `runtime.ll`
    /// produced by [`compile_runtime`] for the same [`NativeOptions`].
    pub fn build_with_runtime(
        &self,
        options: &NativeOptions,
        folder: &Path,
        runtime_ir: Option<&Path>,
    ) -> Result<Built> {
        let target = options.target();
        if options.is_sanitized && NativeTarget::host() != Some(target) {
            return Err(format!(
                "only a library for this host is sanitized, and not one for {}",
                target.name()
            ));
        }
        tools::check_level(self.level)?;
        for it in &self.modules {
            it.check(options, Image::Library)?;
        }
        // Linkers write the paths that they get into debug information, so they run there and get none that starts elsewhere.
        let folder = &std::path::absolute(folder).map_err(|it| it.to_string())?;
        let work = folder.join("work");
        std::fs::create_dir_all(&work).map_err(|it| format!("{}: {it}", work.display()))?;
        let run = |command: &mut Command| run_within(command, self.limit);

        let mut modules = self.modules.clone();
        if modules.iter().any(|it| it.needs_wide) {
            modules.push(libcall::module(options.into(), Reach::Module)?);
        }
        let mut parts = Vec::new();
        for (index, own) in modules.iter().enumerate() {
            let module = save(work.join(format!("module{index}.ll")), &own.text)?;
            // AddressSanitizer has to see each module before it is linked with C that is sanitized already.
            if !options.is_sanitized {
                parts.push(module);
                continue;
            }
            let passes = tools::pipeline(self.level, options);
            let output = module.with_extension("bc");
            run(&mut tools::passes(&passes, &module, &output))?;
            parts.push(output);
        }
        let headers = match options.has_debug && (runtime_ir.is_none() || !self.sources.is_empty())
        {
            true => run(tools::plain_clang(target).arg("-print-resource-dir"))?,
            false => String::new(),
        };
        if let Some(prebuilt) = runtime_ir {
            parts.push(prebuilt.to_path_buf());
        } else {
            let source = work.join("runtime.c");
            let output = work.join("runtime.ll");
            let mut clang = whole::runtime(&source, options, Image::Library, &output)?;
            if options.has_debug {
                clang.args(["-gline-tables-only", "-fdebug-compilation-dir=."]);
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
            run(&mut clang)?;
            whole::settle(&output)?;
            parts.push(output);
        }
        for (index, source) in self.sources.iter().enumerate() {
            let output = work.join(format!("source{}.bc", index + 1));
            let mut clang = tools::compile(source, target, options.is_sanitized, &output);
            clang.arg("-emit-llvm");
            if options.has_debug {
                // Its types would lead to the headers of this host.
                clang.args(["-gline-tables-only", "-fdebug-compilation-dir=."]);
                // The rest has `uwtable` for them.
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
            run(&mut clang)?;
            parts.push(output);
        }

        let level = if options.is_sanitized { 0 } else { self.level };
        let public = self.exports.iter().map(String::as_str);
        whole::link(&parts, public, level, &work, self.limit)?;
        let object = work.join("whole.o");
        let mut llc = tools::llc(Path::new("only.bc"), self.level, Path::new("whole.o"));
        if options.has_debug && !target.is_apple() && !target.is_windows() {
            // GDB passes over what has no line, and shows the last one before it. So no function may follow another in one table.
            llc.arg("--function-sections");
        }
        run(llc.current_dir(&work))?;
        let names = |object: &Path, of: &str| -> Result<BTreeSet<String>> {
            let mut nm = tools::command("llvm-nm");
            nm.args(["--extern-only", "--format=just-symbols", of]);
            let printed = run(nm.arg(object))?;
            // Apple's compilers put a `_` before each.
            let name = |it: &str| match target.is_apple() {
                true => it.strip_prefix('_').unwrap_or(it).to_string(),
                false => it.to_string(),
            };
            // On Windows, LLVM names a constant of floats after its bits, so that a linker keeps one of each. No DLL exports them, and C
            // has no such name.
            let is_constant = |it: &str| {
                let kinds = ["__real@", "__xmm@", "__ymm@", "__zmm@"];
                // Rust std's ARM64 feature detector lives in .CRT$XCT.
                // Link.exe needs the /INCLUDE symbol in the COFF object.
                // It is never allowed in the DLL export table.
                let lse = target == NativeTarget::WindowsArm64
                    && it.starts_with("_RNvNtNtCs")
                    && it.ends_with("_3std3sys18configure_builtins13RUST_LSE_INIT");
                lse || (target.is_windows() && kinds.iter().any(|kind| it.starts_with(kind)))
            };
            let all = printed.lines().map(str::trim);
            Ok(all.filter(|it| !is_constant(it)).map(name).collect())
        };
        self.check_names(names(&object, "--defined-only")?)?;
        let mut undefined = names(&object, "--undefined-only")?;
        if !self.drivers.is_empty() {
            let drivers = self.compile_drivers(target)?;
            let mut supplied = BTreeSet::new();
            for archive in &drivers.archives {
                supplied.extend(names(archive, "--defined-only")?);
            }
            undefined.retain(|it| !supplied.contains(it));
            if target.is_android() {
                // The NDK toolchain supplies emulated TLS on API 26.
                undefined.remove("__emutls_get_address");
            }
            self.check_calls(options, &undefined, false)?;
            let filtered = self.combine(options, &work, &drivers)?;
            if target.is_apple() {
                self.check_apple_object(&filtered)?;
            } else {
                self.check_names(names(&filtered, "--defined-only")?)?;
            }
            let references = names(&filtered, "--undefined-only")?;
            if let Some(name) = references.iter().find(|name| {
                matches!(
                    name.as_str(),
                    "rust_eh_personality" | "_rust_eh_personality"
                ) || name.starts_with("__rust_")
            }) {
                return Err(format!(
                    "undefined Rust runtime symbol in filtered.o: {name}"
                ));
            }
            let filtered = if target.is_windows() {
                self.coff_archive(&work, &drivers, !references.is_disjoint(&supplied))?
            } else {
                filtered
            };
            let shared = self.link_sdk(options, folder, &drivers)?;
            self.check_shared(target, &shared)?;
            return self.finish(options, folder, shared, &filtered);
        }
        // llc introduces this call after globaldce, too late for a definition in runtime.c.
        let emulated = target.is_android() && undefined.remove("__emutls_get_address");
        if emulated {
            let source = save(work.join("android.c"), include_str!("android.c"))?;
            let support = work.join("android.o");
            run(&mut tools::compile(&source, target, false, &support))?;
            undefined.extend(names(&support, "--undefined-only")?);
        }
        self.check_calls(options, &undefined, emulated)?;

        let shared = self.link(
            options,
            folder,
            emulated || (target.is_windows() && undefined.contains("_tls_index")),
        )?;
        self.finish(options, folder, shared, &object)
    }

    fn finish(
        &self,
        options: &NativeOptions,
        folder: &Path,
        shared: PathBuf,
        object: &Path,
    ) -> Result<Built> {
        let target = options.target();
        let work = folder.join("work");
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
        if object.ends_with("linked.lib") {
            std::fs::copy(object, &archive).map_err(|e| e.to_string())?;
        } else {
            // Windows' format has the name of the object as it is given here.
            run_within(
                tools::command("llvm-ar")
                    .current_dir(&work)
                    // Without the time and the user, so that the same input gives the same file.
                    .arg("rcsD")
                    .arg(&archive)
                    .arg(object.file_name().ok_or("no object name")?),
                self.limit,
            )?;
        }
        Ok(Built {
            import: target.is_windows().then(|| import(&shared)),
            shared,
            archive,
            symbols,
        })
    }

    /// Moves what debuggers know out of the shared library, into a file beside it.
    fn split(&self, target: NativeTarget, folder: &Path, shared: &Path) -> Result<PathBuf> {
        let file = shared.file_name().unwrap_or_default().to_string_lossy();
        let run = |name: &str, arguments: &[&str]| {
            let mut tool = tools::command(name);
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
    fn link(&self, options: &NativeOptions, folder: &Path, has_tls: bool) -> Result<PathBuf> {
        let target = options.target();
        let work = folder.join("work");
        let mut linker = linker(options);
        linker.current_dir(folder).arg("work/whole.o");
        for it in stand_ins(
            target,
            &system(options, target.is_android() && has_tls),
            &work,
            self.limit,
        )? {
            linker.arg(it.strip_prefix(folder).unwrap_or(&it));
        }
        self.add_dlls(&mut linker, target, folder)?;
        self.link_pure(options, folder, has_tls, linker)
    }

    fn add_dlls(&self, linker: &mut Command, target: NativeTarget, folder: &Path) -> Result<()> {
        if !self.dlls.is_empty() {
            // Apart from the system's, of which one may have the same name.
            let own = folder.join("work/dlls");
            std::fs::create_dir_all(&own).map_err(|it| format!("{}: {it}", own.display()))?;
            for (file, dll) in &self.dlls {
                let mut names: Vec<String> = dll.functions.iter().cloned().collect();
                names.extend(dll.data.iter().map(|it| format!("{it} DATA")));
                let it = import_library(target, file, &names.join("\n"), &own, self.limit)?;
                linker.arg(it.strip_prefix(folder).unwrap_or(&it));
            }
        }
        Ok(())
    }

    fn link_pure(
        &self,
        options: &NativeOptions,
        folder: &Path,
        has_tls: bool,
        mut linker: Command,
    ) -> Result<PathBuf> {
        let (target, name) = (options.target(), self.name);
        let work = folder.join("work");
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
                let mut clang = tools::compile(&source, target, false, &support);
                if has_tls {
                    clang.arg("-DMIR2LLVM_TLS");
                }
                run_within(&mut clang, self.limit)?;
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
                if has_tls {
                    // A thread can outlive dlclose and still call the pthread key destructor.
                    linker.args(["work/android.o", "-z", "nodelete"]);
                }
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
    fn check_calls(
        &self,
        options: &NativeOptions,
        undefined: &BTreeSet<String>,
        emulated: bool,
    ) -> Result<()> {
        let target = options.target();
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
        if let (false, Some(it)) = (target.is_windows(), self.dlls.keys().next()) {
            return Err(format!(
                "only a library for Windows takes names from a file such as {it}"
            ));
        }
        // LLVM reads the address of a variable of another DLL's there, and the linker makes a function of ours that calls its own.
        let is_in_dll = |it: &str| {
            let variable = it.strip_prefix("__imp_");
            self.dlls.values().any(|dll| {
                dll.functions.contains(it) || variable.is_some_and(|it| dll.data.contains(it))
            })
        };
        let system = system(options, emulated);
        let system: BTreeSet<&str> = system.iter().flat_map(|it| it.1).copied().collect();
        let is_there = |it: &&String| {
            system.contains(it.as_str())
                || self.host.contains(*it)
                || self.may_take.contains(*it)
                || is_in_dll(it)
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
fn system(options: &NativeOptions, emulated: bool) -> Vec<Part> {
    let mut all = options.target().system().to_vec();
    if emulated {
        all.push((
            "libc.so",
            &[
                "pthread_getspecific",
                "pthread_key_create",
                "pthread_once",
                "pthread_setspecific",
            ],
        ));
    }
    if options.is_sanitized && options.target().is_apple() {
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
const WINDOWS_NAMES: [&str; 3] = ["__chkstk", "_fltused", "_tls_index"];

/// What a program is linked with to call this DLL. The static library has the name without `.dll`.
fn import(shared: &Path) -> PathBuf {
    shared.with_extension("dll.lib")
}
