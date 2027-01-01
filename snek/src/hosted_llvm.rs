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
use rattle_ir::types::{Type as MirType, Types};
use snek::Digest;
use snek::plan::HostedCodegen;
use snek_manifest::Hosted;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use std::{env, str};

/// Digest of the lowering and emission sources embedded by `snek`'s build script.
pub(crate) const BACKEND_DIGEST: &str = env!("SNEK_HOSTED_DIGEST");
// As in mir2llvm/examples/hosted.rs, allow whole compiler helpers to finish.
const LIMIT: Duration = Duration::MAX;

/// Joined bodies contain a forwarding function and an unresolved item ID for each C import.
/// Give the unresolved call the declared item name expected by the foreign lowering.
fn name_hosted_import(program: &mut Program, path: &str) -> Result<()> {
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
        callee.starts_with('#')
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

fn interface_type(
    types: &Types<'_>,
    id: rattle_ir::types::Id,
    lifetimes: &mut Vec<String>,
    lifetime: Option<usize>,
) -> Result<Type> {
    Ok(match types.get(id) {
        MirType::Unit => Type::Unit,
        MirType::Bool => Type::Scalar("bool".into()),
        MirType::Usize => Type::Scalar("usize".into()),
        MirType::Isize => Type::Scalar("isize".into()),
        MirType::Int(int) => Type::Scalar(int.rust().into()),
        MirType::Float(format) => Type::Float(*format),
        MirType::MaybeNan(format) => Type::MaybeNan(*format),
        MirType::Named(path, arguments) => {
            let arguments = arguments
                .iter()
                .map(|it| interface_type(types, *it, lifetimes, None))
                .collect::<Result<Vec<_>>>()?;
            let lifetime = if path == rattle_ir::interface::SLICE {
                let index = lifetime.context("slice parameter has no lifetime index")?;
                let name = format!("'_{index}");
                lifetimes.push(name.clone());
                vec![name]
            } else {
                Vec::new()
            };
            Type::Named {
                arguments,
                lifetimes: lifetime,
                path: path.clone(),
            }
        }
        MirType::Array(inner, length) => Type::Array(
            Box::new(interface_type(types, *inner, lifetimes, None)?),
            Box::new(Type::Number(*length)),
        ),
        MirType::MaybeUninit(inner) => {
            Type::MaybeUninit(Box::new(interface_type(types, *inner, lifetimes, None)?))
        }
        MirType::RawPointer | MirType::NonNull | MirType::Simd(..) | MirType::Witness(..) => {
            bail!("unsupported hosted foreign ABI type {}", types.name(id))
        }
        MirType::Const(number) => Type::Number(*number),
    })
}

fn hosted_signature(program: &Program, path: &str) -> Result<Signature> {
    let import = declared(path);
    let mut types = Types::new(program);
    let (found, result) = types
        .signature(&import, &[])
        .map_err(|error| anyhow::anyhow!("can't read the {import} MIR signature: {error}"))?;
    let mut lifetimes = Vec::new();
    let parameters = found
        .iter()
        .enumerate()
        .map(|(index, ty)| {
            Ok(Parameter {
                name: format!("_{index}"),
                ty: interface_type(&types, *ty, &mut lifetimes, Some(index))?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let result = interface_type(&types, result, &mut lifetimes, None)?;
    Ok(Signature {
        clauses: Vec::new(),
        docs: Vec::new(),
        generics: Vec::new(),
        is_total: false,
        is_unsafe: false,
        lifetimes,
        owner: None,
        parameters,
        receiver: None,
        result,
        source: Vec::new(),
    })
}

fn hosted_signature_text(signature: &Signature) -> String {
    let parameters = signature
        .parameters
        .iter()
        .map(|it| it.ty.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    format!("fn({parameters}) -> {}", signature.result)
}

fn same_hosted_abi(found: &Signature, expected: &Signature) -> bool {
    hosted_signature_text(found) == hosted_signature_text(expected)
}

/// Adds explicit hosted foreign declarations to a joined package. The wrapper's MIR supplies
/// the ABI, while the manifest supplies only the symbol mapping and its committed axioms.
fn add_hosted_imports(
    program: &mut Program,
    interface: &mut Interface,
    imports: &BTreeMap<String, String>,
    signatures: &BTreeMap<String, String>,
    axioms: &str,
) -> Result<CheckedBinding> {
    let mut binding = Binding::default();
    for (path, symbol) in imports {
        name_hosted_import(program, path)?;
        let expected = hosted_signature(program, path)?;
        ensure!(
            signatures
                .get(path)
                .is_some_and(|it| it == &hosted_signature_text(&expected)),
            "the {path} declaration differs from the committed hosted foreign ABI"
        );
        if let Some(found) = interface.imports.get(path) {
            ensure!(
                same_hosted_abi(found, &expected),
                "the {path} declaration differs from the hosted foreign ABI"
            );
        } else {
            interface.imports.insert(path.to_owned(), expected);
        }
        binding.imports.insert(path.clone(), symbol.clone());
    }
    binding
        .check_facade(interface)
        .map_err(|it| anyhow::anyhow!("hosted foreign imports: {it}"))?;
    binding
        .verify_text(axioms, program, interface)
        .map_err(|it| anyhow::anyhow!("hosted imports.axioms: {it}"))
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

/// Resolved, content-addressed inputs for one manifest's hosted foreign link.
#[derive(Clone, Debug)]
pub(crate) struct HostedInputs {
    pub root: PathBuf,
    pub imports: BTreeMap<String, String>,
    pub signatures: BTreeMap<String, String>,
    pub axioms: Vec<u8>,
    pub c_sources: Vec<PathBuf>,
    pub drivers: BTreeSet<PathBuf>,
    pub libraries: Vec<String>,
    pub flags: Vec<String>,
}

impl HostedInputs {
    fn add_tree(path: &Path, parts: &mut Vec<Vec<u8>>) -> io::Result<()> {
        if path
            .file_name()
            .is_some_and(|it| matches!(it.to_str(), Some("target" | ".tmp" | ".git")))
        {
            return Ok(());
        }
        let metadata = fs::symlink_metadata(path)?;
        if metadata.file_type().is_symlink() {
            parts.push(path.to_string_lossy().as_bytes().to_vec());
            let target = fs::read_link(path)?;
            parts.push(target.to_string_lossy().as_bytes().to_vec());
            if let Ok(bytes) = fs::read(path) {
                parts.push(bytes);
            }
            return Ok(());
        }
        if metadata.is_dir() {
            let mut entries = fs::read_dir(path)?.collect::<io::Result<Vec<_>>>()?;
            entries.sort_by_key(|it| it.path());
            for entry in entries {
                Self::add_tree(&entry.path(), parts)?;
            }
        } else if metadata.is_file() {
            parts.push(path.to_string_lossy().as_bytes().to_vec());
            parts.push(fs::read(path)?);
        }
        Ok(())
    }

    /// Resolve a manifest table while refusing paths outside the checkout.
    pub(crate) fn read(root: &Path, folder: &str, hosted: &Hosted) -> Result<Self> {
        let repository_file = |relative: &str| {
            let root_path = root.join(relative);
            let path = if root_path.exists() {
                root_path
            } else {
                root.join(folder).join(relative)
            };
            let path = path
                .canonicalize()
                .with_context(|| format!("can't read {relative}"))?;
            ensure!(
                path.starts_with(root),
                "hosted foreign path escapes the checkout: {relative}"
            );
            Ok::<_, anyhow::Error>(path)
        };
        let axioms_path = root
            .join(folder)
            .join(&hosted.axioms)
            .canonicalize()
            .with_context(|| format!("can't read hosted imports axioms {}", hosted.axioms))?;
        ensure!(
            axioms_path.starts_with(root),
            "hosted foreign axioms escape the checkout"
        );
        let axioms = fs::read(axioms_path)
            .with_context(|| format!("can't read hosted imports axioms {}", hosted.axioms))?;
        let c_sources = hosted
            .c
            .iter()
            .map(|it| repository_file(it))
            .collect::<Result<Vec<_>>>()?;
        let drivers = hosted
            .drivers
            .iter()
            .map(|it| repository_file(it))
            .collect::<Result<BTreeSet<_>>>()?;
        Ok(Self {
            root: root.to_owned(),
            imports: hosted.imports.clone(),
            signatures: hosted.signatures.clone(),
            axioms,
            c_sources,
            drivers,
            libraries: hosted.libraries.clone(),
            flags: hosted.flags.clone(),
        })
    }

    pub(crate) fn digest(&self) -> Result<Digest> {
        let mut parts: Vec<Vec<u8>> = vec![self.axioms.clone()];
        for path in &self.c_sources {
            parts.push(path.to_string_lossy().as_bytes().to_vec());
            parts.push(fs::read(path)?);
            Self::add_tree(path.parent().context("C source has no parent")?, &mut parts)?;
        }
        for path in &self.drivers {
            parts.push(path.to_string_lossy().as_bytes().to_vec());
        }
        if !self.drivers.is_empty() {
            Self::add_tree(&self.root, &mut parts)?;
        }
        for (path, symbol) in &self.imports {
            parts.push(path.as_bytes().to_vec());
            parts.push(symbol.as_bytes().to_vec());
            parts.push(
                self.signatures
                    .get(path)
                    .context("hosted import has no committed ABI signature")?
                    .as_bytes()
                    .to_vec(),
            );
        }
        for value in self.libraries.iter().chain(&self.flags) {
            parts.push(value.as_bytes().to_vec());
        }
        Ok(Digest::of_parts(parts.iter().map(Vec::as_slice)))
    }
}

/// What a hosted build runs. Its `clang` also compiles C for this host, and links it.
fn needs(target: NativeTarget, lto: Lto) -> Vec<&'static str> {
    let linker = match lto {
        Lto::None => None,
        Lto::Thin if target.is_apple() || target.is_windows() => Some("llvm-lto2"),
        Lto::Thin => Some("ld.lld"),
    };
    let all = [tools::PLAIN_CLANG, "clang", "opt", "llvm-link", "llc"];
    all.into_iter().chain(linker).collect()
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

    fn probe(&self, lto: Lto) -> Result<Digest> {
        let names = needs(self.target, lto);
        self.tools.ready(&names)?;
        if let Some(digest) = self.tools.selected_digest() {
            return Ok(digest);
        }
        let mut parts = Vec::new();
        for name in names {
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
        foreign: Option<&HostedInputs>,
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
        let foreign_sources = foreign
            .map(|it| {
                it.c_sources
                    .iter()
                    .map(fs::read)
                    .collect::<io::Result<Vec<_>>>()
            })
            .transpose()?;
        let mut foreign_key = Vec::new();
        if let Some(it) = foreign {
            foreign_key.push(it.axioms.clone());
            foreign_key.extend(foreign_sources.iter().flatten().cloned());
            for path in &it.c_sources {
                HostedInputs::add_tree(
                    path.parent().context("C source has no parent")?,
                    &mut foreign_key,
                )?;
            }
            for (path, symbol) in &it.imports {
                foreign_key.push(path.as_bytes().to_vec());
                foreign_key.push(symbol.as_bytes().to_vec());
                foreign_key.push(
                    it.signatures
                        .get(path)
                        .context("hosted import has no committed ABI signature")?
                        .as_bytes()
                        .to_vec(),
                );
            }
            for value in it.libraries.iter().chain(&it.flags) {
                foreign_key.push(value.as_bytes().to_vec());
            }
            for path in &it.drivers {
                foreign_key.push(path.to_string_lossy().as_bytes().to_vec());
            }
            if !it.drivers.is_empty() {
                HostedInputs::add_tree(&it.root, &mut foreign_key)?;
            }
        }
        let lto_name: &[u8] = match lto {
            Lto::None => b"lto-none",
            Lto::Thin => b"lto-thin",
        };
        let versions = self.versions(lto)?;
        let level_name = level.to_string();
        let count_name = count.get().to_string();
        let proven_name = [proof.is_some() as u8];
        let machine_features = machine.processor().features();
        let mut key_parts: Vec<&[u8]> = vec![
            b"snek hosted mir2llvm v6",
            package,
            entry.as_bytes(),
            self.target.triple().as_bytes(),
            machine.processor().name().as_bytes(),
            machine_features.as_bytes(),
            versions.as_bytes(),
            BACKEND_DIGEST.as_bytes(),
            level_name.as_bytes(),
            lto_name,
            count_name.as_bytes(),
            allocator.name().as_bytes(),
            allocator_bytes.as_slice(),
            &proven_name,
            mir2llvm::RUNTIME.as_bytes(),
            hosted::HEADER.as_bytes(),
            hosted::RUNTIME.as_bytes(),
        ];
        key_parts.extend(foreign_key.iter().map(Vec::as_slice));
        let key = Digest::of_parts(key_parts);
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
            Err(error) if foreign.is_some() => {
                bail!("hosted foreign package is not a full mirtext package: {error}")
            }
            Err(_) => (
                pkg::program(package)
                    .or_else(|_| pkg::hosted(package))
                    .map_err(|it| anyhow::anyhow!(it))?,
                None,
            ),
        };
        let binding = if let Some(foreign) = foreign {
            Some(add_hosted_imports(
                &mut program,
                interface
                    .as_mut()
                    .context("hosted foreign package has no interface")?,
                &foreign.imports,
                &foreign.signatures,
                str::from_utf8(&foreign.axioms).context("hosted imports.axioms is not UTF-8")?,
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
        let compile_c =
            |source: &Path, object: &Path, include_dir: Option<&Path>| -> Result<PathBuf> {
                let mut clang = tools::clang(self.target).map_err(anyhow::Error::msg)?;
                clang.args([
                    "-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c", "-fPIE", "-pthread",
                ]);
                if let Some(parent) = include_dir.or_else(|| source.parent()) {
                    clang.arg("-I").arg(parent);
                }
                clang.arg(source).arg("-o").arg(object);
                tools::run_within(&mut clang, LIMIT).map_err(|it| with_hint(self.target, it))?;
                Ok(object.to_path_buf())
            };
        let runtime = hosted::save_runtime(work).map_err(|it| anyhow::anyhow!(it))?;
        let hosted_o = compile_c(&runtime, &work.join("runtime.o"), None)?;
        let foreign_o = foreign
            .map(|it| {
                let snapshots = foreign_sources
                    .as_ref()
                    .context("hosted foreign sources were not snapshotted")?;
                it.c_sources
                    .iter()
                    .zip(snapshots.iter())
                    .enumerate()
                    .map(|(index, (source, bytes))| {
                        let snapshot = work.join(format!("foreign{index}.c"));
                        fs::write(&snapshot, bytes)?;
                        compile_c(
                            &snapshot,
                            &work.join(format!("foreign{index}.o")),
                            source.parent(),
                        )
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .transpose()?
            .unwrap_or_default();
        let mut link = tools::clang(self.target).map_err(anyhow::Error::msg)?;
        if !self.target.is_apple() {
            // What the objects are for. On a Mac every executable is that.
            link.arg("-pie");
        }
        link.args(["-pthread", "-lm"]).args(&objects).arg(&hosted_o);
        link.args(&foreign_o);
        if let Some(foreign) = foreign {
            let library = mir2llvm::library::Library {
                name: "hosted",
                modules: Vec::new(),
                sources: Vec::new(),
                drivers: foreign.drivers.clone(),
                exports: BTreeSet::new(),
                host: BTreeSet::new(),
                may_take: BTreeSet::new(),
                dlls: BTreeMap::new(),
                root: &foreign.root,
                level,
                limit: LIMIT,
            };
            let drivers = library
                .compile_drivers(self.target)
                .map_err(|it| anyhow::anyhow!(it))?;
            link.args(&drivers.archives)
                .args(&drivers.search)
                .args(&drivers.flags);
            link.args(&foreign.libraries).args(&foreign.flags);
        }
        if let Some(allocator) = allocator.object_path() {
            link.arg(allocator);
        }
        link.arg("-o").arg(work.join("program"));
        tools::run_within(&mut link, LIMIT).map_err(|it| with_hint(self.target, it))?;
        fs::create_dir_all(&folder)?;
        // Use a distinct name even across threads. Close the writable
        // descriptor before publishing an executable (ETXTBSY on Linux).
        let temporary = tempfile::NamedTempFile::new_in(&folder)?.into_temp_path();
        fs::rename(work.join("program"), &temporary)?;
        temporary.persist(&executable)?;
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
