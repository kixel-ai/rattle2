//! Links a module, and writes the files that a program loads. LLVM's `opt`, `llc` and `wasm-ld`, `clang` for the runtime and Binaryen's
//! `wasm-opt` are the pinned ones. Only tests check what each does.

use super::{Description, RUNTIME, Source, translate, typescript};
use crate::emit;
use crate::tools::{self, run_within, save};
use crate::{Features, Module, Request, Target, Wasm32Feature, Wasm32Options, wide};
use rattle_ir::types::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The version of the web ABI and `index.json`'s shape.
const WEB_ABI_VERSION: u32 = 1;
const INDEX: &str = "snek.index";
/// As much as `rustc` gives a program for wasm32. It comes first in the memory, so a stack that is too deep traps at the address 0.
const STACK: u32 = 1 << 20;
/// The largest crate of ours takes `opt` half a minute on a host with other work.
const LIMIT: Duration = Duration::from_secs(600);
/// The only release that the tests ran.
const BINARYEN: &str = "wasm-opt version 133";

/// What every engine has that `web.mjs` runs in, and `clang` has on for wasm32 by itself.
const FEATURES: [&str; 7] = [
    "--enable-bulk-memory",
    "--enable-bulk-memory-opt",
    "--enable-multivalue",
    "--enable-mutable-globals",
    "--enable-nontrapping-float-to-int",
    "--enable-reference-types",
    "--enable-sign-ext",
];

/// What the optimizers are for: both `-O3`, or Binaryen's `-Oz` and LLVM's, which is `-O2` with each function marked `minsize`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    #[default]
    Speed,
    Size,
}

/// The files of a package, by what is in them.
#[derive(Debug)]
pub struct Package {
    pub wasm: Vec<u8>,
    pub index: String,
    pub declarations: String,
}

#[derive(Serialize)]
struct Index<'d> {
    #[serde(flatten)]
    description: &'d Description,
    schema: u32,
    bindings: snek_ts::Bindings,
}

impl Package {
    /// Translates and links a program. It works in this folder, and leaves there what each tool wrote.
    pub fn new(
        source: &Source,
        features: Features<Wasm32Feature>,
        level: Level,
        work: &Path,
    ) -> Result<Package> {
        let options = Wasm32Options {
            features,
            is_small: level == Level::Size,
            ..Wasm32Options::default()
        };
        let web = translate(source, &options)?;
        let (declarations, bindings) = typescript::generate(&web.description)?;
        let index = Index {
            description: &web.description,
            schema: WEB_ABI_VERSION,
            bindings,
        };
        let index = serde_json::to_string(&index).map_err(|it| it.to_string())?;

        let module = object(work, "module", &web.module.text, level)?;
        let linked = work.join("linked.wasm");
        run_within(
            linker(work, level, &[module])?
                .args(["--strip-all", "-o"])
                .arg(&linked),
            LIMIT,
        )?;
        let wasm = work.join("index.wasm");
        run_within(&mut optimizer(&linked, features, level, &wasm)?, LIMIT)?;
        let mut wasm = std::fs::read(&wasm).map_err(|it| format!("{}: {it}", wasm.display()))?;
        add_section(&mut wasm, INDEX, index.as_bytes());
        Ok(Package {
            wasm,
            index,
            declarations,
        })
    }

    /// Writes the files that a program loads by `index.mjs`.
    pub fn write(&self, to: &Path) -> Result<()> {
        let failed = |it: std::io::Error| format!("{}: {it}", to.display());
        std::fs::create_dir_all(to).map_err(failed)?;
        let files: [(&str, &[u8]); 6] = [
            ("index.wasm", &self.wasm),
            ("index.json", self.index.as_bytes()),
            ("index.d.ts", self.declarations.as_bytes()),
            ("index.d.mts", self.declarations.as_bytes()),
            ("index.mjs", include_bytes!("../../web.mjs")),
            ("shared.mjs", snek_ts::SHARED.as_bytes()),
        ];
        for (name, bytes) in files {
            std::fs::write(to.join(name), bytes).map_err(failed)?;
        }
        Ok(())
    }
}

/// An object of a module's text.
fn object(work: &Path, name: &str, text: &str, level: Level) -> Result<PathBuf> {
    let from = save(work.join(name).with_extension("ll"), text)?;
    compile(&from, level)
}

fn compile(from: &Path, level: Level) -> Result<PathBuf> {
    let (bitcode, object) = (from.with_extension("bc"), from.with_extension("o"));
    let passes = match level {
        Level::Speed => "default<O3>",
        // LLVM 23 has no `Oz` of its own any more, and takes the `minsize` of each function instead.
        Level::Size => "default<O2>",
    };
    run_within(&mut tools::passes(passes, from, &bitcode), LIMIT)?;
    let mut llc = Command::new("llc");
    llc.args(["-O3", "-filetype=obj"]).arg(&bitcode);
    run_within(llc.arg("-o").arg(&object), LIMIT)?;
    Ok(object)
}

/// Optimize the driver and steps together so the plan need not go through memory.
fn runtime(work: &Path, level: Level, options: &Wasm32Options) -> Result<PathBuf> {
    let package = rattle_ir::pkg::Package::read(include_bytes!("../mir2llvm_wasm_rt.rpkg.json"))?;
    let exports = [
        "allocate", "pop", "release", "resize", "start", "end", "compare",
    ]
    .map(|name| format!("mir2llvm_wasm_rt::{name}"));
    let request = Request {
        exports: &exports,
        interface: Some(&package.interface),
        ..Request::default()
    };
    let steps: Module = emit::helpers(&package.program, &request, options.into())?;
    let steps = save(work.join("steps.ll"), &steps.text)?;
    let source = save(work.join("wasm32.c"), RUNTIME)?;
    let driver = work.join("driver.bc");
    let mut clang = tools::plain_clang(Target::Wasm32);
    clang.args([
        "-std=c23",
        "-fno-builtin",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-emit-llvm",
        "-c",
    ]);
    clang.arg(match level {
        Level::Speed => "-O2",
        Level::Size => "-Oz",
    });
    run_within(clang.arg(&source).arg("-o").arg(&driver), LIMIT)?;
    let combined = work.join("runtime.linked");
    run_within(
        Command::new("llvm-link")
            .arg("--internalize")
            .arg(driver)
            .arg(steps)
            .arg("-o")
            .arg(&combined),
        LIMIT,
    )?;
    compile(&combined, level)
}

/// Link the driver and offer every wide helper. Even a checked u64 product
/// can need __multi3 after legalization. Unreferenced sections cost nothing.
pub fn linker(work: &Path, level: Level, objects: &[PathBuf]) -> Result<Command> {
    let options = Wasm32Options {
        is_small: level == Level::Size,
        keeps_inline_always: true,
        ..Wasm32Options::default()
    };
    let runtime = runtime(work, level, &options)?;
    let helpers = object(work, "wide", &wide(options)?.text, level)?;
    let mut linker = Command::new("wasm-ld");
    linker
        .args(["--no-entry", "--gc-sections", "--stack-first"])
        .args(["-z", &format!("stack-size={STACK}")])
        .args(objects)
        .arg(runtime)
        .arg("--start-lib")
        .arg(helpers)
        .arg("--end-lib");
    Ok(linker)
}

fn optimizer(
    from: &Path,
    features: Features<Wasm32Feature>,
    level: Level,
    to: &Path,
) -> Result<Command> {
    let version = run_within(Command::new("wasm-opt").arg("--version"), LIMIT)?;
    if !wasm_opt_version_is_supported(&version) {
        return Err(format!(
            "a web package needs {BINARYEN}, and not {}",
            version.trim()
        ));
    }
    let mut optimizer = Command::new("wasm-opt");
    optimizer.args(FEATURES);
    optimizer.args(features.iter().map(|it| match it {
        Wasm32Feature::Simd128 => "--enable-simd",
    }));
    optimizer.arg(match level {
        Level::Speed => "-O3",
        Level::Size => "-Oz",
    });
    optimizer.arg(from).arg("-o").arg(to);
    Ok(optimizer)
}

fn wasm_opt_version_is_supported(output: &str) -> bool {
    // The official Windows build includes the release tag after the version.
    matches!(
        output.trim(),
        "wasm-opt version 133" | "wasm-opt version 133 (version_133)"
    )
}

/// Adds a custom section to the end of a module.
fn add_section(module: &mut Vec<u8>, name: &str, bytes: &[u8]) {
    let sized = |bytes: &[u8]| {
        let mut all = leb128(bytes.len());
        all.extend_from_slice(bytes);
        all
    };
    let content = [&sized(name.as_bytes())[..], bytes].concat();
    module.push(0);
    module.extend(sized(&content));
}

fn leb128(mut number: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    while number > 0x7f {
        bytes.push((number & 0x7f) as u8 | 0x80);
        number >>= 7;
    }
    bytes.push(number as u8);
    bytes
}

#[cfg(test)]
mod test {
    use super::wasm_opt_version_is_supported;

    #[test]
    fn accepts_supported_binaryen_versions() {
        assert!(wasm_opt_version_is_supported("wasm-opt version 133\n"));
        assert!(wasm_opt_version_is_supported("wasm-opt version 133\r\n"));
        assert!(wasm_opt_version_is_supported(
            "wasm-opt version 133 (version_133)\r\n"
        ));
        assert!(!wasm_opt_version_is_supported(
            "wasm-opt version 133 (version_132)\r\n"
        ));
        assert!(!wasm_opt_version_is_supported("wasm-opt version 132\n"));
    }
}
