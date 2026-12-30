//! Writes, compiles and runs the program of each language that makes the calls of a case. The replay of the recorded calls writes most
//! of them, and each runs as the tests of that language do: with AddressSanitizer, and what the language itself checks.

use crate::bind::{self, Bound, Extra, Tamper, write_all};
use crate::language::Language;
use crate::rattle::{Compiled, run};
use crate::walk::Recorded;
use crate::{Error, c, cpp, go, kotlin, python, swift, write};
use mir2llvm::python::Abi as PythonAbi;
use serde_json::Value as Json;
use snek_ffi::abi::Abi;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where a language found something wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Rattle or the interpreter, before any language.
    Rattle,
    /// `snek ffi` or `snek js`, or Rattle refused their glue.
    Bind,
    /// `mir2llvm-tv` found a difference.
    Validate,
    /// The compiler of the language refused the bindings, or what calls them.
    Compile,
    /// An answer is another one, or something that has to be refused isn't.
    Run,
}

pub type Done<T> = Result<T, (Stage, Error)>;

pub trait At<T> {
    fn at(self, stage: Stage) -> Done<T>;
}

impl<T, E: Into<Error>> At<T> for Result<T, E> {
    fn at(self, stage: Stage) -> Done<T> {
        self.map_err(|it| (stage, it.into()))
    }
}

/// The compilers and engines that aren't in the shell of LLVM, which `run.sh` finds.
pub struct Tools {
    root: PathBuf,
}

/// What a language is to run.
pub struct Task<'a> {
    pub tools: &'a Tools,
    pub calls: Vec<Json>,
    /// A folder of its own.
    pub out: PathBuf,
    pub tamper: Option<Tamper>,
}

impl Tools {
    pub fn of(root: PathBuf) -> Tools {
        Tools { root }
    }

    fn given(&self, name: &str) -> Result<PathBuf, Error> {
        let it = std::env::var_os(name)
            .ok_or_else(|| format!("{name} isn't set, as `snek-ffi-fuzz/run.sh` does"))?;
        Ok(it.into())
    }

    /// A command in one of the flake's shells.
    fn shell(&self, name: &str, command: &str) -> Command {
        let mut it = Command::new("nix");
        it.args([
            "develop",
            &format!("{}#{name}", self.root.display()),
            "--command",
            command,
        ]);
        it
    }

    /// The runtime of the libraries' AddressSanitizer, which has to be there before an engine allocates.
    fn preload(&self, command: &mut Command) -> Result<(), Error> {
        let resources = self.given("FUZZ_ASAN")?;
        match cfg!(target_os = "macos") {
            true => command.env(
                "DYLD_INSERT_LIBRARIES",
                resources.join("lib/darwin/libclang_rt.asan_osx_dynamic.dylib"),
            ),
            false => {
                let name = format!("lib/linux/libclang_rt.asan-{}.so", std::env::consts::ARCH);
                command.env("LD_PRELOAD", resources.join(name))
            }
        };
        Ok(())
    }
}

impl Task<'_> {
    fn recorded(&self) -> [Recorded; 1] {
        let calls = self.calls.iter().cloned().enumerate();
        [Recorded {
            module: None,
            of: "fuzzed".into(),
            calls: calls.map(|(n, it)| (n + 1, it)).collect(),
        }]
    }

    pub fn native(&self, language: Language, bound: &Bound, library: &Path) -> Done<()> {
        match language {
            Language::C | Language::Cpp => self.c(bound, library, language == Language::Cpp),
            Language::Go => self.go(bound, library),
            Language::Swift => self.swift(bound, library),
            Language::Kotlin => self.kotlin(bound, library),
            it => Err(format!("nothing here runs {}", it.name())).at(Stage::Bind),
        }
    }

    fn c(&self, bound: &Bound, library: &Path, is_cpp: bool) -> Done<()> {
        let abi = Abi::new(&bound.library.api, &bound.library.name).at(Stage::Bind)?;
        let files = if is_cpp {
            snek_ffi::cpp::files(&bound.library)
        } else {
            snek_ffi::files(&bound.library)
        };
        // C++ includes the header of C.
        write_all(&self.out, files.at(Stage::Bind)?, self.tamper).at(Stage::Bind)?;
        if is_cpp {
            write_all(
                &self.out,
                snek_ffi::files(&bound.library).at(Stage::Bind)?,
                None,
            )
            .at(Stage::Bind)?;
        }
        let text = if is_cpp {
            cpp::program(&abi, &self.recorded(), &[])
        } else {
            c::program(&abi, &self.recorded(), &[])
        };
        let source = self
            .out
            .join(if is_cpp { "replay.cpp" } else { "replay.c" });
        write(&source, &text.at(Stage::Bind)?).at(Stage::Bind)?;
        let program = self.out.join("replay");
        let compiler = self
            .tools
            .given(if is_cpp { "FUZZ_CXX" } else { "FUZZ_CC" })
            .at(Stage::Compile)?;
        let mut command = Command::new(compiler);
        command
            .env("NIX_HARDENING_ENABLE", "")
            .arg(if is_cpp { "-std=c++23" } else { "-std=c11" });
        command
            .arg("-I")
            .arg(self.out.join("include"))
            .arg("-I")
            .arg(self.tools.root.join("snek-ffi/replay"))
            .arg("-D_GNU_SOURCE");
        command.args([
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-unused-variable",
            "-fsanitize=address,undefined",
        ]);
        // A trap needs no runtime.
        command.arg(match cfg!(target_os = "macos") {
            true => "-fsanitize-trap=undefined",
            false => "-fsanitize-undefined-trap-on-error",
        });
        if is_cpp {
            command.args(["-Wno-missing-field-initializers", "-Wno-pessimizing-move"]);
            command.args(["-Wno-redundant-move", "-Wno-tautological-compare"]);
        }
        let beside = library.parent().unwrap_or(Path::new("."));
        command
            .arg(&source)
            .arg(library)
            .arg(format!("-Wl,-rpath,{}", beside.display()));
        run(command.arg("-lpthread").arg("-o").arg(&program)).at(Stage::Compile)?;
        // The folder would have cases of a crate, and there are none.
        run(Command::new(program)
            .env("ASAN_OPTIONS", "detect_leaks=1")
            .arg(&self.out))
        .at(Stage::Run)?;
        Ok(())
    }

    fn go(&self, bound: &Bound, library: &Path) -> Done<()> {
        let abi = Abi::new(&bound.library.api, &bound.library.name).at(Stage::Bind)?;
        write_all(
            &self.out,
            snek_ffi::go::files(&bound.library).at(Stage::Bind)?,
            self.tamper,
        )
        .at(Stage::Bind)?;
        for it in ["go.mod", "replay_test.go"] {
            std::fs::copy(
                self.tools.root.join("snek-ffi/go").join(it),
                self.out.join(it),
            )
            .at(Stage::Bind)?;
        }
        let text = go::program(&abi, &self.recorded(), &[]).at(Stage::Bind)?;
        write(&self.out.join("fuzzed_replay_test.go"), &text).at(Stage::Bind)?;
        let beside = library.parent().unwrap_or(Path::new("."));
        let program = self.out.join("replay.test");
        let command = |arguments: &[&str]| {
            let mut it = self.tools.shell("go", "go");
            it.arg("-C").arg(&self.out).args(arguments);
            it.envs([
                ("GOEXPERIMENT", "cgocheck2"),
                ("GOTOOLCHAIN", "local"),
                ("GOPROXY", "off"),
                ("GOFLAGS", ""),
            ]);
            it.env(
                "CGO_LDFLAGS",
                format!("{} -Wl,-rpath,{}", library.display(), beside.display()),
            );
            it
        };
        // Go's own AddressSanitizer uses the C compiler's runtime, which the library shares then. A Mac's has none.
        let mut build = command(&["test", "-c", "-o"]);
        build.arg(&program);
        if !cfg!(target_os = "macos") {
            build.arg("-asan");
        }
        run(build.arg(".")).at(Stage::Compile)?;
        run(Command::new(program).args(["-test.timeout", "60s"])).at(Stage::Run)?;
        Ok(())
    }

    /// As `snek-ffi/swift/run.sh`: a client in a module of its own, where all that the bindings keep private stays so.
    fn swift(&self, bound: &Bound, library: &Path) -> Done<()> {
        let abi = Abi::new(&bound.library.api, &bound.library.name).at(Stage::Bind)?;
        let files = snek_ffi::swift::files(&bound.library).at(Stage::Bind)?;
        write_all(&self.out, files, self.tamper).at(Stage::Bind)?;
        let header = snek_ffi::files(&bound.library).at(Stage::Bind)?;
        write_all(&self.out, header, None).at(Stage::Bind)?;
        let text = swift::program(&abi, &self.recorded(), &[], "").at(Stage::Bind)?;
        write(&self.out.join("replay.swift"), &text).at(Stage::Bind)?;
        let compile = || {
            let mut it = self.tools.shell("swift", "swiftc");
            it.current_dir(&self.out).args([
                "-parse-as-library",
                "-swift-version",
                "6",
                "-enable-experimental-feature",
                "Lifetimes",
                "-sanitize=address",
                "-I",
                "swift",
            ]);
            it
        };
        let mut bindings = compile();
        // The client needn't use all that it gets, but nobody should see a warning of the bindings.
        bindings.args(["-warnings-as-errors", "-module-name", "Bindings"]);
        bindings.args(["-emit-module", "-emit-module-path"]);
        bindings.args(["Bindings.swiftmodule", "-c"]);
        bindings.arg(format!("swift/{}.swift", bound.library.name));
        run(bindings.args(["-o", "binding.o"])).at(Stage::Compile)?;
        let beside = library.parent().unwrap_or(Path::new("."));
        let mut client = compile();
        client.args(["-I", ".", "replay.swift", "binding.o"]);
        client.arg(library).args(["-Xlinker", "-rpath", "-Xlinker"]);
        client.arg(beside).args(["-Xlinker", "-z", "-Xlinker"]);
        run(client.args(["separate-code", "-o", "replay"])).at(Stage::Compile)?;
        run(Command::new(self.out.join("replay")).env("ASAN_OPTIONS", "detect_leaks=1"))
            .at(Stage::Run)?;
        Ok(())
    }

    fn kotlin(&self, bound: &Bound, library: &Path) -> Done<()> {
        let abi = Abi::new(&bound.library.api, &bound.library.name).at(Stage::Bind)?;
        write_all(
            &self.out,
            snek_ffi::kotlin::files(&bound.library).at(Stage::Bind)?,
            self.tamper,
        )
        .at(Stage::Bind)?;
        let text = kotlin::program(&abi, &self.recorded(), &[], "").at(Stage::Bind)?;
        write(&self.out.join("Check.kt"), &text).at(Stage::Bind)?;
        let beside = library.parent().unwrap_or(Path::new("."));
        let shell = |script: &str| {
            let mut it = self.tools.shell("kotlin", "bash");
            it.arg("-euc")
                .arg(script)
                .arg("bash")
                .arg(&self.out)
                .arg(beside);
            it
        };
        run(&mut shell(
            r#"cd "$1"
kotlinc compileOnly/FastNative.kt -d annotations.jar
kotlinc -nowarn -cp "annotations.jar:$COROUTINES" kotlin/*.kt Check.kt -d tests.jar"#,
        ))
        .at(Stage::Compile)?;
        let java = r#"cd "$1"
java -Xcheck:jni -Djava.library.path="$2" -cp "tests.jar:$KOTLIN_STDLIB:$COROUTINES" CheckKt"#;
        let told = run(&mut shell(java)).at(Stage::Run)?;
        // The JVM only warns of what JNI doesn't allow.
        match told.contains("WARNING in native method")
            || told.contains("FATAL ERROR in native method")
        {
            true => Err(told).at(Stage::Run),
            false => Ok(()),
        }
    }

    pub fn python(&self, bound: &Bound) -> Done<()> {
        let name = &bound.library.name;
        let package = self.out.join("package");
        write_all(
            &package,
            snek_ffi::python::files(&bound.library).at(Stage::Bind)?,
            self.tamper,
        )
        .at(Stage::Bind)?;
        let api = snek_ffi::collect::with_parts(&bound.library.api).at(Stage::Bind)?;
        // By name on the one, and by place on the other.
        let versions = [
            ("newest", PythonAbi::Abi3, "abi3", false),
            ("free-threaded", PythonAbi::Abi3t, "abi3t", true),
        ];
        std::thread::scope(|scope| {
            let api = &api;
            let all = versions.map(|(version, abi, tag, is_named)| {
                let package = package.join(name);
                scope.spawn(move || {
                    let built = bound
                        .build(&self.out.join(tag), Extra::Python(abi), true)
                        .at(Stage::Bind)?;
                    std::fs::copy(built, package.join(format!("_native.{tag}.so")))
                        .at(Stage::Bind)?;
                    let text = python::program(name, api, &[], &self.recorded(), &[], is_named)
                        .at(Stage::Bind)?;
                    let program = self.out.join(format!("replay_{tag}.py"));
                    write(&program, &text).at(Stage::Bind)?;
                    let interpreter = self
                        .tools
                        .given("FUZZ_PYTHONS")
                        .at(Stage::Run)?
                        .join(version)
                        .join("bin/python3");
                    let mut command = Command::new(interpreter);
                    let path = [
                        self.out.join("package"),
                        self.tools.root.join("snek-ffi/python"),
                    ];
                    command.env("PYTHONPATH", std::env::join_paths(path).at(Stage::Run)?);
                    command
                        .env("PYTHONDONTWRITEBYTECODE", "1")
                        .env("ASAN_OPTIONS", "detect_leaks=1");
                    if tag == "abi3" {
                        command.env("PYTHONMALLOC", "malloc");
                    }
                    self.tools.preload(&mut command).at(Stage::Run)?;
                    run(command.arg(program).arg(&self.out)).at(Stage::Run)
                })
            });
            for it in all {
                it.join().map_err(|_| "a thread failed").at(Stage::Bind)??;
            }
            Ok(())
        })
    }

    pub fn node(&self, bound: &Bound) -> Done<()> {
        let files = snek_ffi::native::node(&bound.library).at(Stage::Bind)?;
        write_all(&self.out.join("package"), files, self.tamper).at(Stage::Bind)?;
        let built = bound
            .build(&self.out.join("library"), Extra::Node, true)
            .at(Stage::Bind)?;
        let package = self.out.join("package");
        std::fs::copy(built, package.join(format!("{}.node", bound.library.name)))
            .at(Stage::Bind)?;
        self.javascript("node", &package, true)
    }

    pub fn web(&self, own: &Compiled, exports: &[String]) -> Done<()> {
        let package = self.out.join("web");
        bind::web(own, exports, &self.out.join("work"), &package, self.tamper).at(Stage::Bind)?;
        self.javascript("web", &package, false)
    }

    fn javascript(&self, kind: &str, package: &Path, is_sanitized: bool) -> Done<()> {
        let calls = self.out.join("calls.txt");
        let lines: String = self.calls.iter().map(|it| format!("{it}\n")).collect();
        write(&calls, &lines).at(Stage::Run)?;
        let mut command = Command::new(self.tools.given("FUZZ_NODE").at(Stage::Run)?);
        if is_sanitized {
            // What Node and its own libraries leak is not at issue.
            command.env("ASAN_OPTIONS", "detect_leaks=0");
            self.tools.preload(&mut command).at(Stage::Run)?;
        }
        command
            .arg("--expose-gc")
            .arg(self.tools.root.join("snek-ffi-fuzz/replay.mjs"));
        command.arg(kind).arg(package).arg(calls);
        run(&mut command).at(Stage::Run)?;
        Ok(())
    }
}
