//! Runs a step in a sandbox that has its inputs, can't write to them, and gives its outputs back through a pipe.

use crate::cores::Cores;
use crate::repo::{Pins, output};
use crate::store::{Hashing, Store, copy, unless};
use anyhow::{Context, Result, ensure};
use snek::Digest;
use snek::frame::{Frames, Next};
use snek::plan::{Kind, Step};
use snek::session::{Outputs, Resolved};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use tempfile::NamedTempFile;

#[cfg(test)]
mod test;

const SCRIPT: &str = include_str!("../../rattle/snek_runner/src/step.sh");
/// Far more than any header takes.
const LONGEST_HEADER: u64 = 1 << 16;
/// Where a step that asks for it sees the pinned Rattle's repository.
const CHECKOUT: &str = "/rattle";
/// Where a trial sees what an earlier one kept.
const KEPT: &str = "/kept.tar";

pub struct Sandbox {
    bwrap: PathBuf,
    sealed: Sealed,
    checkout: PathBuf,
    /// Where all of that is on this host, in the order in which `rattle/snek_runner/src/seal.rt` reads it.
    places: Vec<OsString>,
    /// What the steps that run the interpreter share.
    cores: Cores,
}

/// What every step sees besides its own inputs. Each word for `bwrap` comes with what the key has in its place, so nothing
/// can be shown to a step that its key leaves out. What only starts a sandbox is in no key.
struct Sealed {
    words: Vec<OsString>,
    keyed: Vec<Vec<u8>>,
}

/// The files of this host that every step sees.
struct Shown<'a> {
    /// Where the `/usr` of each is, in Nix's store, whose paths change with what is in them.
    root: &'a str,
    /// The folder in Nix's store with the root's loader.
    glibc: &'a str,
    /// The loader's cache, with its hash.
    libraries: (PathBuf, Digest),
    passwd: (PathBuf, Digest),
    hosts: (PathBuf, Digest),
    /// The proven standard library, with its pinned hash.
    stdlib: (&'a Path, &'a str),
}

impl Sealed {
    /// No network, an empty home and an empty /proofs. The output of a step has to leave through a pipe.
    fn new(shown: &Shown) -> Self {
        let mut it = Sealed {
            words: Vec::new(),
            keyed: Vec::new(),
        };
        for space in ["user", "ipc", "pid", "uts", "cgroup-try", "net"] {
            it.say(&[&format!("--unshare-{space}")]);
        }
        it.say(&["--new-session", "--clearenv", "--chdir", "/"]);
        for (name, value) in [
            ("PATH", "/usr/bin"),
            ("HOME", "/home/build"),
            ("USER", "build"),
            ("LANG", "C.UTF-8"),
            ("TERM", "dumb"),
            // `rattle/steps.py` reads it. The step's own key has the commit.
            ("RATTLE_COMMIT", ""),
        ] {
            it.say(&["--setenv", name, value]);
        }
        let Shown { root, glibc, .. } = shown;
        it.say(&["--ro-bind", "/nix/store", "/nix/store"]);
        // The loader looks up libraries only in a cache beside its own files.
        it.say(&["--tmpfs", &format!("{glibc}/etc")]);
        it.show(&shown.libraries, &format!("{glibc}/etc/ld.so.cache"));
        it.say(&["--ro-bind", &format!("{root}/usr"), "/usr"]);
        for folder in ["bin", "lib", "lib64"] {
            it.say(&["--symlink", &format!("usr/{folder}"), &format!("/{folder}")]);
        }
        it.show(&shown.passwd, "/etc/passwd");
        it.show(&shown.hosts, "/etc/hosts");
        it.say(&["--proc", "/proc", "--dev", "/dev"]);
        for folder in ["/tmp", "/home/build", "/proofs"] {
            it.say(&["--tmpfs", folder]);
        }
        it.bind(shown.stdlib.0, shown.stdlib.1.as_bytes(), "/stdlib");
        it
    }

    /// Words that are the same on every host, or that name what they show.
    fn say(&mut self, words: &[&str]) {
        self.words.extend(words.iter().map(OsString::from));
        self.keyed
            .extend(words.iter().map(|it| it.as_bytes().to_vec()));
    }

    /// Shows what is at a path of this host, for which the key has `keyed`.
    fn bind(&mut self, from: &Path, keyed: &[u8], to: &str) {
        self.say(&["--ro-bind"]);
        self.words.push(from.into());
        self.keyed.push(keyed.to_vec());
        self.say(&[to]);
    }

    fn show(&mut self, (file, digest): &(PathBuf, Digest), to: &str) {
        self.bind(file, digest.as_bytes(), to);
    }

    /// The rest is the same for every step: where `run` puts what only some have, and what it starts.
    fn digest(&self, script: &str) -> Digest {
        let rest = [CHECKOUT, KEPT].into_iter().chain(runner(script));
        let sealed = self.keyed.iter().map(Vec::as_slice);
        Digest::of_parts(sealed.chain(rest.map(str::as_bytes)))
    }
}

/// What a command did.
pub struct Done {
    pub status: u8,
    pub outputs: Outputs,
    /// All that it printed.
    pub text: String,
    /// AnTT's cache, as an archive that only a sandbox opens.
    pub kept: Option<NamedTempFile>,
}

/// What starts in each sandbox, before the step's own words.
fn runner(script: &str) -> [&str; 5] {
    ["--", "bash", "-c", script, "snek"]
}

impl Sandbox {
    /// `caches` is the folder with those of `rattle/sandbox.sh`, which shares the loader's cache with this.
    pub fn new(repo: &Path, caches: &Path, pins: &Pins, store: &Store) -> Result<Self> {
        let bwrap = bwrap();
        let root = root(repo, store)?;
        let loader = Path::new(&root).join("usr/lib64/ld-linux-x86-64.so.2");
        let loader = fs::canonicalize(&loader)
            .with_context(|| format!("can't find {}", loader.display()))?;
        let glibc = loader.ancestors().nth(2).and_then(Path::to_str);
        let name = Path::new(&root).file_name().and_then(OsStr::to_str);
        let (glibc, name) = glibc.zip(name).context("the root isn't in Nix's store")?;
        let libraries = caches.join(format!("rattle2/roots/{name}.ld.so.cache"));
        let libraries = published(&libraries, || find_libraries(&bwrap, &root))?;
        let (user, group) = user()?;
        // The steps see this run's own copies, which nothing replaces after they were hashed.
        let own = |bytes: &[u8]| {
            let digest = store.add_bytes(bytes)?;
            Ok::<_, anyhow::Error>((store.file(digest)?, digest))
        };
        let shown = Shown {
            root: &root,
            glibc,
            libraries: own(&libraries)?,
            passwd: own(format!("build:x:{user}:{group}::/home/build:/bin/bash\n").as_bytes())?,
            hosts: own(b"127.0.0.1 localhost\n")?,
            stdlib: (&pins.stdlib, &pins.stdlib_hash),
        };
        let places: [&OsStr; 10] = [
            bwrap.as_ref(),
            root.as_ref(),
            glibc.as_ref(),
            shown.libraries.0.as_ref(),
            shown.passwd.0.as_ref(),
            shown.hosts.0.as_ref(),
            pins.stdlib.as_ref(),
            pins.stdlib_hash.as_ref(),
            pins.checkout.as_ref(),
            pins.commit.as_ref(),
        ];
        Ok(Sandbox {
            places: places.map(OsStr::to_owned).into(),
            sealed: Sealed::new(&shown),
            bwrap,
            checkout: pins.checkout.clone(),
            cores: Cores::new(thread::available_parallelism()?.get())?,
        })
    }

    /// Where this host has what the sandboxes show, for the runner.
    pub fn places(&self) -> &[OsString] {
        &self.places
    }

    pub fn cores(&self) -> &Cores {
        &self.cores
    }

    /// What decides how a step runs, besides the step.
    pub fn digest(&self) -> Digest {
        self.sealed.digest(SCRIPT)
    }

    /// Runs a step. An error is the sandbox's own, and says nothing about the step.
    pub fn run(
        &self,
        step: &Step,
        resolved: &Resolved,
        store: &Store,
        kept: Option<&Path>,
    ) -> Result<Done> {
        let mut command = if step.kind == Kind::Answers {
            self.cores.lend(&self.bwrap)?
        } else {
            let mut command = Command::new(&self.bwrap);
            command.stdin(Stdio::null());
            command
        };
        command.arg("--die-with-parent").args(&self.sealed.words);
        let mut bind = |from: &Path, to: &str| {
            command.arg("--ro-bind").arg(from).arg(to);
        };
        if step.has_checkout {
            bind(&self.checkout, CHECKOUT);
        }
        for (path, digest) in &resolved.inputs {
            bind(&store.file(*digest)?, path);
        }
        if let Some(kept) = kept {
            bind(kept, KEPT);
        }
        command.args(runner(SCRIPT));
        command.arg(step.kept.as_deref().unwrap_or_default());
        command
            .arg(step.outputs.len().to_string())
            .args(&step.outputs)
            .args(&step.command);

        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("can't start {}", self.bwrap.display()))?;
        let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
        let (mut stdout, mut stderr) = (stdout.context("no stdout")?, stderr.context("no stderr")?);
        let (sent, text) = thread::scope(|scope| {
            let text = scope.spawn(move || {
                let mut text = Vec::new();
                stderr.read_to_end(&mut text).map(|_| text)
            });
            let sent = receive(&mut stdout, step, store);
            // The sandbox ends when nobody reads what it sends.
            drop(stdout);
            (sent, text.join())
        });
        let status = child.wait()?;
        let text = text.map_err(|_| anyhow::anyhow!("the thread that reads stderr panicked"))??;
        let text = String::from_utf8_lossy(&text).into_owned();
        let sent = sent.with_context(|| text.clone())?;
        ensure!(status.success(), "the sandbox ended with {status}: {text}");
        Ok(Done { text, ..sent })
    }
}

/// Ubuntu lets a program use a user namespace only if AppArmor has a profile for it. It has one for this path, and none for
/// Nix's.
fn bwrap() -> PathBuf {
    let ours = Path::new("/usr/bin/bwrap");
    let is_restricted =
        fs::read_to_string("/proc/sys/kernel/apparmor_restrict_unprivileged_userns")
            .is_ok_and(|it| it.trim() == "1");
    if is_restricted && ours.exists() {
        ours.to_owned()
    } else {
        "bwrap".into()
    }
}

/// Where Nix's store has the `/usr` of each sandbox.
fn root(repo: &Path, store: &Store) -> Result<String> {
    let read = |file: &str| {
        let path = repo.join(file);
        fs::read(&path).with_context(|| format!("can't read {}", path.display()))
    };
    // Nix takes a while to say where it is, and says the same for the same files.
    let flake = Digest::of_parts([&*read("flake.nix")?, &read("flake.lock")?]);
    if let Some(root) = store.root(flake).filter(|it| Path::new(it).exists()) {
        return Ok(root);
    }
    let mut command = Command::new("bash");
    let root = output(command.arg(repo.join("rattle/sandbox.sh")).arg("--root"))?;
    store.set_root(flake, root.trim())?;
    Ok(root.trim().to_owned())
}

/// What the loader's cache says for this root. Only the root and its own `ldconfig` decide that.
fn find_libraries(bwrap: &Path, root: &str) -> Result<Vec<u8>> {
    let mut command = Command::new(bwrap);
    command
        .args(["--unshare-all", "--die-with-parent", "--clearenv"])
        .args(["--setenv", "PATH", "/usr/bin"])
        .args(["--ro-bind", "/nix/store", "/nix/store"])
        .args(["--ro-bind", &format!("{root}/usr"), "/usr"])
        .args(["--symlink", "usr/lib64", "/lib64"])
        .args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"])
        .args(["bash", "-c"])
        .arg("ldconfig -C /tmp/cache -f /dev/null /usr/lib64 && cat /tmp/cache")
        .stdin(Stdio::null());
    let done = command
        .output()
        .with_context(|| format!("can't start {}", bwrap.display()))?;
    ensure!(
        done.status.success(),
        "`ldconfig` failed: {}",
        String::from_utf8_lossy(&done.stderr).trim()
    );
    Ok(done.stdout)
}

/// What is in this file, which one process makes if it isn't there, while the others wait. It is there whole or not at all,
/// and never replaced, as `bwrap` can't bind a file that something is replacing.
fn published(path: &Path, make: impl FnOnce() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    if !path.exists() {
        let folder = path.parent().context("it is in no folder")?;
        fs::create_dir_all(folder)?;
        // `rattle/sandbox.sh` takes the same lock.
        let mut lock = path.as_os_str().to_owned();
        lock.push(".lock");
        let lock = File::create(lock)?;
        lock.lock()?;
        if !path.exists() {
            let mut new = NamedTempFile::new_in(folder)?;
            new.write_all(&make()?)?;
            // A checkout from before the lock may be first.
            unless(ErrorKind::AlreadyExists, fs::hard_link(new.path(), path))?;
        }
    }
    fs::read(path).with_context(|| format!("can't read {}", path.display()))
}

/// The user and group that a step has, as this process does.
#[cfg(unix)]
fn user() -> Result<(u32, u32)> {
    use rustix::process::{getegid, geteuid};
    Ok((geteuid().as_raw(), getegid().as_raw()))
}

#[cfg(not(unix))]
fn user() -> Result<(u32, u32)> {
    anyhow::bail!("Rattle runs only on Linux")
}

fn receive(stdout: &mut impl Read, step: &Step, store: &Store) -> Result<Done> {
    let mut stdout = BufReader::with_capacity(1 << 20, stdout);
    let mut frames = Frames::new(&step.outputs, step.kept.as_deref());
    let (mut outputs, mut kept) = (Outputs::new(), None);
    loop {
        let mut header = String::new();
        stdout
            .by_ref()
            .take(LONGEST_HEADER)
            .read_line(&mut header)?;
        let header = header
            .strip_suffix('\n')
            .context("the sandbox stopped before its end")?;
        match frames.header(header)? {
            Next::File { path, size } => {
                let mut file = store.temporary()?;
                let mut hashing = Hashing::new(&mut file);
                let copied = copy(&mut stdout.by_ref().take(size), &mut hashing)?;
                ensure!(copied == size, "the sandbox stopped inside {path}");
                let digest = hashing.digest();
                if step.kept.as_ref() == Some(&path) {
                    kept = Some(file);
                } else {
                    store.add(digest, file)?;
                    outputs.insert(path, digest);
                }
            }
            Next::End(status) => {
                ensure!(
                    stdout.fill_buf()?.is_empty(),
                    "the sandbox sent more after its end"
                );
                return Ok(Done {
                    status,
                    outputs,
                    text: String::new(),
                    kept,
                });
            }
            _ => {}
        }
    }
}
