//! The pinned compiler and the programs we execute are trusted. A fresh directory
//! catches accidental relative reads and keeps writes away from the shared store.
use crate::{
    cores::Cores,
    repo::Pins,
    store::{Hashing, Store, copy, hash},
};
use anyhow::{Context, Result, bail, ensure};
use snek::{
    Digest,
    plan::{Kind, Step},
    session::{Outputs, Resolved},
};
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::Duration,
};
use tempfile::NamedTempFile;
mod interpret;
mod marks;
mod print;
pub mod process;
mod run;

/// The committed list explains each assumption on a separate line.
pub(crate) fn committed_axioms(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|it| !it.starts_with("    // Why: "))
        .collect()
}
#[cfg(test)]
pub(crate) mod test;
mod tool;
pub(crate) mod worker;

const LAYOUT: &str = "proofs crates tests tmp home kept stdlib rattle";
// Older workers create the directory before locking it and don't take .gate.
const LEGACY_GRACE: Duration = Duration::from_secs(60 * 60);
// This marker is embedded in the executable so a copied worker cannot hide a
// change to the sandbox implementation from the cache key.
#[used]
static SOURCE_MARKER: &[u8] =
    concat!("SNEK_SANDBOX_DIGEST=", env!("SNEK_SANDBOX_DIGEST")).as_bytes();

fn source() -> Result<Digest> {
    let source = SOURCE_MARKER
        .strip_prefix(b"SNEK_SANDBOX_DIGEST=")
        .context("invalid sandbox source marker")?;
    std::str::from_utf8(source)
        .context("sandbox source marker isn't UTF-8")?
        .parse()
        .context("invalid sandbox source digest")
}
pub struct Done {
    pub status: u8,
    pub outputs: Outputs,
    pub text: String,
    pub kept: Option<NamedTempFile>,
}
pub struct Sandbox {
    sealed: Sealed,
    places: Vec<OsString>,
    cores: Cores,
}
pub(crate) struct Sealed {
    stdlib: PathBuf,
    checkout: PathBuf,
    commit: String,
    work_root: PathBuf,
    worker: Digest,
    image_tools: Digest,
    source: Digest,
}
impl Sealed {
    fn digest(&self) -> Digest {
        let parts = vec![
            LAYOUT.as_bytes(),
            self.commit.as_bytes(),
            self.source.as_bytes(),
        ];
        #[cfg(feature = "scale-stub")]
        let scale = crate::scale().then_some(b"scale-stub".as_slice());
        #[cfg(not(feature = "scale-stub"))]
        let scale: Option<&[u8]> = None;
        Digest::of_parts(parts.into_iter().chain(scale))
    }
}

fn missing_tool(program: &str) -> Digest {
    Digest::of_parts([b"missing".as_slice(), program.as_bytes()])
}

fn probe(program: &str, command: &mut Command) -> Result<Option<Output>> {
    match command.output() {
        Ok(output) => Ok(Some(output)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(error).with_context(|| format!("can't run {program} for image cache key"))
        }
    }
}

fn tool_version(program: &str, args: &[&str]) -> Result<Digest> {
    let Some(output) = probe(program, Command::new(program).args(args))? else {
        return Ok(missing_tool(program));
    };
    ensure!(
        output.status.success(),
        "{program} failed while reading its version: {}",
        code(&output)
    );
    Ok(Digest::of_parts([
        output.stdout.as_slice(),
        output.stderr.as_slice(),
    ]))
}

#[cfg(target_os = "macos")]
const MACOS_LD_VERSION_FLAGS: &[&str] = &["-arch", "arm64", "-v", "-r", "-o"];

#[cfg(target_os = "macos")]
fn macos_ld_version(cc: &str) -> Result<Digest> {
    // Apple ld64 only exits successfully for a version query with no input
    // when it is invoked directly. The Nix ld wrapper adds its SDK flags,
    // making that form fail with "no object files specified". Give both
    // implementations a tiny, deterministic object and make a relocatable
    // output that does not require a platform entry point.
    let folder = tempfile::tempdir().context("can't create a linker probe directory")?;
    let source = folder.path().join("probe.c");
    let object = folder.path().join("probe.o");
    fs::write(&source, "static int snek_ld_probe;\n")?;
    let Some(output) = probe(
        cc,
        Command::new(cc)
            .args([
                "-arch",
                "arm64",
                "-mmacosx-version-min=11.0",
                "-x",
                "c",
                "-c",
                "-o",
            ])
            .arg(&object)
            .arg(&source),
    )?
    else {
        return Ok(missing_tool(cc));
    };
    ensure!(
        output.status.success(),
        "cc failed while preparing the ld version probe: {}",
        code(&output)
    );
    let object = object
        .to_str()
        .context("ld version probe path isn't UTF-8")?;
    let mut args = MACOS_LD_VERSION_FLAGS.to_vec();
    args.extend(["/dev/null", object]);
    tool_version("ld", &args)
}

impl Sandbox {
    pub fn new(caches: &Path, pins: &Pins, _store: &Store) -> Result<Self> {
        Self::new_with_images(caches, pins, false, crate::jobs::interpreter_cores()?)
    }

    pub fn new_with_images(
        caches: &Path,
        pins: &Pins,
        need_image_tools: bool,
        cores: usize,
    ) -> Result<Self> {
        let work_root = caches.join("snek/work");
        fs::create_dir_all(&work_root)?;
        sweep_stale(&work_root, LEGACY_GRACE)?;
        let worker = std::env::current_exe()?;
        // Unit tests run inside libtest, which has no __step entry point.
        #[cfg(test)]
        let worker = std::env::var_os("SNEK_WORKER")
            .map(PathBuf::from)
            .unwrap_or(worker);
        // Hash the same inode runner::Program copies even across a rebuild.
        #[cfg(all(target_os = "linux", not(test)))]
        let worker_hash = hash(&File::open("/proc/self/exe")?)?;
        #[cfg(not(all(target_os = "linux", not(test))))]
        let worker_hash = hash(&File::open(&worker)?)?;
        // Foreign image scripts may invoke either compiler. Probe them only
        // when this repository has an image plan, so ordinary proof and test
        // runs work on hosts without a C or Rust compiler.
        let image_tools = if need_image_tools {
            let cc = tool_version("cc", &["--version"])?;
            let rustc = tool_version("rustc", &["-vV"])?;
            #[cfg(target_os = "macos")]
            let ld = macos_ld_version("cc")?;
            #[cfg(not(target_os = "macos"))]
            let ld = tool_version("ld", &["--version"])?;
            let cargo = tool_version("cargo", &["--version"])?;
            let liburing_include = std::env::var_os("LIBURING_INCLUDE")
                .unwrap_or_default()
                .as_encoded_bytes()
                .to_vec();
            let liburing_lib = std::env::var_os("LIBURING_LIB")
                .unwrap_or_default()
                .as_encoded_bytes()
                .to_vec();
            Digest::of_parts([
                cc.as_bytes(),
                rustc.as_bytes(),
                ld.as_bytes(),
                cargo.as_bytes(),
                liburing_include.as_slice(),
                liburing_lib.as_slice(),
            ])
        } else {
            Digest::of(&[])
        };
        let source = source()?;
        let sealed = Sealed {
            stdlib: pins.stdlib.clone(),
            checkout: pins.checkout.clone(),
            commit: pins.commit.clone(),
            work_root,
            worker: worker_hash,
            image_tools,
            source,
        };
        for folder in [&sealed.stdlib, &sealed.checkout] {
            ensure!(folder.is_dir(), "missing {}", folder.display());
        }
        let places = vec![
            pins.stdlib.clone().into(),
            pins.stdlib_hash.clone().into(),
            pins.checkout.clone().into(),
            pins.commit.clone().into(),
            image_tools.to_string().into(),
            source.to_string().into(),
            worker.into(),
        ];
        Ok(Self {
            sealed,
            places,
            cores: Cores::new(cores)?,
        })
    }
    pub fn cores(&self) -> &Cores {
        &self.cores
    }
    pub fn places(&self) -> &[OsString] {
        &self.places
    }
    pub fn digest(&self) -> Digest {
        self.sealed.digest()
    }
    pub fn worker_digest(&self) -> Digest {
        self.sealed.worker
    }
    pub fn image_tools_digest(&self) -> Digest {
        self.sealed.image_tools
    }
    pub fn run(
        &self,
        step: &Step,
        resolved: &Resolved,
        store: &Store,
        kept: Option<&Path>,
    ) -> Result<Done> {
        if crate::scale() {
            let mut outputs = Outputs::new();
            for name in &step.outputs {
                let bytes = format!("scale-stub:{}:{}\n", step.name(), name)
                    .as_bytes()
                    .iter()
                    .copied()
                    .cycle()
                    .take(16384)
                    .collect::<Vec<_>>();
                let digest = Digest::of(&bytes);
                let mut file = store.temporary()?;
                file.write_all(&bytes)?;
                store.add(digest, file)?;
                outputs.insert(name.clone(), digest);
            }
            return Ok(Done {
                status: 0,
                outputs,
                text: String::new(),
                kept: None,
            });
        }
        let image = (step.kind == Kind::Image).then_some(step.crate_name.as_str());
        let files = resolved
            .inputs
            .iter()
            .map(|(name, d)| Ok((name.as_str(), store.file(*d)?)))
            .collect::<Result<Vec<_>>>()?;
        let work = self.sealed.stage(files, image, step.has_checkout)?;
        let result = work.run(
            &step.command,
            &step.outputs,
            step.kept.as_deref(),
            kept,
            image,
            Some(&self.cores.descriptor),
        )?;
        let mut outputs = Outputs::new();
        if result.status == 0 {
            for name in &step.outputs {
                let mut file = store.temporary()?;
                let mut hashing = Hashing::new(&mut file);
                copy(&mut work.output(name)?, &mut hashing)?;
                let digest = hashing.digest();
                store.add(digest, file)?;
                outputs.insert(name.clone(), digest);
            }
        }
        Ok(Done { outputs, ..result })
    }
}

pub fn relative(path: &str) -> Result<&Path> {
    let it = Path::new(path);
    ensure!(
        !path.is_empty() && it.components().all(|it| matches!(it, Component::Normal(_))),
        "invalid staged path {path}"
    );
    Ok(it)
}

fn mode(path: &Path, bits: u32) -> Result<()> {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(bits))?;
    Ok(())
}

/// Gives a staged file this mode, unless it has it. The file may be a hard link into the shared cache, whose mode a chmod would
/// change for every run, so another mode is an error there.
fn file_mode(path: &Path, bits: u32) -> Result<()> {
    let found = fs::symlink_metadata(path)?;
    ensure!(found.is_file(), "{} isn't a file", path.display());
    #[cfg(unix)]
    {
        let now = found.mode() & 0o777;
        if now == bits {
            return Ok(());
        }
        ensure!(
            found.nlink() == 1,
            "{} is a hard link with mode {now:o}, and needs {bits:o}",
            path.display()
        );
    }
    mode(path, bits)
}

fn freeze(path: &Path) -> Result<()> {
    #[cfg(unix)]
    if fs::metadata(path)?.permissions().mode() & 0o777 == 0o555 {
        return Ok(());
    }
    for it in fs::read_dir(path)? {
        let it = it?;
        if it.file_type()?.is_dir() {
            freeze(&it.path())?;
        } else if it.file_type()?.is_file() {
            #[cfg(unix)]
            file_mode(
                &it.path(),
                if it.metadata()?.permissions().mode() & 0o111 != 0 {
                    0o555
                } else {
                    0o444
                },
            )?;
        }
    }
    mode(path, 0o555)
}

fn thaw(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        #[cfg(unix)]
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                thaw(&entry.path())?;
            }
        }
    }
    Ok(())
}

fn remove_work(dir: &Path) -> io::Result<()> {
    // An interruption after directory removal can leave just the sibling lock.
    if dir.try_exists()? {
        thaw(dir)?;
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

fn report_cleanup(path: &Path, result: io::Result<()>) {
    if let Err(error) = result
        && error.kind() != io::ErrorKind::NotFound
    {
        eprintln!("can't clean up {}: {error}", path.display());
    }
}

fn sweep_stale(root: &Path, grace: Duration) -> Result<()> {
    let gate = crate::store::open_lock(root.join(".gate"))?;
    gate.lock()?;
    for entry in fs::read_dir(root)? {
        match entry {
            Ok(entry) => report_cleanup(&entry.path(), sweep_entry(&entry, grace)),
            Err(error) => report_cleanup(root, Err(error)),
        }
    }
    Ok(())
}

// PID liveness is unreliable across namespaces. Probe the lock and close it
// before deleting anything on Windows. The sweep still holds .gate.
fn unlocked(path: &Path) -> io::Result<bool> {
    let lock = File::options().read(true).write(true).open(path)?;
    Ok(crate::store::Held::take(lock)?.is_some())
}

fn sweep_entry(entry: &fs::DirEntry, grace: Duration) -> io::Result<()> {
    let name = entry.file_name();
    let name = name.to_string_lossy();
    let Some(name) = name.strip_prefix("work.") else {
        return Ok(());
    };
    let path = entry.path();
    let kind = entry.file_type()?;
    if kind.is_file() && name.ends_with(".lock") && unlocked(&path)? {
        remove_work(&path.with_extension(""))?;
        fs::remove_file(path)?;
    } else if kind.is_dir()
        && !path.with_added_extension("lock").try_exists()?
        && entry
            .metadata()?
            .modified()?
            .elapsed()
            .is_ok_and(|age| age > grace)
    {
        let legacy = path.join(".lock");
        if !legacy.try_exists()? || unlocked(&legacy)? {
            remove_work(&path)?;
        }
    }
    Ok(())
}

pub struct Work<'a> {
    lock: Option<File>,
    dir: PathBuf,
    commit: &'a str,
}
impl Drop for Work<'_> {
    fn drop(&mut self) {
        let result = remove_work(&self.dir).and_then(|()| {
            drop(self.lock.take());
            fs::remove_file(self.dir.with_added_extension("lock"))
        });
        report_cleanup(&self.dir, result);
    }
}

impl Sealed {
    pub(crate) fn stage(
        &self,
        files: Vec<(&str, PathBuf)>,
        image: Option<&str>,
        has_checkout: bool,
    ) -> Result<Work<'_>> {
        let gate = crate::store::open_lock(self.work_root.join(".gate"))?;
        gate.lock()?;
        let dir = tempfile::Builder::new()
            .prefix(&format!("work.{}.", std::process::id()))
            .tempdir_in(&self.work_root)?;
        let lock = File::create_new(dir.path().with_added_extension("lock"))?;
        lock.lock()?;
        let work = Work {
            lock: Some(lock),
            dir: dir.keep(),
            commit: &self.commit,
        };
        drop(gate);
        for name in ["proofs", "crates", "tests", "tmp", "home", "kept"] {
            fs::create_dir(work.path(name))?;
        }
        for (path, from) in files {
            let path = match image {
                Some(name) => crate::image::place(name, path)?,
                None => relative(path)?.to_owned(),
            };
            // Older sweepers would mistake this input for an idle worker's lock.
            ensure!(!path.starts_with(".lock"), "reserved work path .lock");
            ensure!(
                !path.starts_with("tmp") && !path.starts_with("kept") && !path.starts_with("home"),
                "input in scratch space"
            );
            let to = work.path(&path);
            fs::create_dir_all(to.parent().context("missing parent")?)?;
            stage_input(&from, &to)
                .with_context(|| format!("staging {} from {}", to.display(), from.display()))?;
        }
        for entry in fs::read_dir(&work.dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && !["tmp", "home", "kept"]
                    .iter()
                    .any(|n| entry.file_name() == *n)
            {
                freeze(&entry.path())?;
            }
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&self.stdlib, work.path("stdlib"))?;
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&self.stdlib, work.path("stdlib"))?;
        if has_checkout {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&self.checkout, work.path("rattle"))?;
            #[cfg(windows)]
            std::os::windows::fs::symlink_dir(&self.checkout, work.path("rattle"))?;
        }
        mode(&work.dir, 0o555)?;
        Ok(work)
    }
}

/// Cache objects are immutable. Keep the inode shared with the cache and only copy when the
/// source is writable or the two paths are on different filesystems.
fn stage_input(from: &Path, to: &Path) -> Result<()> {
    #[cfg(unix)]
    let readonly = {
        let mode = fs::metadata(from)?.permissions().mode() & 0o777;
        mode == 0o444 || mode == 0o555
    };
    #[cfg(not(unix))]
    let readonly = false;
    if readonly {
        match fs::hard_link(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() != io::ErrorKind::CrossesDevices => return Err(error.into()),
            Err(_) => {}
        }
    }
    let mut file = File::create_new(to)?;
    copy(&mut File::open(from)?, &mut file)?;
    #[cfg(unix)]
    let executable = fs::metadata(from)?.permissions().mode() & 0o111 != 0;
    #[cfg(not(unix))]
    let executable = false;
    mode(to, if executable { 0o555 } else { 0o444 })
}

impl Work<'_> {
    pub fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.dir.join(name)
    }
    pub fn command(&self, name: &str) -> Command {
        let mut cmd = Command::new(name);
        cmd.current_dir(&self.dir)
            .env_clear()
            .stdin(Stdio::null())
            .env("HOME", "home")
            .env("TMPDIR", "tmp")
            .env("LANG", "C.UTF-8")
            .env("TERM", "dumb")
            .env("RATTLE_COMMIT", self.commit);
        #[cfg(target_os = "linux")]
        cmd.env(
            "GLIBC_TUNABLES",
            "glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000",
        );
        cmd
    }
    fn executable(&self, name: &str) -> Result<Command> {
        file_mode(&self.path(relative(name)?), 0o555)?;
        Ok(self.command(name))
    }
    fn output(&self, name: &str) -> Result<File> {
        let file = self.path(destination(name)?);
        ensure!(
            fs::symlink_metadata(&file)
                .with_context(|| format!("step passed without output {name}"))?
                .is_file(),
            "invalid output {name}"
        );
        Ok(File::open(file)?)
    }
    fn run(
        &self,
        words: &[String],
        outputs: &[String],
        kept: Option<&str>,
        before: Option<&Path>,
        image: Option<&str>,
        cores: Option<&File>,
    ) -> Result<Done> {
        let cache = kept.map(destination).transpose()?;
        if let (Some(cache), Some(archive)) = (&cache, before) {
            let cache = self.path(cache);
            fs::create_dir(&cache)?;
            for entry in tar::Archive::new(File::open(archive)?).entries()? {
                let mut entry = entry?;
                ensure!(
                    entry.header().entry_type().is_file() || entry.header().entry_type().is_dir(),
                    "unexpected file in trial cache"
                );
                ensure!(entry.unpack_in(&cache)?, "invalid trial path");
            }
        }
        let mut text = String::new();
        let status = self.execute(words, outputs, image, cores, &mut text)?;
        let kept = if let Some(cache) = cache {
            let cache = self.path(cache);
            fs::create_dir_all(&cache)?;
            let mut file = NamedTempFile::new()?;
            let mut tar = tar::Builder::new(&mut file);
            tar.follow_symlinks(false);
            tar.append_dir_all(".", &cache)?;
            tar.finish()?;
            drop(tar);
            Some(file)
        } else {
            None
        };
        Ok(Done {
            status,
            text,
            kept,
            outputs: Outputs::new(),
        })
    }
    fn execute(
        &self,
        words: &[String],
        outputs: &[String],
        image: Option<&str>,
        cores: Option<&File>,
        text: &mut String,
    ) -> Result<u8> {
        let (op, args) = words.split_first().context("empty command")?;
        if let Some(program) = image {
            let script = crate::image::place(program, op)?
                .to_string_lossy()
                .into_owned();
            return crate::image::link(self, program, &script, text);
        }
        match op.as_str() {
            "stdlib/rattle" => {
                let mut cmd = self.command(op);
                let mut writes = false;
                for word in args {
                    if writes {
                        cmd.arg(destination(word)?);
                    } else {
                        cmd.arg(word);
                    }
                    writes = matches!(
                        word.as_str(),
                        "--output" | "--codegen-output" | "--export-output"
                    );
                }
                finish(process::output(&mut cmd)?, text)
            }
            "tool" => tool::build(self, args.first().context("missing tool")?, text),
            "hosted-helper" => tool::hosted(self, args, outputs, text),
            "copy-helper" => {
                let ([source], [target]) = (args, outputs) else {
                    bail!("invalid helper copy")
                };
                fs::copy(
                    self.path(relative(source)?),
                    self.path(destination(target)?),
                )?;
                Ok(0)
            }
            "missing-helper" => bail!("{}", args.first().context("missing helper diagnostic")?),
            "hosted-join" => {
                let [output] = outputs else {
                    bail!("invalid hosted join output")
                };
                finish(
                    process::output(
                        self.executable("proofs/join")?
                            .arg(destination(output)?)
                            .args(args),
                    )?,
                    text,
                )
            }
            "hosted-mirtext" => run::mirtext(self, args, outputs, text),
            "print" | "hosted-print" => print::package(self, args, op == "print", text),
            "answers" => interpret::answers(
                self,
                args,
                outputs,
                cores.context("missing interpreter slots")?,
                text,
            ),
            "marks" => marks::run(self, args, outputs, text),
            "entry" | "hosted-entry" => run::entry(self, args, outputs, op == "hosted-entry", text),
            "axioms" => run::axioms(self, args, text),
            "test" | "hosted-test" => run::tests(self, args, outputs, op == "hosted-test", text),
            "count" | "time" => run::measure(self, op, args, text),
            _ => bail!("unknown step {op}"),
        }
    }
}

fn destination(name: &str) -> Result<String> {
    let name = name.strip_prefix("proofs/").unwrap_or(name);
    ensure!(
        relative(name)?.components().count() == 1,
        "invalid output {name}"
    );
    Ok(format!("tmp/{name}"))
}
fn code(output: &Output) -> u8 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = output.status.signal() {
            return 128_u8.saturating_add(sig as u8);
        }
    }
    output
        .status
        .code()
        .and_then(|c| c.try_into().ok())
        .unwrap_or(1)
}
pub fn finish(output: Output, text: &mut String) -> Result<u8> {
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(code(&output))
}
