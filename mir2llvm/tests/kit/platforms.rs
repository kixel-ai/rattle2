//! Programs in C for each target that call what `mir2llvm` writes, and where they run.
//!
//! They take a system's names from the same lists as a library does, so any host makes them all. A folder with a target's programs goes
//! to whichever system can run them: this one, an iPhone or simulator, Android's own C library on this host's Linux, an emulated Android, or another host.

use super::replay::{SUBJECTS, Subject};
use super::tools::{self, LIMIT, run};
use super::{Crate, caller, cases, foreign, lines};
use mir2llvm::library::{self, Built, Library};
use mir2llvm::system::{self, Part};
use mir2llvm::{Facts, NativeOptions, NativeTarget, Request, WINDOWS};
use rattle_ir::proof;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

type Result<T> = std::result::Result<T, String>;

/// How long all programs of a target may take, with their way to another host.
const ALL: Duration = Duration::from_secs(1200);

/// What the programs call beside what a library may.
fn more(target: NativeTarget) -> &'static [Part] {
    match target {
        _ if target.is_windows() => &[
            (
                "ucrtbase.dll",
                &["exit", "fegetround", "fesetround", "puts"],
            ),
            (
                "kernel32.dll",
                &[
                    "CloseHandle",
                    "CreateThread",
                    "RtlCaptureStackBackTrace",
                    "Sleep",
                    "WaitForSingleObject",
                ],
            ),
        ],
        _ if target.is_apple() => &[(
            "/usr/lib/libSystem.B.dylib",
            &[
                "backtrace",
                "exit",
                "fegetround",
                "fesetround",
                "pthread_create",
                "pthread_join",
                "puts",
                "sleep",
            ],
        )],
        _ if target.is_android() => &[
            ("libm.so", &["fegetround", "fesetround"]),
            (
                "libc.so",
                &[
                    "__libc_init",
                    "backtrace",
                    "exit",
                    "pthread_create",
                    "pthread_getspecific",
                    "pthread_join",
                    "pthread_key_create",
                    "pthread_once",
                    "pthread_setspecific",
                    "puts",
                    "sleep",
                ],
            ),
        ],
        _ => &[
            ("libm.so.6", &["fegetround", "fesetround"]),
            (
                "libc.so.6",
                &[
                    "__libc_start_main",
                    "backtrace",
                    "exit",
                    "pthread_create",
                    "pthread_join",
                    "puts",
                    "sleep",
                ],
            ),
        ],
    }
}

/// A program, and what it has to say.
pub struct Program {
    pub name: String,
    pub says: Says,
}

/// What a program says, beside how it ends.
pub enum Says {
    Nothing,
    /// Addresses in this library.
    Trace(PathBuf),
    /// What GDB sees in a library that LLVM optimized this far.
    Debugger(u32),
}

/// The programs of a target.
pub struct Programs {
    target: NativeTarget,
    /// Everything that goes to the system which runs them.
    run: PathBuf,
    /// Everything else.
    work: PathBuf,
    stand_ins: Vec<PathBuf>,
    all: Vec<Program>,
}

impl Programs {
    /// Makes all of them.
    pub fn build(root: &Path, folder: &Path, target: NativeTarget) -> Result<Programs> {
        let mut programs = Programs::new(folder, target)?;
        programs.runtime(root)?;
        programs.crossings()?;
        programs.library(root)?;
        programs.traces(root)?;
        for subject in &SUBJECTS {
            for level in [0, 3] {
                programs.cases(root, subject, level)?;
            }
        }
        programs.list()
    }

    /// Makes only those that no replay is like: of the runtime and of a library.
    pub fn of_library(root: &Path, folder: &Path, target: NativeTarget) -> Result<Programs> {
        let mut programs = Programs::new(folder, target)?;
        programs.runtime(root)?;
        programs.library(root)?;
        programs.traces(root)?;
        programs.list()
    }

    fn new(folder: &Path, target: NativeTarget) -> Result<Programs> {
        let (run, work) = (folder.join("run"), folder.join("work"));
        if run.exists() {
            std::fs::remove_dir_all(&run).map_err(|it| format!("{}: {it}", run.display()))?;
        }
        for it in [&run, &work] {
            std::fs::create_dir_all(it).map_err(|error| format!("{}: {error}", it.display()))?;
        }
        let parts = [target.system(), more(target)].concat();
        Ok(Programs {
            target,
            stand_ins: system::stand_ins(target, &parts, &work, LIMIT)?,
            run,
            work,
            all: Vec::new(),
        })
    }

    /// Writes what the system that runs them needs to know.
    fn list(self) -> Result<Programs> {
        let names: String = self.all.iter().map(|it| format!("{}\n", it.name)).collect();
        tools::save(self.run.join("programs.txt"), &names)?;
        let script = include_str!("../programs/run.sh");
        tools::save(self.run.join("run.sh"), script)?;
        Ok(self)
    }

    fn options(&self, level: u32) -> NativeOptions {
        NativeOptions {
            facts: Facts::ALL,
            is_checked: level == 0,
            ..NativeOptions::new(self.target)
        }
    }

    /// Compiles a file in C, with these arguments too.
    fn c(&self, source: &Path, arguments: &[&str]) -> Result<PathBuf> {
        let name = source.file_stem().and_then(|it| it.to_str());
        let output = self.work.join(name.unwrap_or("c")).with_extension("o");
        let mut clang = tools::plain_clang(self.target);
        clang.args(["-std=c23", "-Wall", "-Wextra", "-Werror", "-c"]);
        if !self.target.is_windows() {
            clang.arg("-fPIE");
        }
        run(clang.args(arguments).arg(source).arg("-o").arg(&output))?;
        Ok(output)
    }

    /// Compiles this text in C.
    fn text(&self, name: &str, text: &str, arguments: &[&str]) -> Result<PathBuf> {
        let source = tools::save(self.work.join(format!("{name}.c")), text)?;
        self.c(&source, arguments)
    }

    /// The runtime of this text, which counts the blocks that it has.
    fn counted(&self, root: &Path, name: &str, text: &str) -> Result<[PathBuf; 2]> {
        let names = ["malloc", "calloc", "free", "posix_memalign"];
        let mut arguments: Vec<String> = names
            .iter()
            .map(|it| format!("-D{it}=counted_{it}"))
            .collect();
        arguments
            .extend(["malloc", "free"].map(|it| format!("-D_aligned_{it}=counted_aligned_{it}")));
        let mut arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        arguments.push("-O2");
        Ok([
            self.text(name, text, &arguments)?,
            self.c(&root.join("mir2llvm/tests/programs/counted.c"), &["-O1"])?,
        ])
    }

    /// Links a program, and adds it to the list.
    fn link(&mut self, name: String, inputs: &[PathBuf]) -> Result<()> {
        let target = self.target;
        let end = if target.is_windows() { ".exe" } else { "" };
        let name = format!("{name}{end}");
        let output = self.run.join(&name);
        let mut linker = system::linker(&NativeOptions::new(target));
        linker.args(inputs).args(&self.stand_ins);
        if target.is_windows() {
            let support = self.text("windows", WINDOWS, &["-O1", "-DMIR2LLVM_TLS"])?;
            linker
                .args(["/entry:start", "/subsystem:console"])
                .arg(support);
            linker.arg(format!("/out:{}", output.display()));
        } else {
            if target.is_android() {
                // Stand in for the NDK's compiler-rt when the program links the static archive.
                linker.arg(self.text("android", include_str!("../../src/android.c"), &["-O2"])?);
            }
            linker.arg("-o").arg(&output);
        }
        if target == NativeTarget::IosArm64 {
            // iOS can't spawn programs. Load each one beside the libraries it tests.
            linker.args([
                "-dylib",
                "-exported_symbol",
                "_main",
                "-rpath",
                "@loader_path",
            ]);
            linker.args(["-install_name", &format!("@rpath/{name}.dylib")]);
        } else if target.is_apple() {
            linker.args(["-rpath", "@executable_path"]);
        } else {
            let start = include_str!("../programs/start.c");
            linker.arg(self.text("start", start, &["-O1"])?);
        }
        if !target.is_apple() && !target.is_windows() {
            let loader = match target {
                _ if target.is_android() => "/system/bin/linker64",
                NativeTarget::LinuxX64 => "/lib64/ld-linux-x86-64.so.2",
                _ => "/lib/ld-linux-aarch64.so.1",
            };
            linker.args(["-pie", "--eh-frame-hdr", "-dynamic-linker", loader]);
        }
        run(&mut linker)?;
        self.all.push(Program {
            name,
            says: Says::Nothing,
        });
        Ok(())
    }

    /// What asks of the runtime all that MIR does.
    fn runtime(&mut self, root: &Path) -> Result<()> {
        let source = root.join("mir2llvm/tests/programs/runtime.c");
        let options = self.options(1);
        let wide = tools::save(
            self.work.join("runtime-wide.ll"),
            &mir2llvm::wide(options)?.text,
        )?;
        let wide = tools::object(&wide, 1, &options)?;
        let mut inputs = vec![self.c(&source, &["-O1"])?];
        inputs.push(wide.clone());
        inputs.extend(self.counted(root, "counted_runtime", mir2llvm::RUNTIME)?);
        self.link("runtime".into(), &inputs)?;
        if self.target.is_apple() {
            let older = format!("#define MIR2LLVM_OLD_APPLE 1\n{}", mir2llvm::RUNTIME);
            inputs.truncate(1);
            inputs.push(wide);
            inputs.extend(self.counted(root, "older", &older)?);
            self.link("runtime-older".into(), &inputs)?;
        }
        Ok(())
    }

    /// The random functions that cross to C and back.
    fn crossings(&mut self) -> Result<()> {
        let cases = cases::Cases::new(1, cases::COUNT);
        let (interface, binding) = (cases.interface(), cases.binding());
        let program = rattle_ir::parse::parse(&cases.mir())?;
        let binding = super::checked(&binding, &program, &interface)?;
        for level in [0, 3] {
            let request = Request {
                binding: Some(&binding),
                interface: Some(&interface),
                ..Request::default()
            };
            let options = self.options(level);
            let text = super::translate(&cases.mir(), &request, options)?;
            let module = tools::save(self.work.join("crossings.ll"), &text)?;
            let inputs = [
                self.text("cases", &cases.c(), &[&format!("-O{level}"), "-Wno-unused"])?,
                tools::object(&module, level, &options)?,
                self.text("runtime", mir2llvm::RUNTIME, &["-O2"])?,
            ];
            self.link(format!("crossings-O{level}"), &inputs)?;
        }
        Ok(())
    }

    /// The libraries of [`shipped`], the calls of `c_abi` that the interpreter recorded, and a few of `wide.mir`.
    fn library(&mut self, root: &Path) -> Result<()> {
        let own = root.join("rattle/c_abi_models");
        let foreign = foreign(&own)?;
        let interface = proof::package(&own)?.interface;
        let calls = proof::read(&own.join("mir/calls.txt"))?;
        let (text, _) = caller::program(&interface, &foreign.binding, &calls)?;
        let callers = [
            ("c_abi", self.text("calls", &text, &["-O1"])?),
            (
                "wide",
                self.c(&root.join("mir2llvm/tests/programs/wide.c"), &["-O1"])?,
            ),
        ];
        for level in [0, 3] {
            let options = self.options(level);
            self.called(root, &format!("ours{level}"), level, &options, &callers)?;
        }
        Ok(())
    }

    /// Programs that ask the system who called a library with debug information, and what [`lines`] has to say of it.
    fn traces(&mut self, root: &Path) -> Result<()> {
        let caller = root.join("mir2llvm/tests/programs/lines.c");
        let caller = self.c(&caller, &["-O1", "-fasynchronous-unwind-tables"])?;
        for level in [0, 3] {
            let mut options = self.options(level);
            options.has_debug = true;
            let end = format!("O{level}");
            let own = self.work.join(format!("traced-{end}"));
            let (built, _) = shipped(root, &format!("traced{end}"), &own, level, &options)?;
            self.adds(&built.shared)?;
            let library = built.import.unwrap_or(built.shared.clone());
            let inputs = [caller.clone(), library];
            self.link(format!("lines-{end}"), &inputs)?;
            if let Some(it) = self.all.last_mut() {
                it.says = Says::Trace(built.shared);
            }
            if self.has_debugger() {
                self.adds(built.symbols.as_ref().ok_or("a library without symbols")?)?;
                let name = format!("gdb-{end}");
                let script = lines::DEBUGGER.replace("PROGRAM", &format!("lines-{end}"));
                tools::save(self.run.join(&name), &script)?;
                self.all.push(Program {
                    name,
                    says: Says::Debugger(level),
                });
            }
        }
        tools::save(self.run.join("debugger.gdb"), lines::DEBUGGED)?;
        Ok(())
    }

    /// Whether it is a system that may have GDB. No program on macOS may debug another unless a person turned that on.
    fn has_debugger(&self) -> bool {
        matches!(
            self.target,
            NativeTarget::LinuxX64 | NativeTarget::LinuxArm64
        )
    }

    /// Has this file go along to where the programs run.
    fn adds(&self, file: &Path) -> Result<()> {
        let name = file.file_name().ok_or("a file without a name")?;
        std::fs::copy(file, self.run.join(name)).map_err(|it| it.to_string())?;
        Ok(())
    }

    /// Makes one of these libraries, and links each caller with it, shared and static.
    fn called(
        &mut self,
        root: &Path,
        library: &str,
        level: u32,
        options: &NativeOptions,
        callers: &[(&str, PathBuf)],
    ) -> Result<()> {
        let (built, _) = shipped(root, library, &self.work, level, options)?;
        self.adds(&built.shared)?;
        let shared = built.import.unwrap_or(built.shared);
        for (kind, library) in [("shared", shared), ("static", built.archive)] {
            for (name, caller) in callers {
                let inputs = [caller.clone(), library.clone()];
                self.link(format!("{name}-{kind}-O{level}"), &inputs)?;
            }
        }
        Ok(())
    }

    /// The functions of a crate that the interpreter ran on many inputs, if its MIR has them.
    fn cases(&mut self, root: &Path, subject: &Subject, level: u32) -> Result<()> {
        let mut own = Crate::read(&root.join("rattle").join(subject.name))?;
        own.stand_ins.clear();
        let recorded = own.recorded()?;
        if recorded.is_empty() {
            return Ok(());
        }
        let options = self.options(level);
        let text = own.translate(&recorded, &options)?;
        let module = tools::save(self.work.join(format!("{}.ll", subject.name)), &text)?;
        let path = own.folder.join("mir/cases.txt");
        let cases = std::fs::read_to_string(&path).map_err(|it| format!("{path:?}: {it}"))?;
        let mut text = include_str!("../programs/cases.c").to_string();
        let mut main = String::new();
        for path in &recorded {
            let (symbol, name) = (mir2llvm::symbol(path), super::end(path));
            let own = cases
                .lines()
                .filter_map(|it| it.strip_prefix(name)?.strip_prefix(' '));
            let own = own.fold(String::new(), |all, it| all + it + "\n");
            let own = tools::save(self.work.join(format!("{}-{name}.txt", subject.name)), &own)?;
            let _ = writeln!(
                text,
                "static const char cases_{name}[] = {{\n#embed \"{}\" suffix(,)\n0}};",
                own.display()
            );
            let _ = writeln!(text, "uint64_t {symbol}(const struct bytes *);");
            let _ = writeln!(main, "  compare(\"{path}\", {symbol}, cases_{name});");
        }
        let _ = writeln!(
            text,
            "int main(void) {{\n{main}  return failures == 0 ? 0 : 3;\n}}"
        );
        let programs = format!("-I{}", root.join("mir2llvm/tests/programs").display());
        let wide = tools::save(self.work.join("wide.ll"), &mir2llvm::wide(options)?.text)?;
        let mut inputs = vec![
            self.text("cases", &text, &["-O1", &programs])?,
            tools::object(&module, level, &options)?,
            tools::object(&wide, level, &options)?,
        ];
        inputs.extend(self.counted(root, "counted_runtime", mir2llvm::RUNTIME)?);
        self.link(format!("{}-O{level}", subject.name), &inputs)
    }

    /// Makes a minimal runnable bundle directory (`run/` + `work/`, `programs.txt`, `run.sh`) for probe tests.
    pub fn bundle(folder: &Path, target: NativeTarget, all: Vec<Program>) -> Result<Programs> {
        let (run, work) = (folder.join("run"), folder.join("work"));
        for it in [&run, &work] {
            std::fs::create_dir_all(it).map_err(|error| format!("{}: {error}", it.display()))?;
        }
        Programs {
            target,
            run,
            work,
            stand_ins: Vec::new(),
            all,
        }
        .list()
    }

    pub fn run_dir(&self) -> &Path {
        &self.run
    }

    /// Runs them all there, and says how many ended as they have to.
    pub fn run(&self, root: &Path, place: &Place) -> Result<String> {
        let mut command = self.command(root, place)?;
        let said = tools::run_within(&mut command, ALL)?;
        self.parse(root, &said)
    }

    pub fn command(&self, root: &Path, place: &Place) -> Result<Command> {
        Ok(match place {
            Place::Here(prefix) => {
                let mut command = Command::new("bash");
                command.arg(self.run.join("run.sh")).args(prefix);
                command
            }
            Place::Emulator => {
                let script = include_str!("../programs/emulator.sh");
                let script = tools::save(self.work.join("emulator.sh"), script)?;
                let mut command = Command::new("bash");
                command.arg(script).arg(&self.run);
                command
            }
            Place::Device => {
                let mut command = Command::new("python3");
                command.arg(root.join("mir2llvm/tests/programs/ios.py"));
                command.arg(&self.run).arg(self.target.triple());
                // Use Xcode's tools and iPhone SDK outside Nix.
                command.env_remove("DEVELOPER_DIR").env_remove("SDKROOT");
                command
            }
            Place::There {
                host,
                folder,
                prefix,
            } => {
                // It gets a folder of its own, which is gone after that.
                let there = format!(
                    "it=$(mktemp -d {folder}/mir2llvm.XXXXXX) && trap 'cd / && rm -rf \"$it\"' EXIT && cd \"$it\" && tar xf - && bash run.sh {prefix}"
                );
                let mut command = Command::new("bash");
                command.args([
                    "-euo",
                    "pipefail",
                    "-c",
                    "COPYFILE_DISABLE=1 tar cf - -C \"$1\" . | ssh -S none \"$2\" \"$3\"",
                    "bash",
                ]);
                command.arg(&self.run).args([host, &there]);
                command
            }
        })
    }

    pub fn parse(&self, root: &Path, said: &str) -> Result<String> {
        let (mut wrong, mut skipped) = (String::new(), 0);
        let mut rest = said;
        for it in &self.all {
            let mark = format!("\n= {} ", it.name);
            let (own, after) = rest
                .split_once(&mark)
                .ok_or(format!("{} didn't run: {rest}", it.name))?;
            let (code, after) = after.split_once('\n').ok_or("a program without a code")?;
            rest = after;
            let status = code.trim();
            let outcome: Result<()> = match (status, &it.says) {
                ("0", Says::Nothing) => Ok(()),
                ("0", Says::Trace(library)) => lines::check_trace(root, library, own),
                (status, Says::Debugger(_)) if status == lines::NO_DEBUGGER => {
                    skipped += 1;
                    continue;
                }
                ("0", Says::Debugger(level)) => lines::check_debugger(root, own, *level),
                _ => Err(format!("it ended with {status}:\n{own}")),
            };
            if let Err(error) = outcome {
                let _ = writeln!(wrong, "{}: {error}", it.name);
            }
        }
        match wrong.is_empty() {
            true if skipped > 0 => Ok(format!(
                "{} programs, and {skipped} more need GDB",
                self.all.len() - skipped
            )),
            true => Ok(format!("{} programs", self.all.len())),
            false => Err(wrong),
        }
    }

    /// Puts what an Android system has for each program beside them.
    fn add_android(&self) -> Result<()> {
        let folder = std::env::var_os("MIR2LLVM_ANDROID")
            .ok_or("only `just platforms` has Android's C library")?;
        let arch = if self.target.is_arm() {
            "arm64"
        } else {
            "x86_64"
        };
        let own = PathBuf::from(folder).join(arch);
        for it in std::fs::read_dir(&own).map_err(|it| format!("{}: {it}", own.display()))? {
            let it = it.map_err(|it| it.to_string())?;
            let to = self.run.join(it.file_name());
            std::fs::copy(it.path(), to).map_err(|it| it.to_string())?;
        }
        Ok(())
    }

    /// Where a target's programs run: on the host with this name, or on this one if it can. `None` if it can't.
    pub fn place(&self, host: Option<&str>) -> Result<Option<Place>> {
        let target = self.target;
        if host == Some("device") {
            return match target == NativeTarget::IosArm64 && cfg!(target_os = "macos") {
                true => Ok(Some(Place::Device)),
                false => Err("only ios-arm64 on a Mac can run @device".into()),
            };
        }
        if host == Some("emulator") {
            return match target.is_android() && std::env::var_os("ANDROID_HOME").is_some() {
                true => Ok(Some(Place::Emulator)),
                false => Err("only `just android` has an emulator, and that is Android's".into()),
            };
        }
        if target.is_android() {
            self.add_android()?;
        }
        if let Some(host) = host {
            let (host, folder) = host.split_once(':').unwrap_or((host, "/tmp"));
            let prefix = if target.is_android() {
                "./linker64"
            } else {
                ""
            };
            return Ok(Some(Place::There {
                host: host.into(),
                folder: folder.into(),
                prefix: prefix.into(),
            }));
        }
        let own = tools::host();
        let is_same = own.is_arm() == target.is_arm();
        let is_linux = matches!(own, NativeTarget::LinuxX64 | NativeTarget::LinuxArm64);
        Ok(match target {
            _ if target == own => Some(Place::Here(Vec::new())),
            _ if target.is_android() && is_linux && is_same => {
                Some(Place::Here(vec!["./linker64".into()]))
            }
            NativeTarget::IosSimulatorArm64 if own == NativeTarget::MacArm64 => simulator()?,
            NativeTarget::MacX64 if own == NativeTarget::MacArm64 => {
                // Only a Mac with Rosetta runs that.
                let mut probe = Command::new("/usr/bin/arch");
                let is_there = run(probe.args(["-x86_64", "/usr/bin/true"])).is_ok();
                is_there.then(|| Place::Here(Vec::new()))
            }
            _ => None,
        })
    }
}

/// Makes a library of `c_abi`, and of `wide.mir` and `local.mir` for what LLVM calls by itself. The names are all that it exports.
pub fn shipped(
    root: &Path,
    name: &str,
    folder: &Path,
    level: u32,
    options: &NativeOptions,
) -> Result<(Built, BTreeSet<String>)> {
    let own = root.join("rattle/c_abi_models");
    let foreign = foreign(&own)?;
    let wide = [
        "wide::unsigned",
        "wide::signed",
        "wide::floats",
        "wide::rounds",
    ]
    .map(String::from);
    let request = Request {
        exports: &wide,
        ..Request::default()
    };
    let mut modules = vec![
        library::module(&own, &foreign.binding, options)?,
        super::module(include_str!("../wide.mir"), &request, options)?,
    ];
    let mut exports: BTreeSet<String> = foreign.binding.exports.values().cloned().collect();
    exports.extend(wide.iter().map(|it| mir2llvm::symbol(it)));
    let request = Request {
        exports: &["local::next".into(), "local::other".into()],
        ..Request::default()
    };
    modules.push(super::module(
        include_str!("../local.mir"),
        &request,
        options,
    )?);
    exports.extend(request.exports.iter().map(|it| mir2llvm::symbol(it)));
    let library = Library {
        name,
        root,
        modules,
        sources: foreign.sources,
        drivers: Default::default(),
        exports: exports.clone(),
        host: foreign.host,
        may_take: BTreeSet::new(),
        dlls: BTreeMap::new(),
        level,
        limit: LIMIT,
    };
    Ok((library.build(options, folder)?, exports))
}

/// Where programs run.
pub enum Place {
    /// On this host, after these words.
    Here(Vec<String>),
    /// On an Android of its own, which this host emulates.
    Emulator,
    /// On a paired iPhone over USB, only when explicitly requested.
    Device,
    /// On another, in a folder below this one.
    There {
        host: String,
        folder: String,
        prefix: String,
    },
}

/// An iPhone of Xcode's, which has to be neither booted nor shown for that. `None` without Xcode.
fn simulator() -> Result<Option<Place>> {
    let xcrun = "/usr/bin/xcrun";
    let mut list = Command::new(xcrun);
    list.args(["simctl", "list", "devices", "available", "iOS"]);
    // Nix's own SDK has no simulator.
    list.env_remove("DEVELOPER_DIR").env_remove("SDKROOT");
    let Ok(all) = run(&mut list) else {
        return Ok(None);
    };
    let is_id = |it: &&str| it.len() == 36 && it.matches('-').count() == 4;
    let Some(id) = all.split(['(', ')']).find(is_id) else {
        return Ok(None);
    };
    let words = [
        "env",
        "-u",
        "DEVELOPER_DIR",
        "-u",
        "SDKROOT",
        xcrun,
        "simctl",
        "spawn",
        "-s",
        id,
    ];
    Ok(Some(Place::Here(words.map(String::from).into())))
}
