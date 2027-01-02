//! Builds and runs hosted Rattle packages with `mir2llvm` on explicitly selected hosts.
//!
//! Rattle's proof ends at MIR. The lowering, LLVM code generation and C hosted runtime are tested
//! at their call sites and are deliberately kept out of the proof claims.

use crate::store::Store;
use crate::tools_bundle::ToolsBundle;
use anyhow::{Context, Result, bail, ensure};
use mir2llvm::hosted::Allocator;
use mir2llvm::{
    Binding, CheckedBinding, Facts, Input, JoinedProof, Lto, Machine, NativeOptions, NativeTarget,
    hosted, tools,
};
use rattle_ir::interface::{Interface, Parameter, Signature, Type, declared};
use rattle_ir::pkg;
use rattle_ir::syntax::{Callee, Operand, Program, Statement};
use rattle_ir::types::Types;
use snek::Digest;
use snek::plan::HostedCodegen;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use std::{env, str};

/// Digest of the lowering and emission sources embedded by `snek`'s build script.
pub(crate) const BACKEND_DIGEST: &str = env!("SNEK_HOSTED_DIGEST");
// As in mir2llvm/examples/hosted.rs, allow whole compiler helpers to finish.
const LIMIT: Duration = Duration::MAX;

/// Joined bodies contain a forwarding function and an unresolved item ID
/// for each C import. Give only the pinned runner's calls the names
/// expected by the foreign import lowering. Their types come from the MIR.
fn name_runner_import(program: &mut Program, path: &str, item: &str) -> Result<()> {
    let name = declared(path);
    if program.functions.contains_key(&name) {
        return Ok(());
    }
    let wrapper = program
        .functions
        .get_mut(path)
        .with_context(|| format!("missing runner import {path}"))?;
    let Ok(
        [
            Statement::Call(dst, Callee::Function(callee, generics, _), args),
            Statement::Return(Operand::Copy(result)),
        ],
    ) = wrapper.body.as_deref_mut()
    else {
        bail!("unsupported foreign wrapper for {path}")
    };
    ensure!(
        callee == item
            && generics.is_empty()
            && dst == result
            && *dst == wrapper.parameters
            && args
                .iter()
                .copied()
                .eq((0..wrapper.parameters).map(Operand::Copy)),
        "unsupported foreign call in {path}"
    );
    *callee = name.clone();
    let mut import = wrapper.clone();
    import.body = Err(format!("unbound C import {path}"));
    program.functions.insert(name, import);
    Ok(())
}

/// Why `process.c` keeps each contract that the hosted runner takes as given of it.
const IMPORTS: &str = include_str!("hosted_llvm/imports.axioms");

/// Adds the C ABI declarations that `mirtext` intentionally leaves out of a package's
/// `extern "Rattle"` imports. `mir2llvm` still needs their source signatures to lower
/// calls, while the binding that this gives supplies the symbols that the linker resolves.
fn add_snek_runner_imports(
    program: &mut Program,
    interface: &mut Interface,
) -> Result<CheckedBinding> {
    // process.c takes byte slices (pointer and length), then i32s, and returns i32.
    // Check the pinned compiler's item IDs and MIR types before binding each symbol.
    let descriptors: &[&str] = &["output", "errors", "cores"];
    let words: &[&str] = &["words"];
    let imports = [
        (
            "snek_runner::foreign::spawn",
            "#15d65fc119ea594f",
            "snek_runner_spawn",
            words,
            descriptors,
        ),
        (
            "snek_runner::foreign::wait",
            "#b7e8b68afa995919",
            "snek_runner_wait",
            &[],
            &["process"],
        ),
        (
            "snek_runner::foreign::spawn_at",
            "#2010d9442e58e40d",
            "snek_runner_spawn_at",
            &["words", "cwd"],
            descriptors,
        ),
        (
            "snek_runner::foreign::wait_at",
            "#751afd0782b2bf9f",
            "snek_runner_wait_at",
            &[],
            &["process"],
        ),
        (
            "snek_runner::foreign::link",
            "#b4800ec154c93d90",
            "snek_runner_link",
            &["from", "to"],
            &[],
        ),
        (
            "snek_runner::foreign::thaw",
            "#d550ec30fcf660",
            "snek_runner_thaw",
            &["cwd"],
            &[],
        ),
    ];
    let mut binding = Binding::default();
    for (path, item, symbol, slices, ints) in imports {
        name_runner_import(program, path, item)?;
        let import = declared(path);
        let mut types = Types::new(program);
        let (found, result) = types
            .signature(&import, &[])
            .map_err(|error| anyhow::anyhow!("can't read the {import} MIR signature: {error}"))?;
        let names = slices.iter().chain(ints);
        ensure!(
            found.len() == names.clone().count(),
            "wrong parameter count in {import} for the hosted snek_runner ABI"
        );
        ensure!(
            types.name(result) == "i32",
            "the {import} MIR result has type {}, but the hosted C ABI has i32",
            types.name(result)
        );

        let mut parameters = Vec::new();
        let mut lifetimes = Vec::new();
        for (at, (&name, ty)) in names.zip(found).enumerate() {
            let (expected, parameter) = if at < slices.len() {
                let lifetime = format!("'_{at}");
                lifetimes.push(lifetime.clone());
                (
                    "core::slice::RefSlice<u8>",
                    Type::Named {
                        arguments: vec![Type::Scalar("u8".to_owned())],
                        lifetimes: vec![lifetime],
                        path: rattle_ir::interface::SLICE.to_owned(),
                    },
                )
            } else {
                ("i32", Type::Scalar("i32".to_owned()))
            };
            ensure!(
                types.name(ty) == expected,
                "the {import} MIR parameter {at} has type {}, but the hosted C ABI has {expected}",
                types.name(ty)
            );
            parameters.push(Parameter {
                name: name.to_owned(),
                ty: parameter,
            });
        }
        let expected = Signature {
            clauses: Vec::new(),
            docs: Vec::new(),
            generics: Vec::new(),
            is_total: false,
            is_unsafe: false,
            lifetimes,
            owner: None,
            parameters,
            receiver: None,
            result: Type::Scalar("i32".to_owned()),
            source: Vec::new(),
        };
        if let Some(found) = interface.imports.get(path) {
            ensure!(
                found == &expected,
                "the {path} declaration differs from the hosted snek_runner ABI"
            );
        } else {
            interface.imports.insert(path.to_owned(), expected);
        }
        binding.imports.insert(path.into(), symbol.into());
    }
    binding
        .verify_text(IMPORTS, program, interface)
        .map_err(|it| anyhow::anyhow!("hosted_llvm/imports.axioms: {it}"))
}

/// The target for which this process can execute a hosted Rattle program.
pub(crate) fn host_target() -> Result<NativeTarget> {
    let target = NativeTarget::host().context("this host has no supported mir2llvm target")?;
    ensure!(
        matches!(
            target,
            NativeTarget::LinuxX64 | NativeTarget::LinuxArm64 | NativeTarget::MacArm64
        ),
        "unsupported hosted mir2llvm target {}",
        target.name()
    );
    Ok(target)
}

/// Whether this host uses the hosted backend without an explicit opt-in.
/// x86-64 Linux deliberately remains on Rattle's verified native backend.
pub(crate) const fn use_hosted() -> bool {
    !crate::is_native()
}

/// LLVM tools that a non-LTO hosted build (such as the ARM64 runner) invokes on `PATH`.
pub(crate) const RUNNER_TOOLS: [&str; 4] = ["clang", "opt", "llvm-link", "llc"];

/// What a hosted build runs. Its `clang` also compiles C for this host, and links it.
fn needs(target: NativeTarget, lto: Lto) -> Vec<&'static str> {
    let linker = match lto {
        Lto::None => None,
        Lto::Thin if target.is_apple() || target.is_windows() => Some("llvm-lto2"),
        Lto::Thin => Some("ld.lld"),
    };
    [tools::PLAIN_CLANG]
        .into_iter()
        .chain(RUNNER_TOOLS)
        .chain(linker)
        .collect()
}

/// Command to compile a hosted C source for the target's baseline processor.
fn compile_c_command(
    target: NativeTarget,
    source: &Path,
    object: &Path,
) -> Result<std::process::Command> {
    let mut clang = tools::clang(target).map_err(anyhow::Error::msg)?;
    clang.args([
        "-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c", "-fPIE", "-pthread",
    ]);
    clang.args(hosted::baseline_flags(target));
    clang.arg(source).arg("-o").arg(object);
    Ok(clang)
}

/// Says what a Linux host lacks if `clang` can't find what comes with a compiler there, which no bundle has.
fn with_hint(target: NativeTarget, error: String) -> anyhow::Error {
    let lacks = [
        "file not found",
        "cannot find",
        "unable to find library",
        "cannot open crt",
        "cannot open Scrt1",
        "no such file or directory: 'Scrt1",
        "doesn't exist",
    ];
    if target.is_apple() || !lacks.iter().any(|it| error.contains(it)) {
        return anyhow::Error::msg(error);
    }
    anyhow::anyhow!(
        "this host lacks the headers, start files or linker for C. Install `gcc` and `libc6-dev` (Debian, Ubuntu) or `gcc` and `glibc-devel` (RHEL, Fedora)\n{error}"
    )
}

/// Refuses to compile other MIR than what a verdict is about, and gives what says so to a build whose proof stands. The package is of
/// the same joined bodies as `joined`, and has `os::thread_local::destroy_all` of the proven standard library besides.
pub(crate) fn check_proven(
    entry: &str,
    joined: Option<&[u8]>,
    verdict: Option<&[u8]>,
    is_proven: bool,
) -> Result<Option<JoinedProof>> {
    match (joined, verdict) {
        (None, None) if !is_proven => Ok(None),
        (Some(joined), Some(verdict)) => {
            let proof = JoinedProof::compare(joined, verdict)
                .map_err(|it| anyhow::anyhow!("nothing compiles `{entry}`: {it}"))?;
            Ok(is_proven.then_some(proof))
        }
        _ => bail!("the hosted build of `{entry}` lacks the MIR to compare with its proof"),
    }
}

/// A content-addressed hosted executable builder.
pub(crate) struct Builder {
    target: NativeTarget,
    cache: Store,
    tools: ToolsBundle,
    versions: OnceLock<Result<Digest, String>>,
    thin_versions: OnceLock<Result<Digest, String>>,
}

impl Builder {
    pub(crate) fn new(cache: PathBuf, tools: ToolsBundle) -> Result<Self> {
        Ok(Self {
            target: host_target()?,
            cache: Store::open(
                cache.parent().context("hosted cache has no parent")?,
                std::time::SystemTime::now(),
            )?,
            tools,
            versions: OnceLock::new(),
            thin_versions: OnceLock::new(),
        })
    }

    /// One for ARM64 Linux on any host, for tests that compile nothing.
    #[cfg(test)]
    pub(crate) fn of_arm64(cache: PathBuf, tools: ToolsBundle) -> Self {
        Self {
            target: NativeTarget::LinuxArm64,
            cache: Store::open(cache.parent().unwrap(), std::time::SystemTime::now()).unwrap(),
            tools,
            versions: OnceLock::new(),
            thin_versions: OnceLock::new(),
        }
    }

    /// Fingerprint the commands selected by ToolsBundle, including a Nix
    /// wrapper and the freestanding compiler when they differ.
    pub(crate) fn versions(&self, lto: Lto) -> Result<Digest> {
        let versions = match lto {
            Lto::None => &self.versions,
            Lto::Thin => &self.thin_versions,
        };
        let probed = versions
            .get_or_init(|| self.probe(lto).map_err(|error| format!("{error:#}")))
            .as_ref()
            .copied()
            .map_err(|error| anyhow::anyhow!("{error}"))?;
        // A later ThinLTO request may have selected the pinned bundle for
        // all tools, including a previously probed non-LTO build.
        Ok(self.tools.selected_digest().unwrap_or(probed))
    }

    /// The pinned tools-bundle digest configured for this host, if any, without activating it.
    pub(crate) fn pinned_bundle_digest(&self) -> Option<Digest> {
        self.tools.pinned_digest()
    }

    /// The tools-bundle digest if this builder activated the pinned bundle.
    pub(crate) fn selected_bundle_digest(&self) -> Option<Digest> {
        self.tools.selected_digest()
    }

    /// Fingerprint host LLVM tools already on `PATH` without downloading or activating
    /// `ToolsBundle`. Returns `None` if any required tool is missing, fails, or is an
    /// unsupported version.
    pub(crate) fn path_versions(&self, lto: Lto) -> Option<Digest> {
        let names = needs(self.target, lto);
        for &name in &names {
            if tools::probe(name, None).is_err() {
                return None;
            }
        }
        self.hash_tool_versions(&names).ok()
    }

    fn probe(&self, lto: Lto) -> Result<Digest> {
        let names = needs(self.target, lto);
        self.tools.ready(&names)?;
        if let Some(digest) = self.tools.selected_digest() {
            return Ok(digest);
        }
        self.hash_tool_versions(&names)
    }

    fn hash_tool_versions(&self, names: &[&str]) -> Result<Digest> {
        let mut parts = Vec::new();
        for &name in names {
            let mut command = if name == tools::PLAIN_CLANG {
                tools::plain_clang(self.target)
            } else {
                tools::command(name)
            };
            let output = command.arg("--version").output()?;
            ensure!(
                output.status.success(),
                "{name} --version failed: {}",
                output.status
            );
            parts.extend([name.as_bytes().to_vec(), output.stdout, output.stderr]);
        }
        Ok(Digest::of_parts(parts.iter().map(Vec::as_slice)))
    }

    /// This host's least processor with these features, such as `+sha,+avx2`, for which the program tests at its start.
    pub(crate) fn machine(&self, features: &str) -> Result<Machine> {
        Machine::parse(self.target, "", features).map_err(anyhow::Error::msg)
    }

    /// Compiles a hosted package with explicit codegen and allocator choices.
    /// Custom allocators are deliberately accepted only here, for standalone
    /// executables. `mir2llvm::library` has no corresponding option and keeps
    /// host `malloc` for its shared FFI ABI.
    #[allow(
        clippy::too_many_arguments,
        reason = "the cache key covers each standalone build choice"
    )]
    pub(crate) fn build_with(
        &self,
        package: &[u8],
        entry: &str,
        level: u32,
        force: bool,
        proof: Option<JoinedProof>,
        lto: Lto,
        allocator: Allocator,
        count: NonZeroUsize,
        machine: Machine,
    ) -> Result<PathBuf> {
        ensure!(
            machine.target() == self.target,
            "a hosted build for {} can't be for {}",
            self.target.name(),
            machine.target().name()
        );
        let allocator_bytes = allocator
            .object_path()
            .map(fs::read)
            .transpose()
            .with_context(|| format!("can't read the {} allocator object", allocator.name()))?
            .unwrap_or_default();
        if allocator != Allocator::System && allocator_bytes.is_empty() {
            bail!("the {} allocator object is empty", allocator.name());
        }
        let process_source: &[u8] = if entry.starts_with("snek_runner::") {
            include_bytes!("../../rattle/snek_runner/process.c").as_slice()
        } else {
            &[]
        };
        let lto_name: &[u8] = match lto {
            Lto::None => b"lto-none",
            Lto::Thin => b"lto-thin",
        };
        let key = Digest::of_parts([
            b"snek hosted mir2llvm v5",
            package,
            entry.as_bytes(),
            self.target.triple().as_bytes(),
            machine.processor().name().as_bytes(),
            machine.processor().features().as_bytes(),
            self.versions(lto)?.as_bytes(),
            BACKEND_DIGEST.as_bytes(),
            level.to_string().as_bytes(),
            lto_name,
            count.get().to_string().as_bytes(),
            allocator.name().as_bytes(),
            allocator_bytes.as_slice(),
            &[proof.is_some() as u8],
            mir2llvm::RUNTIME.as_bytes(),
            hosted::HEADER.as_bytes(),
            hosted::RUNTIME.as_bytes(),
            process_source,
        ]);
        let name = key.to_string();
        self.cache.uses("hosted", &name, key)?;
        let folder = self.cache.cache_root().join("hosted").join(name);
        let executable = folder.join("program");
        if !force && executable.is_file() {
            return Ok(executable);
        }
        let temporary = tempfile::tempdir_in(self.cache.scratch())?;
        let work = temporary.path();
        // `snek`'s verdict step emits the ordinary `mirtext program` JSON. Helper rebuild
        // packages may use `rattle/hosted` JSON because they cross an `extern "Rust"` boundary.
        // Accept both formats while keeping the format-specific readers strict.
        let (mut program, mut interface) = match pkg::Package::read(package) {
            Ok(package) => (package.program, Some(package.interface)),
            Err(error) if entry.starts_with("snek_runner::") => {
                bail!("snek_runner hosted package is not a full mirtext package: {error}")
            }
            Err(_) => (
                pkg::program(package)
                    .or_else(|_| pkg::hosted(package))
                    .map_err(|it| anyhow::anyhow!(it))?,
                None,
            ),
        };
        let binding = if entry.starts_with("snek_runner::") {
            Some(add_snek_runner_imports(
                &mut program,
                interface
                    .as_mut()
                    .context("snek_runner hosted package has no interface")?,
            )?)
        } else {
            None
        };
        let request = mir2llvm::Request {
            interface: interface.as_ref(),
            binding: binding.as_ref(),
            ..mir2llvm::Request::default()
        };
        let options = NativeOptions {
            facts: match proof {
                Some(_) => Facts::ALL,
                None => Facts::NONE,
            },
            ..NativeOptions::new(machine)
        };
        let input: Input = match proof {
            Some(it) => it.of(&program).into(),
            None => (&program).into(),
        };
        let units = hosted::translate_units_with_request(input, entry, &options, count, &request)
            .map_err(|it| anyhow::anyhow!(it))?;
        let objects = hosted::objects_with_lto(&units, work, level, &options, count, LIMIT, lto)
            .map_err(|it| anyhow::anyhow!(it))?;
        let compile_c = |source: &Path| -> Result<PathBuf> {
            let object = source.with_extension("o");
            let mut clang = compile_c_command(self.target, source, &object)?;
            tools::run_within(&mut clang, LIMIT).map_err(|it| with_hint(self.target, it))?;
            Ok(object)
        };
        let hosted_o = compile_c(&hosted::save_runtime(work).map_err(|it| anyhow::anyhow!(it))?)?;
        let process_o = if entry.starts_with("snek_runner::") {
            let text = include_str!("../../rattle/snek_runner/process.c");
            let source = tools::save(work.join("snek_runner_process.c"), text);
            Some(compile_c(&source.map_err(|it| anyhow::anyhow!(it))?)?)
        } else {
            None
        };
        let mut link = tools::clang(self.target).map_err(anyhow::Error::msg)?;
        if !self.target.is_apple() {
            // What the objects are for. On a Mac every executable is that.
            link.arg("-pie");
        }
        link.args(["-pthread", "-lm"]).args(&objects).arg(&hosted_o);
        if let Some(process_o) = &process_o {
            link.arg(process_o);
        }
        if let Some(allocator) = allocator.object_path() {
            link.arg(allocator);
        }
        link.arg("-o").arg(work.join("program"));
        tools::run_within(&mut link, LIMIT).map_err(|it| with_hint(self.target, it))?;
        fs::create_dir_all(&folder)?;
        // The linker has closed its output in this build's private scratch directory.
        fs::rename(work.join("program"), &executable)?;
        Ok(executable)
    }
}

pub(crate) fn parse_allocator_spec(value: &str) -> Result<Allocator> {
    if value == "system" {
        return Ok(Allocator::System);
    }
    let Some((kind, path)) = value.split_once(':') else {
        bail!("allocator needs system, mimalloc:OBJECT or heap:OBJECT");
    };
    let path = PathBuf::from(path);
    if path.as_os_str().is_empty() {
        bail!("MIR2LLVM_HOSTED_ALLOCATOR has an empty object path");
    }
    match kind {
        "mimalloc" => Ok(Allocator::Mimalloc(path)),
        "heap" => Ok(Allocator::Heap(path)),
        _ => bail!("there is no hosted allocator `{kind}`"),
    }
}

/// The explicit standalone-hosted choices that must be copied into the plan
/// before step keys are resolved. Internal helper steps never use these.
pub(crate) fn hosted_plan_config() -> Result<HostedCodegen> {
    let allocator = env::var("MIR2LLVM_HOSTED_ALLOCATOR").unwrap_or_else(|_| "system".to_owned());
    let allocator_digest = if allocator == "system" {
        String::new()
    } else {
        let parsed = parse_allocator_spec(&allocator)?;
        let object = parsed
            .object_path()
            .context("custom allocator has no object")?;
        let bytes = fs::read(object)?;
        Digest::of_parts([bytes.as_slice()]).to_string()
    };
    let cgus = env::var("MIR2LLVM_HOSTED_CGUS")
        .ok()
        .map(|value| {
            value
                .parse::<NonZeroUsize>()
                .with_context(|| "MIR2LLVM_HOSTED_CGUS must be a positive integer")
        })
        .transpose()?
        .unwrap_or(NonZeroUsize::MIN);
    let features = match env::var("MIR2LLVM_HOSTED_FEATURES") {
        Ok(it) if !it.is_empty() => canonical_features(host_target()?, &it)?,
        Ok(_) | Err(env::VarError::NotPresent) => String::new(),
        Err(error) => return Err(error).context("MIR2LLVM_HOSTED_FEATURES"),
    };
    Ok(HostedCodegen {
        allocator,
        allocator_digest,
        cgus,
        features,
    })
}

/// One text for each set of features, whatever the list that named it, so that two lists of the same set have one cache key.
fn canonical_features(target: NativeTarget, list: &str) -> Result<String> {
    let machine = Machine::parse(target, "", list)
        .map_err(|it| anyhow::anyhow!("MIR2LLVM_HOSTED_FEATURES: {it}"))?;
    Ok(machine.processor().features())
}

#[cfg(test)]
mod test;
