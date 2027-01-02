//! The planner's sandbox and its cache. A child worker needs neither.
use super::*;
use crate::{
    cores::Cores,
    files::{Hashing, copy},
    repo::Pins,
    store::Store,
};
use snek::{
    plan::{Kind, Step},
    session::{Outputs, Resolved},
};
use std::ffi::OsString;
use std::time::Duration;

const LAYOUT: &str = "proofs crates tests tmp home kept stdlib rattle";
// Older workers create the directory before locking it and don't take .gate.
pub(super) const LEGACY_GRACE: Duration = Duration::from_secs(60 * 60);
pub struct Sandbox {
    sealed: Sealed,
    places: Vec<OsString>,
    cores: Cores,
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

pub(super) fn missing_tool(program: &str) -> Digest {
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

pub(super) fn tool_version(program: &str, args: &[&str]) -> Result<Digest> {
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
pub(super) const MACOS_LD_VERSION_FLAGS: &[&str] = &["-arch", "arm64", "-v", "-r", "-o"];

#[cfg(target_os = "macos")]
pub(super) fn macos_ld_version(cc: &str) -> Result<Digest> {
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
        let worker_hash = worker::digest()?;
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

pub(super) fn sweep_stale(root: &Path, grace: Duration) -> Result<()> {
    let gate = crate::files::open_lock(root.join(".gate"))?;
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
    Ok(crate::files::Held::take(lock)?.is_some())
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
