//! A Cargo driver brings the target's SDK and its own native dependencies.
//! Keep both out of the SDK-free linker's system tables.
use super::{Library, Result, import};
use crate::tools::{self, run_within, save};
use crate::{NativeOptions, NativeTarget};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Default)]
pub struct Drivers {
    pub archives: Vec<PathBuf>,
    pub(crate) bitcode: Vec<PathBuf>,
    pub flags: Vec<String>,
    pub search: Vec<String>,
}

impl NativeTarget {
    fn rust(self) -> &'static str {
        match self {
            Self::MacX64 => "x86_64-apple-darwin",
            Self::MacArm64 => "aarch64-apple-darwin",
            Self::IosArm64 => "aarch64-apple-ios",
            Self::IosSimulatorArm64 => "aarch64-apple-ios-sim",
            Self::AndroidX64 => "x86_64-linux-android",
            Self::AndroidArm64 => "aarch64-linux-android",
            _ => self.triple(),
        }
    }

    fn apple_tool(self, tool: &str) -> Command {
        let sdk = match self {
            Self::IosArm64 => "iphoneos",
            Self::IosSimulatorArm64 => "iphonesimulator",
            _ => "macosx",
        };
        let mut command = tools::foreign("xcrun");
        command.args(["--sdk", sdk, tool]);
        command
    }

    fn sdk_linker(self) -> Command {
        let triple = self.rust();
        let key = format!(
            "CARGO_TARGET_{}_LINKER",
            triple.to_uppercase().replace('-', "_")
        );
        if self.is_apple() {
            let mut clang = self.apple_tool("clang");
            clang.args(["-target", self.triple()]);
            return clang;
        }
        let mut link = match std::env::var_os(&key) {
            Some(linker) => tools::foreign(linker),
            None if self.is_windows() => tools::command("lld-link"),
            None if self.is_android() => tools::foreign(format!("{triple}26-clang")),
            None => {
                let mut clang = tools::command("clang");
                clang.args(["-target", triple]);
                clang
            }
        };
        if self.is_windows() {
            link.args(["/nologo", "/brepro", "/dll", "/defaultlib:msvcrt"]);
            link.arg(if self.is_arm() {
                "/machine:arm64"
            } else {
                "/machine:x64"
            });
        }
        link
    }
}

impl Library<'_> {
    pub fn compile_drivers(&self, target: NativeTarget) -> Result<Drivers> {
        let mut drivers = Drivers::default();
        for relative in &self.drivers {
            let relative = relative.strip_prefix(self.root).unwrap_or(relative);
            let manifest = self
                .root
                .join(relative)
                .canonicalize()
                .map_err(|e| format!("{}: {e}", relative.display()))?;
            if !manifest.starts_with(self.root) || !manifest.ends_with("Cargo.toml") {
                return Err(format!(
                    "driver {} must name a Cargo.toml in the checkout",
                    relative.display()
                ));
            }
            // Isolate Cargo outputs from both the pack staging directory and other
            // libraries with the same target name. Cargo serializes concurrent builds.
            let dir = self.root.join(".tmp/ffi-drivers").join(relative);
            let mut cargo = tools::foreign("cargo");
            // Build scripts compile C, and `snek ffi pack` gives them the bundle too.
            tools::forward(&mut cargo);
            cargo
                .current_dir(self.root)
                .args([
                    "rustc",
                    "--locked",
                    "--release",
                    "--lib",
                    "--message-format=json",
                ])
                .arg("--manifest-path")
                .arg(&manifest)
                .arg("--target-dir")
                .arg(&dir)
                .args([
                    "--target",
                    target.rust(),
                    "--",
                    "--print=native-static-libs",
                ])
                .arg(format!("--remap-path-prefix={}=/snek", self.root.display()));
            if target.is_windows() {
                // MSVC has no relocatable link. Have the very same rustc invocation
                // emit the single LTO unit of its staticlib for the COFF archive.
                // Cargo can reuse a fresh build after the caller has removed
                // its output folder. Keep the side output with the Cargo cache.
                let bc = dir.join(target.rust()).join("driver.bc");
                cargo
                    .env("CARGO_PROFILE_RELEASE_LTO", "fat")
                    .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
                    .arg(format!("--emit=llvm-bc={}", bc.display()));
                drivers.bitcode.push(bc);
            }
            let output = run_within(&mut cargo, self.limit)?;
            let mut archive = None;
            let mut flags = None;
            for line in output.lines() {
                let message: Value =
                    serde_json::from_str(line).map_err(|e| format!("Cargo output: {e}"))?;
                if message["reason"] == "build-script-executed" {
                    // Include transitive -sys crates. These are build-host paths,
                    // never part of the flags shipped with the static library.
                    for value in message["linked_paths"].as_array().into_iter().flatten() {
                        let path = value.as_str().ok_or("invalid Cargo linked_path")?;
                        let (kind, path) = path.split_once('=').unwrap_or(("all", path));
                        let flag = match kind {
                            "framework" => "-F",
                            "native" | "all" if target.is_windows() => "/libpath:",
                            "native" | "all" => "-L",
                            "dependency" | "crate" => continue,
                            _ => return Err(format!("unsupported Cargo link search kind {kind}")),
                        };
                        drivers.search.push(format!("{flag}{path}"));
                    }
                }
                if message["manifest_path"].as_str().map(Path::new) != Some(&manifest) {
                    continue;
                }
                if let Some(text) = message["message"]["message"]
                    .as_str()
                    .and_then(|it| it.strip_prefix("native-static-libs: "))
                {
                    flags = Some(
                        text.split_whitespace()
                            .map(str::to_owned)
                            .collect::<Vec<_>>(),
                    );
                }
                if message["reason"] == "compiler-artifact"
                    && message["target"]["crate_types"] == serde_json::json!(["staticlib"])
                {
                    archive = message["filenames"][0].as_str().map(PathBuf::from);
                }
            }
            let archive = archive.ok_or_else(|| {
                format!(
                    "{} must build a [lib] with crate-type = [\"staticlib\"]",
                    manifest.display()
                )
            })?;
            drivers.archives.push(archive);
            drivers.flags.extend(flags.ok_or_else(|| {
                format!(
                    "Cargo didn't report native-static-libs for {}",
                    manifest.display()
                )
            })?);
        }
        Ok(drivers)
    }

    /// Produce one object for the archive. A version script alone doesn't hide
    /// symbols from another static library in the same executable.
    pub(super) fn combine(
        &self,
        options: &NativeOptions,
        work: &Path,
        drivers: &Drivers,
    ) -> Result<PathBuf> {
        let target = options.target();
        let output = work.join("filtered.o");
        let run = |tool: &mut Command| run_within(tool.current_dir(work), self.limit);
        let prefix = if target.is_apple() { "_" } else { "" };
        let public: String = self
            .exports
            .iter()
            .map(|it| format!("{prefix}{it}\n"))
            .collect();
        save(work.join("public"), &public)?;
        if target.is_windows() {
            run(tools::command("llvm-link")
                .args(["--only-needed", "only.bc"])
                .args(&drivers.bitcode)
                .args(["-o", "combined.bc"]))?;
            let mut opt = tools::passes(
                "internalize,globaldce",
                Path::new("combined.bc"),
                Path::new("private.bc"),
            );
            run(opt.arg("-internalize-public-api-file=public"))?;
            run(&mut tools::llc(
                Path::new("private.bc"),
                self.level,
                &output,
            ))?;
            return Ok(output);
        }

        let mut partial = if target.is_apple() {
            let (platform, version) = target.apple_version();
            let arch = if target.is_arm() { "arm64" } else { "x86_64" };
            let mut ld = target.apple_tool("ld");
            ld.env("ZERO_AR_DATE", "1").args([
                "-arch",
                arch,
                "-platform_version",
                platform,
                version,
                version,
                "-exported_symbols_list",
                "public",
            ]);
            ld
        } else {
            tools::command("ld.lld")
        };
        run(partial
            .args(["-r", "whole.o"])
            .args(&drivers.archives)
            .args(["-o", "combined.o"]))?;

        // Rust's std carries bitcode even in native archives. cgo rejects
        // archives containing LTO sections. The linked machine code is final.
        let mut filter = tools::command("llvm-objcopy");
        if target.is_apple() {
            // ld -r makes unlisted symbols local with N_PEXT set. ld64
            // resolves __eh_frame's personality by name even in the same
            // object. Restore N_EXT for it alone, retaining N_PEXT and
            // giving each library its own name so two drivers can coexist.
            filter.args([
                "--globalize-symbol=_rust_eh_personality",
                &format!(
                    "--redefine-sym=_rust_eh_personality={}",
                    self.apple_personality()
                ),
                "--remove-section=__LLVM,__bitcode",
                "--remove-section=__LLVM,__cmdline",
            ]);
        } else {
            filter.args([
                "--keep-global-symbols=public",
                "--remove-section=.llvmbc",
                "--remove-section=.llvmcmd",
            ]);
        }
        if !options.has_debug {
            filter.arg("--strip-debug");
        }
        run(filter.arg("combined.o").arg(&output))?;
        Ok(output)
    }

    fn apple_personality(&self) -> String {
        format!("___rust_eh_personality.{}", self.name)
    }

    /// llvm-nm counts private externs in --extern-only. Require the exact
    /// visibility of both the personality (if present) and every public name.
    pub(super) fn check_apple_object(&self, object: &Path) -> Result<()> {
        let symbols = run_within(
            tools::command("llvm-nm")
                .args(["--defined-only", "--extern-only", "--format=darwin"])
                .arg(object),
            self.limit,
        )?;
        let personality = format!(") private external {}", self.apple_personality());
        let mut exports = std::collections::BTreeSet::new();
        for line in symbols.lines() {
            if line.ends_with(&personality) {
                continue;
            }
            let (_, name) = line
                .split_once(") external _")
                .ok_or_else(|| format!("unexpected Mach-O definition in filtered.o: {line}"))?;
            exports.insert(name.to_owned());
        }
        self.check_names(exports)
    }

    /// Replace only each staticlib's Rust LTO object. Keep any native
    /// dependencies still referenced by the combined object, including
    /// raw-dylib import records, compiler builtins and bundled C objects.
    pub(super) fn coff_archive(
        &self,
        work: &Path,
        drivers: &Drivers,
        needs_native: bool,
    ) -> Result<PathBuf> {
        let archive = work.join("linked.lib");
        if archive.exists() {
            std::fs::remove_file(&archive).map_err(|e| e.to_string())?;
        }
        let ar = |op: &str, paths: &[&Path]| {
            run_within(
                tools::command("llvm-ar")
                    .current_dir(work)
                    .arg(op)
                    .args(paths),
                self.limit,
            )
        };
        ar("rcsD", &[&archive, Path::new("filtered.o")])?;
        if needs_native {
            for lib in &drivers.archives {
                let list = ar("t", &[lib])?;
                let name = lib
                    .file_stem()
                    .and_then(|it| it.to_str())
                    .ok_or("invalid Cargo library name")?;
                let prefix = format!("{name}-");
                let mut rust = list
                    .lines()
                    .filter(|it| it.starts_with(&prefix) && it.ends_with(".rcgu.o"));
                let (Some(object), None) = (rust.next(), rust.next()) else {
                    return Err(format!("expected one Rust LTO object in {}", lib.display()));
                };
                ar("qLD", &[&archive, lib])?;
                ar("dsD", &[&archive, Path::new(object)])?;
            }
        }
        Ok(archive)
    }

    pub(super) fn link_sdk(
        &self,
        options: &NativeOptions,
        folder: &Path,
        drivers: &Drivers,
    ) -> Result<PathBuf> {
        let (target, name) = (options.target(), self.name);
        let mut link = target.sdk_linker();
        link.current_dir(folder).args(&drivers.search);
        let file = if target.is_windows() {
            let file = format!("{name}.dll");
            // Link the very archive that static consumers get. MSVC must
            // resolve all of it with only its SDK dependencies and host DLLs.
            link.arg("work/linked.lib");
            self.add_dlls(&mut link, target, folder)?;
            link.args(self.exports.iter().map(|it| format!("/export:{it}")));
            link.arg(format!("/out:{file}"))
                .arg(format!("/implib:{}", import(Path::new(&file)).display()));
            if options.has_debug {
                link.args(["/debug", "/opt:ref", "/pdbsourcepath:."])
                    .arg(format!("/pdbaltpath:{name}.pdb"));
            }
            file
        } else if target.is_apple() {
            let file = format!("lib{name}.dylib");
            link.env("ZERO_AR_DATE", "1")
                .args([
                    "-dynamiclib",
                    "-Wl,-dead_strip",
                    "-Wl,-exported_symbols_list,work/public",
                    "-install_name",
                ])
                .arg(format!("@rpath/{file}"));
            for symbol in self.host.iter().chain(&self.may_take) {
                link.arg(format!("-Wl,-U,_{symbol}"));
            }
            if options.is_sanitized {
                link.arg("-fsanitize=address");
            }
            // Exercise the archive's unwind relocations even for cross builds.
            link.args(["work/filtered.o", "-o", &file]);
            file
        } else {
            let file = format!("lib{name}.so");
            let public: String = self.exports.iter().map(|it| format!(" {it};")).collect();
            save(
                folder.join("work/exports.map"),
                &format!("{{ global:{public} local: *; }};\n"),
            )?;
            link.env_remove("NIX_LDFLAGS")
                .env("NIX_DONT_SET_RPATH", "1")
                .args([
                    "-shared",
                    "-Wl,--version-script=work/exports.map",
                    "-Wl,--gc-sections",
                ])
                .arg(format!("-Wl,-soname,{file}"));
            if target.is_android() {
                // An emulated TLS destructor may outlive dlclose.
                link.args(["-Wl,-z,max-page-size=16384", "-Wl,-z,nodelete"]);
            }
            if options.has_debug {
                link.arg("-Wl,--build-id=sha1");
            }
            // Let the SDK linker select archive members and COMDAT groups
            // itself, including constructor pairs from sanitizer runtimes.
            link.arg("work/whole.o")
                .args(&drivers.archives)
                .args(["-o", &file]);
            file
        };
        run_within(link.args(&drivers.flags), self.limit)?;
        // The sanitizer's names are only in the program that loads it, and nobody ships such a library.
        if !target.is_windows() && !target.is_apple() && !options.is_sanitized {
            self.check_resolved(target, folder, link)?;
        }
        // Consumers of the static archive need the same system libraries in
        // the same order. Keep this beside the target's other build outputs.
        save(folder.join("native-libs"), &drivers.flags.join(" "))?;
        Ok(folder.join(file))
    }

    /// ELF linkers can't be told which names the process has. So this repeats the link with an object that defines only those, where
    /// any other that a driver lacks is an error, and nothing takes what comes of it.
    fn check_resolved(&self, target: NativeTarget, folder: &Path, mut link: Command) -> Result<()> {
        let names = self.host.iter().chain(&self.may_take);
        let text: String = names
            .map(|it| format!("__asm__(\".globl {it}\\n{it}:\");\n"))
            .collect();
        let source = save(folder.join("work/host.c"), &text)?;
        let object = folder.join("work/host.o");
        run_within(
            &mut tools::compile(&source, target, false, &object),
            self.limit,
        )?;
        link.args(["work/host.o", "-Wl,-z,defs", "-o", "work/resolved.so"]);
        run_within(&mut link, self.limit)?;
        Ok(())
    }

    pub(super) fn check_shared(&self, target: NativeTarget, path: &Path) -> Result<()> {
        let mut inspect = if target.is_windows() {
            let mut command = tools::command("llvm-readobj");
            command.arg("--coff-exports");
            command
        } else {
            let mut command = tools::command("llvm-nm");
            command.args(["--defined-only", "--extern-only", "--format=just-symbols"]);
            if !target.is_apple() {
                command.arg("--dynamic");
            }
            command
        };
        let text = run_within(inspect.arg(path), self.limit)?;
        let names = text.lines().filter_map(|line| {
            let name = line.trim();
            if target.is_windows() {
                name.strip_prefix("Name: ")
            } else if target.is_apple() {
                Some(name.strip_prefix('_').unwrap_or(name))
            } else {
                Some(name)
            }
        });
        self.check_names(names.map(str::to_owned).collect())
    }
}
