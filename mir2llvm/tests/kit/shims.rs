//! A program of Rattle's that calls Rust by its shims, whole and in several units, beside what `rustc` makes of its own source.
//!
//! `rattle/hosted.sh` writes `shims/example.json`, its MIR, and `shims/example.rs`, the shims. `shims/facade.rs` is the Rust.

use super::cases;
use super::tools::{self, LIMIT, Runtimes};
use mir2llvm::{Module, NativeOptions, Request, units};
use rattle_ir::pkg;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

type Result<T> = std::result::Result<T, String>;

/// They have each branch of the program: even and odd, every name, no word and many.
const SEEDS: [u64; 6] = [0, 1, 7, 38, 123_456_789, u64::MAX];

/// How many of LLVM's programs one job runs at a time.
pub const LANES: NonZeroUsize = NonZeroUsize::new(4).unwrap();

/// What stands for the shims in the source, which Rust has no word for.
const EXTERN: &str = "#[rust_path = \"facade\"]\nextern \"Rust\" {";

/// The Rust, which the first job compiles.
pub struct Rust {
    root: PathBuf,
    folder: PathBuf,
    built: OnceLock<Result<Built>>,
}

#[derive(Clone)]
struct Built {
    library: PathBuf,
    /// What the program has to say.
    answers: String,
    /// What `rustc` makes of the shims, before LLVM optimizes it.
    ir: String,
}

impl Rust {
    pub fn new(root: &Path, folder: PathBuf) -> Self {
        Rust {
            root: root.into(),
            folder,
            built: OnceLock::new(),
        }
    }

    fn get(&self) -> Result<Built> {
        self.built.get_or_init(|| self.build()).clone()
    }

    fn build(&self) -> Result<Built> {
        std::fs::create_dir_all(&self.folder).map_err(|it| it.to_string())?;
        let sources = self.root.join("mir2llvm/tests/shims");
        let rustc = |source: &Path, kind: &str, output: &str| {
            let output = self.folder.join(output);
            let mut rustc = Command::new("rustc");
            rustc.args(["--edition", "2024", "-O", "--crate-type", kind]);
            rustc.arg(source).arg("-o").arg(&output);
            if output.extension().is_some_and(|it| it == "ll") {
                rustc.args(["--emit", "llvm-ir", "-C", "no-prepopulate-passes"]);
            }
            if !source.ends_with("facade.rs") {
                let facade = self.folder.join("libfacade.rlib");
                rustc
                    .arg("--extern")
                    .arg(format!("facade={}", facade.display()));
            }
            tools::run(&mut rustc).map(|_| output)
        };
        rustc(&sources.join("facade.rs"), "rlib", "libfacade.rlib")?;
        let library = rustc(&sources.join("library.rs"), "staticlib", "libshims.a")?;
        let ir = rustc(&sources.join("library.rs"), "rlib", "shims.ll")?;
        let ir = std::fs::read_to_string(ir).map_err(|it| it.to_string())?;
        let source = tools::save(self.folder.join("oracle.rs"), &self.oracle()?)?;
        let oracle = rustc(&source, "bin", "oracle")?;
        let answers = tools::run(&mut Command::new(oracle))?;
        Ok(Built {
            library,
            answers,
            ir,
        })
    }

    /// The program as Rust.
    fn oracle(&self) -> Result<String> {
        let read = |path: &str| {
            let path = self.root.join(path);
            std::fs::read_to_string(&path).map_err(|it| format!("{}: {it}", path.display()))
        };
        let source = read("rattle/hosted/example/src/main.rt")?;
        let (before, rest) = source.split_once(EXTERN).ok_or("it calls no Rust")?;
        let (_, after) = rest.split_once("\n}\n").ok_or("the block has no end")?;
        let uses = before.lines().filter(|it| it.starts_with("use "));
        let uses: String = uses.map(|it| format!("{it}\n")).collect();
        // Rust drops each value, also one of a `dyn` that doesn't say so.
        let after = after
            .replace("#[derive(Drop)]\n", "")
            .replace("dyn Named + Drop", "dyn Named")
            // It has one thread.
            .replace(
                "#[thread_local]\nstatic CALLS: AtomicU64;",
                "static CALLS: AtomicU64 = AtomicU64::new(0);",
            )
            .replace("fn main()", "fn own_main()");
        let seeds = format!("const SEEDS: [u64; {}] = {SEEDS:?};\n", SEEDS.len());
        Ok(read("mir2llvm/tests/shims/oracle.rs")? + &seeds + &uses + &after)
    }
}

/// Translates the program to this many modules, or with `translate` to one.
fn modules(
    root: &Path,
    options: &NativeOptions,
    count: Option<NonZeroUsize>,
) -> Result<Vec<Module>> {
    let path = root.join("mir2llvm/tests/shims/example.json");
    let json = std::fs::read(&path).map_err(|it| format!("{}: {it}", path.display()))?;
    let program = pkg::hosted(&json)?;
    let request = Request {
        exports: &["hosted_example::run".to_string()],
        ..Request::default()
    };
    match count {
        Some(it) => mir2llvm::translate_units(super::proven(&program), &request, options, it),
        None => Ok(vec![mir2llvm::translate(
            super::proven(&program),
            &request,
            options,
        )?]),
    }
}

/// Links the program with the Rust, and compares what it says.
pub fn check(
    rust: &Rust,
    folder: &Path,
    level: u32,
    options: &NativeOptions,
    count: Option<NonZeroUsize>,
    runtimes: &Runtimes,
) -> Result<String> {
    let mut modules = modules(&rust.root, options, count)?;
    let units = modules.len();
    if modules.iter().any(|it| it.needs_wide) {
        modules.push(mir2llvm::wide(options)?);
    }
    let mut objects = units::objects(&modules, folder, level, options, LANES, LIMIT)?;
    objects.push(runtimes.get(options.target(), options.is_sanitized)?);
    let built = rust.get()?;
    let calls: String = SEEDS
        .iter()
        .map(|it| format!("  answer(UINT64_C({it}), hosted_example_run(UINT64_C({it})));\n"))
        .collect();
    let source = tools::save(
        folder.join("main.c"),
        &format!(
            "#include <stdint.h>\n\nuint64_t hosted_example_run(uint64_t);\nvoid answer(uint64_t, uint64_t);\n\
             void finish(void);\n\nint main(void) {{\n{calls}  finish();\n}}\n"
        ),
    )?;
    let program = folder.join("program");
    let mut clang = tools::clang(options.target())?;
    if cfg!(target_os = "linux") {
        clang.arg("-fuse-ld=lld");
    }
    clang
        .arg(source)
        .args(objects)
        .arg(&built.library)
        .arg("-lm");
    if options.is_sanitized {
        clang.arg("-fsanitize=address");
    }
    tools::run(clang.arg("-o").arg(&program))?;
    let said = tools::run(Command::new(&program).env("ASAN_OPTIONS", "detect_leaks=1"))?;
    match said == built.answers {
        true => Ok(format!(" ({} lines, {units} units)", said.lines().count())),
        false => Err(format!("it says\n{said}\nand not\n{}", built.answers)),
    }
}

/// Compares how our program calls each shim with how `rustc` compiled it, for this host.
pub fn signatures(rust: &Rust) -> Result<String> {
    let options = NativeOptions::new(tools::host());
    let is_shim = |it: &str| it.starts_with("rattle_shim_");
    let [module] = &modules(&rust.root, &options, None)?[..] else {
        return Err("it isn't one module".into());
    };
    let ours = cases::signatures(&module.text, is_shim);
    let theirs = cases::signatures(&rust.get()?.ir, is_shim);
    for (name, own) in &ours {
        let mut rustc = theirs
            .get(name)
            .ok_or_else(|| format!("no {name}"))?
            .clone();
        // On a Mac it promises more of a result's register than we rely on.
        for it in ["-> signext ", "-> zeroext "] {
            if let Some(ty) = rustc[0].strip_prefix(it)
                && own[0] == format!("-> {ty}")
            {
                rustc[0] = own[0].clone();
            }
        }
        if !cases::are_same(options.target(), own, &rustc) {
            let (own, rustc) = (own.join(", "), rustc.join(", "));
            return Err(format!("rustc has {name} as `{rustc}`, and not `{own}`"));
        }
    }
    // Nothing calls `wide`.
    match ours.len() + 1 == theirs.len() {
        true => Ok(format!(" ({} functions)", ours.len())),
        false => Err(format!("{} of {}", ours.len(), theirs.len())),
    }
}
