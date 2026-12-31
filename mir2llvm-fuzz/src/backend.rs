//! Makes programs of one module with each backend, and runs them.
//!
//! Each program calls all functions on all inputs and prints a line for each answer as soon as it has it, so a program that stops
//! early or hangs still says at which call.

use mir2llvm::tools::{self, run_within, save};
use mir2llvm::{
    Facts, NativeOptions, NativeTarget, Options, Request, UnprovedProgram, Wasm32Options, symbol,
    web,
};
use rattle_ir::syntax::Program;
use std::fmt::Write;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub type Result<T> = std::result::Result<T, String>;

/// How long a compiler may take for a module.
const COMPILES: Duration = Duration::from_secs(300);
/// How long a program may run. Each takes far less than a second.
pub const RUNS: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// `-O0`, where the program tests each fact and AddressSanitizer each access.
    Checked,
    /// `-O3`, where LLVM relies on every fact.
    Optimized,
    RustDebug,
    RustRelease,
    WasmPlain,
    WasmOptimized,
}

impl Backend {
    pub fn name(self) -> &'static str {
        match self {
            Backend::Checked => "mir2llvm -O0 with checks and AddressSanitizer",
            Backend::Optimized => "mir2llvm -O3 with all facts",
            Backend::RustDebug => "mir2rs in a debug build",
            Backend::RustRelease => "mir2rs in a release build",
            Backend::WasmPlain => "mir2llvm -O0 for wasm32",
            Backend::WasmOptimized => "mir2llvm -O3 for wasm32",
        }
    }
}

/// What the functions take.
#[derive(Clone, Debug)]
pub enum Inputs {
    /// Each function gets each of these.
    Numbers(Vec<u64>),
    /// Each function gets each of these as a slice.
    Bytes(Vec<Vec<u8>>),
}

impl Inputs {
    pub fn len(&self) -> usize {
        match self {
            Inputs::Numbers(it) => it.len(),
            Inputs::Bytes(it) => it.len(),
        }
    }

    pub fn show(&self, index: usize) -> String {
        match self {
            Inputs::Numbers(it) => format!("{:#x}", it[index]),
            Inputs::Bytes(it) => hex(&it[index]),
        }
    }

    pub fn only(&self, index: usize) -> Inputs {
        match self {
            Inputs::Numbers(it) => Inputs::Numbers(vec![it[index]]),
            Inputs::Bytes(it) => Inputs::Bytes(vec![it[index].clone()]),
        }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut all, it| {
        let _ = write!(all, "{it:02x}");
        all
    })
}

/// What a program printed, and how it ended if not well.
#[derive(Clone, Debug)]
pub struct Ran {
    pub answers: Vec<String>,
    pub stopped: Option<String>,
}

/// Something that a test does to the IR, to see that the comparison finds it.
pub type Tamper = fn(Backend, String) -> String;

pub struct Job<'j> {
    pub program: &'j Program,
    pub exports: &'j [String],
    pub inputs: &'j Inputs,
    /// An empty folder of its own.
    pub folder: &'j Path,
    pub tamper: Option<Tamper>,
}

impl Job<'_> {
    pub fn run(&self, backend: Backend) -> Result<Ran> {
        std::fs::create_dir_all(self.folder).map_err(|it| format!("{:?}: {it}", self.folder))?;
        match backend {
            Backend::Checked | Backend::Optimized => self.native(backend),
            Backend::RustDebug | Backend::RustRelease => self.rust(backend),
            Backend::WasmPlain | Backend::WasmOptimized => self.wasm(backend),
        }
    }

    fn save(&self, name: &str, text: &str) -> Result<PathBuf> {
        save(self.folder.join(name), text)
    }

    /// The objects of the module, and of the helpers if it needs them. For wasm32, `web::linker` adds those.
    fn objects(&self, backend: Backend, level: u32, options: &Options) -> Result<Vec<PathBuf>> {
        let request = Request {
            exports: self.exports,
            ..Request::default()
        };
        // The other backends check its answers.
        let proven = UnprovedProgram::new(self.program).assume_proven_for_testing();
        let mut module = mir2llvm::translate(proven, &request, options)?;
        if let Some(tamper) = self.tamper {
            module.text = tamper(backend, module.text);
        }
        let mut objects = vec![self.object("module", &module.text, level, options)?];
        if module.needs_wide && matches!(options, Options::Native(_)) {
            let wide = mir2llvm::wide(options)?;
            objects.push(self.object("wide", &wide.text, level, options)?);
        }
        Ok(objects)
    }

    fn object(&self, name: &str, text: &str, level: u32, options: &Options) -> Result<PathBuf> {
        let mut module = self.save(&format!("{name}.ll"), text)?;
        let passes = tools::pipeline(level, options);
        if !passes.is_empty() {
            let to = self.folder.join(format!("{name}.bc"));
            run_within(&mut tools::passes(&passes, &module, &to), COMPILES)?;
            module = to;
        }
        let object = self.folder.join(format!("{name}.o"));
        run_within(&mut tools::llc(&module, level, &object), COMPILES)?;
        Ok(object)
    }

    fn native(&self, backend: Backend) -> Result<Ran> {
        let target = NativeTarget::host().ok_or("mir2llvm has no target for this host")?;
        let is_checked = backend == Backend::Checked;
        let options = NativeOptions {
            facts: Facts::ALL,
            is_checked,
            is_sanitized: is_checked,
            ..NativeOptions::new(target)
        };
        let level = if is_checked { 0 } else { 3 };
        let objects = self.objects(backend, level, &options.into())?;
        let runtime = self.save("runtime.c", mir2llvm::RUNTIME)?;
        let own = self.folder.join("runtime.o");
        run_within(
            &mut tools::compile(&runtime, target, is_checked, &own),
            COMPILES,
        )?;
        let main = self.save("main.c", &self.c())?;
        let program = self.folder.join("program");
        let mut clang = tools::clang(target)?;
        clang
            .args(["-std=c23", "-O1"])
            .arg(main)
            .args(objects)
            .arg(own);
        if is_checked {
            clang.arg("-fsanitize=address");
        }
        run_within(clang.arg("-lm").arg("-o").arg(&program), COMPILES)?;
        self.execute(&mut Command::new(program))
    }

    fn c(&self) -> String {
        let count = self.inputs.len();
        let (ty, inputs) = match self.inputs {
            Inputs::Numbers(all) => {
                let all: Vec<String> = all.iter().map(|it| format!("{it}u")).collect();
                let table = format!(
                    "static const uint64_t inputs[] = {{ {} }};\n",
                    all.join(", ")
                );
                ("uint64_t", table)
            }
            Inputs::Bytes(all) => {
                let mut table =
                    String::from("typedef struct { const uint8_t *at; size_t size; } bytes;\n");
                let mut names = Vec::new();
                for (index, it) in all.iter().enumerate() {
                    // On the heap, so that AddressSanitizer sees a read past the end. The first byte only keeps it from being empty.
                    let bytes: Vec<String> = it.iter().map(u8::to_string).collect();
                    let _ = writeln!(
                        table,
                        "static const uint8_t input{index}[] = {{ 0, {} }};",
                        bytes.join(", ")
                    );
                    names.push(format!("{{ input{index} + 1, {} }}", it.len()));
                }
                let _ = writeln!(
                    table,
                    "static const bytes inputs[] = {{ {} }};",
                    names.join(", ")
                );
                ("const bytes *", table)
            }
        };
        let mut text = format!(
            "#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n{inputs}"
        );
        for path in self.exports {
            let _ = writeln!(text, "uint64_t {}({ty});", symbol(path));
        }
        let names: Vec<String> = self.exports.iter().map(|it| symbol(it)).collect();
        let call = match self.inputs {
            Inputs::Numbers(_) => "uint64_t it = functions[at](inputs[input]);",
            Inputs::Bytes(_) => {
                "bytes own = inputs[input]; uint8_t *copy = malloc(own.size); if (own.size) memcpy(copy, own.at, own.size);\n\
                 own.at = copy; uint64_t it = functions[at](&own); free(copy);"
            }
        };
        let _ = write!(
            text,
            "static uint64_t (*const functions[])({ty}) = {{ {} }};\n\
             int main(void) {{\nfor (size_t at = 0; at < {}; at++) for (size_t input = 0; input < {count}; input++) {{\n\
             {call}\nprintf(\"%llu\\n\", (unsigned long long)it); fflush(stdout);\n}}\nreturn 0;\n}}\n",
            names.join(", "),
            names.len(),
        );
        text
    }

    fn rust(&self, backend: Backend) -> Result<Ran> {
        self.save(
            "mir.rs",
            &mir2rs::translate_for_testing(self.program, self.exports)?,
        )?;
        for (name, text) in mir2rs::runtime() {
            self.save(name, &text)?;
        }
        let names: Vec<&str> = self
            .exports
            .iter()
            .map(|it| it.rsplit("::").next().unwrap_or(it))
            .collect();
        let mut calls = String::new();
        for name in names {
            let _ = match self.inputs {
                Inputs::Numbers(_) => {
                    writeln!(calls, "for it in inputs {{ say(mir::{name}(it)); }}")
                }
                // Its type for a slice is one of its own, with these two fields.
                Inputs::Bytes(_) => writeln!(
                    calls,
                    "for it in inputs {{ let own = it.to_vec(); say(mir::{name}(std::mem::transmute(Slice(own.as_ptr(), own.len())))); }}"
                ),
            };
        }
        let inputs = match self.inputs {
            Inputs::Numbers(it) => format!("let inputs: [u64; {}] = {it:?};", it.len()),
            Inputs::Bytes(it) => {
                let all: Vec<String> = it.iter().map(|it| format!("&{it:?}")).collect();
                format!("let inputs: [&[u8]; {}] = [{}];", it.len(), all.join(", "))
            }
        };
        let main = self.save(
            "main.rs",
            &format!(
                "mod mir;\nmod rt;\nmod simd;\nuse std::io::Write;\n#[repr(C)]\nstruct Slice(*const u8, usize);\n\
                 fn say(it: u64) {{ println!(\"{{it}}\"); std::io::stdout().flush().unwrap(); }}\n\
                 fn main() {{\n{inputs}\nunsafe {{\n{calls}}}\n}}\n"
            ),
        )?;
        let program = self.folder.join("program");
        let mut rustc = Command::new("rustc");
        rustc.args(["--edition=2024", "-Awarnings"]);
        rustc.args(match backend {
            Backend::RustDebug => ["-Cdebug-assertions=on", "-Copt-level=0"],
            _ => ["-Cdebug-assertions=off", "-Copt-level=3"],
        });
        run_within(rustc.arg(main).arg("-o").arg(&program), COMPILES)?;
        self.execute(&mut Command::new(program))
    }

    fn wasm(&self, backend: Backend) -> Result<Ran> {
        let Inputs::Numbers(inputs) = self.inputs else {
            return Err("only functions of numbers run on wasm32".into());
        };
        let options = Wasm32Options::default();
        let level = if backend == Backend::WasmPlain { 0 } else { 3 };
        let objects = self.objects(backend, level, &options.into())?;
        let module = self.folder.join("module.wasm");
        let mut linker = web::linker(self.folder, web::Level::Speed, &objects)?;
        linker.args(
            self.exports
                .iter()
                .map(|it| format!("--export={}", symbol(it))),
        );
        run_within(linker.arg("-o").arg(&module), COMPILES)?;
        let names: Vec<String> = self.exports.iter().map(|it| symbol(it)).collect();
        let inputs: Vec<String> = inputs.iter().map(|it| format!("{it}n")).collect();
        // A trap leaves the module's stack pointer where it was, so the next call gets a new instance.
        let main = self.save(
            "main.mjs",
            &format!(
                "import {{ readFileSync, writeSync }} from 'node:fs';\n\
                 const module = new WebAssembly.Module(readFileSync(process.argv[2]));\n\
                 const start = () => new WebAssembly.Instance(module).exports;\n\
                 let own = start();\n\
                 for (const name of {names:?}) for (const input of [{}]) {{\n\
                 let answer;\n\
                 try {{ answer = BigInt.asUintN(64, own[name](input)); }}\n\
                 catch (error) {{ if (!(error instanceof WebAssembly.RuntimeError)) throw error; answer = '{TRAP}'; own = start(); }}\n\
                 writeSync(1, `${{answer}}\\n`);\n}}\n",
                inputs.join(", ")
            ),
        )?;
        self.execute(Command::new("node").arg(main).arg(module))
    }

    fn execute(&self, command: &mut Command) -> Result<Ran> {
        execute(command, self.folder, None, RUNS)
    }
}

/// What wasm32 answers where it traps.
pub const TRAP: &str = "trap";

/// Runs a program whose output goes to files, so that what it wrote before it hung or crashed is still there.
pub fn execute(
    command: &mut Command,
    folder: &Path,
    input: Option<&Path>,
    limit: Duration,
) -> Result<Ran> {
    let file = |name: &str| {
        let path = folder.join(name);
        let file = File::create(&path).map_err(|it| format!("{path:?}: {it}"))?;
        Ok::<_, String>((path, file))
    };
    let ((output, stdout), (errors, stderr)) = (file("stdout")?, file("stderr")?);
    let stdin = match input {
        Some(it) => File::open(it)
            .map_err(|why| format!("{it:?}: {why}"))?
            .into(),
        None => Stdio::null(),
    };
    command.stdin(stdin).stdout(stdout).stderr(stderr);
    let mut child = command
        .spawn()
        .map_err(|it| format!("can't run {command:?}: {it}"))?;
    let end = Instant::now() + limit;
    let status = loop {
        if let Some(it) = child.try_wait().map_err(|it| it.to_string())? {
            break Some(it);
        }
        if Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    let read = |path: &Path| {
        let bytes = std::fs::read(path).map_err(|it| format!("{path:?}: {it}"))?;
        Ok::<_, String>(String::from_utf8_lossy(&bytes).into_owned())
    };
    let answers = read(&output)?.lines().map(String::from).collect();
    let stopped = match status {
        Some(it) if it.success() => None,
        Some(it) => {
            let errors = read(&errors)?;
            let first: Vec<&str> = errors.lines().take(12).collect();
            Some(format!("{it}\n{}", first.join("\n")))
        }
        None => Some(format!("it still runs after {limit:?}")),
    };
    Ok(Ran { answers, stopped })
}
