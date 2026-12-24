//! Runs a step in a sandbox that has its inputs, can't write to them, and gives its outputs back through a pipe.

use crate::cores::Cores;
use crate::repo::Pins;
use crate::store::{Hashing, Store, copy};
use anyhow::{Context, Result, ensure};
use snek::Digest;
use snek::frame::{Frames, Next};
use snek::plan::{Kind, Step};
use snek::session::{Outputs, Resolved};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use tempfile::NamedTempFile;

const SCRIPT: &str = include_str!("step.sh");
/// Far more than any header takes.
const LONGEST_HEADER: u64 = 1 << 16;

pub struct Sandbox {
    script: PathBuf,
    digest: Digest,
    stdlib: PathBuf,
    checkout: PathBuf,
    /// Where the `/usr` of each is, in Nix's store.
    root: String,
    /// What the steps that run the interpreter share.
    cores: Cores,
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

impl Sandbox {
    pub fn new(repo: &Path, pins: &Pins, store: &Store) -> Result<Self> {
        let read = |file: &str| {
            let path = repo.join(file);
            std::fs::read(&path).with_context(|| format!("can't read {}", path.display()))
        };
        let script = repo.join("rattle/sandbox.sh");
        let policy = read("rattle/sandbox.sh")?;
        // Nix takes a while to say where it is, and says the same for the same files.
        let flake = Digest::of_parts([&*policy, &read("flake.nix")?, &read("flake.lock")?]);
        let known = store.root(flake).filter(|it| Path::new(it).exists());
        let root = match known {
            Some(it) => it,
            None => {
                let done = Command::new("bash").arg(&script).arg("--root").output()?;
                ensure!(
                    done.status.success(),
                    "the sandbox has no root: {}",
                    String::from_utf8_lossy(&done.stderr)
                );
                let root = String::from_utf8(done.stdout)?.trim().to_owned();
                store.set_root(flake, &root)?;
                root
            }
        };
        Ok(Sandbox {
            digest: Digest::of_parts([SCRIPT.as_bytes(), &policy, root.as_bytes()]),
            script,
            stdlib: pins.stdlib.clone(),
            checkout: pins.checkout.clone(),
            root,
            cores: Cores::new(thread::available_parallelism()?.get())?,
        })
    }

    /// What decides how a step runs, besides the step.
    pub fn digest(&self) -> Digest {
        self.digest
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
            self.cores.bash()?
        } else {
            let mut command = Command::new("bash");
            command.stdin(Stdio::null());
            command
        };
        command.arg(&self.script).args(["--sealed", &self.root]);
        let mut bind = |from: &Path, to: &str| {
            command.arg("--ro-bind").arg(from).arg(to);
        };
        bind(&self.stdlib, "/stdlib");
        if step.has_checkout {
            bind(&self.checkout, "/rattle");
        }
        for (path, digest) in &resolved.inputs {
            bind(&store.file(*digest)?, path);
        }
        if let Some(kept) = kept {
            bind(kept, "/kept.tar");
        }
        command.args(["bash", "-c", SCRIPT, "snek"]);
        command.arg(step.kept.as_deref().unwrap_or_default());
        command
            .arg(step.outputs.len().to_string())
            .args(&step.outputs)
            .args(&step.command);

        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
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
