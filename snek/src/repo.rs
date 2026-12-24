//! This checkout: its crates, its pins, and what a run leaves in it.

use anyhow::{Context, Result, bail, ensure};
use snek::Digest;
use snek::answers::Wanted;
use snek::explain::Record;
use snek::ledger::Target;
use snek::manifest::Manifest;
use snek::plan::{Crate, Logic, Tools};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::NamedTempFile;

use crate::store::Store;

#[cfg(test)]
mod test;

pub struct Repo {
    pub root: PathBuf,
}

/// The Rattle that all is proved with, from `rattle/pin.sh`.
pub struct Pins {
    pub commit: String,
    pub compiler: Digest,
    pub stdlib_hash: String,
    pub stdlib: PathBuf,
    pub checkout: PathBuf,
}

/// The folders of a crate that Rattle sees.
const PARTS: [&str; 4] = ["src", "specs", "lemmas", "proofs"];

/// What a command prints, or an error with what it says.
fn output(command: &mut Command) -> Result<String> {
    let done = command
        .output()
        .with_context(|| format!("can't start {command:?}"))?;
    if !done.status.success() {
        bail!(
            "{command:?} failed: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        );
    }
    Ok(String::from_utf8(done.stdout)?)
}

impl Repo {
    /// The checkout that `cargo run` is from, or that this folder is in.
    pub fn find() -> Result<Self> {
        let start = match std::env::var_os("CARGO_MANIFEST_DIR") {
            Some(it) => PathBuf::from(it),
            None => std::env::current_dir()?,
        };
        let root = start
            .ancestors()
            .find(|it| it.join("rattle/pin.sh").exists());
        let root =
            root.with_context(|| format!("{} is in no checkout of rattle2", start.display()))?;
        Ok(Repo {
            root: fs::canonicalize(root)?,
        })
    }

    pub fn pins(&self) -> Result<Pins> {
        let script = "source rattle/pin.sh; printf '%s\\n' \"$RATTLE_COMMIT\" \"$RATTLE_SHA256\" \"$STDLIB_SHA256\" \"$STDLIB\" \"$RATTLE_CACHE/src\"";
        let printed = output(
            Command::new("bash")
                .args(["-euc", script])
                .current_dir(&self.root),
        )?;
        let lines: Vec<_> = printed.lines().collect();
        let [commit, compiler, stdlib_hash, stdlib, checkout] = lines[..] else {
            bail!("rattle/pin.sh lacks a pin");
        };
        Ok(Pins {
            commit: commit.to_owned(),
            compiler: compiler.parse()?,
            stdlib_hash: stdlib_hash.to_owned(),
            stdlib: stdlib.into(),
            checkout: checkout.into(),
        })
    }

    /// The crates of each program. Only this reads `rattle/crates.sh`, which `snek.toml` is to replace.
    pub fn manifest(&self) -> Result<Manifest> {
        let list = |program: Option<&str>| {
            let printed = output(
                Command::new("rattle/crates.sh")
                    .args(program)
                    .current_dir(&self.root),
            )?;
            Ok::<_, anyhow::Error>(printed.lines().map(str::to_owned).collect::<Vec<_>>())
        };
        let programs = list(None)?.into_iter();
        let listed = programs.map(|it| Ok((it.clone(), list(Some(&it))?)));
        Ok(Manifest::new(listed.collect::<Result<_>>()?)?)
    }

    /// Reads a crate once, so that an edit during the run changes nothing.
    pub fn read(&self, folder: &Path, store: &Store) -> Result<Crate> {
        let shown = folder.strip_prefix(&self.root).unwrap_or(folder);
        let shown = shown
            .to_str()
            .with_context(|| format!("{} isn't UTF-8", folder.display()))?;
        let mut files = BTreeMap::new();
        ensure!(folder.is_dir(), "{shown} is no folder");
        for part in PARTS {
            if fs::symlink_metadata(folder.join(part)).is_ok() {
                read_into(folder, part, store, &mut files)?;
            }
        }
        let mut is_foreign = false;
        for (path, digest) in &files {
            if path.starts_with("src/") {
                is_foreign |= declares_foreign(&fs::read(store.file(*digest)?)?);
            }
        }
        Ok(Crate {
            folder: shown.to_owned(),
            files,
            is_foreign,
        })
    }

    /// The files of `rattle/print.sh`, and of what it uses.
    pub fn printing(&self, store: &Store) -> Result<BTreeMap<String, Digest>> {
        let ours = self.root.join("rattle");
        let mut files = BTreeMap::new();
        for file in ["print.sh", "pin.sh", "steps.py"] {
            files.insert(
                file.to_owned(),
                store.add_bytes(&fs::read(ours.join(file))?)?,
            );
        }
        read_into(&ours, "mirtext", store, &mut files)?;
        Ok(files
            .into_iter()
            .map(|it| (format!("/ours/{}", it.0), it.1))
            .collect())
    }

    /// What `mir2rs` translates of a program, and what the interpreter runs.
    pub fn wanted(&self, program: &str) -> Result<Wanted> {
        let path = self
            .root
            .join("generated")
            .join(program)
            .join("mir2rs.toml");
        let text =
            fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
        let config: toml::Table = text.parse()?;
        let list = |name: &str| -> Result<Vec<String>> {
            let Some(value) = config.get(name) else {
                return Ok(Vec::new());
            };
            let list = value
                .as_array()
                .and_then(|it| it.iter().map(|it| it.as_str().map(str::to_owned)).collect());
            list.with_context(|| format!("`{name}` of {} is no list of names", path.display()))
        };
        Ok(Wanted {
            shown: list("shown")?,
            exports: list("exports")?,
            interpreted: list("interpreted")?,
        })
    }

    /// The inputs for the interpreter, which a script of ours prints.
    pub fn cases(&self, folder: &str) -> Result<String> {
        let own = self.root.join(folder).join("cases.py");
        let script = if own.exists() {
            own
        } else {
            self.root.join("rattle/cases.py")
        };
        output(
            Command::new("python3")
                .arg("-I")
                .arg(script)
                .current_dir(&self.root),
        )
    }

    /// The hashes of all that a program's MIR and answers come from, which `just ci` compares.
    pub fn sources(&self, program: &str) -> Result<String> {
        output(
            Command::new("rattle/sources.sh")
                .arg(program)
                .current_dir(&self.root),
        )
    }

    fn state(&self) -> PathBuf {
        self.root.join(".tmp/snek")
    }

    fn record_path(&self, folder: &str, target: Target) -> PathBuf {
        self.state()
            .join(target.as_str())
            .join(format!("{}.json", folder.replace('/', "+")))
    }

    /// The last run here of a crate for this target.
    pub fn record(&self, folder: &str, target: Target) -> Result<Option<Record>> {
        let path = self.record_path(folder, target);
        match fs::read(&path) {
            Ok(it) => {
                let record = serde_json::from_slice(&it);
                Ok(Some(record.with_context(|| {
                    format!("{} isn't what snek wrote; delete it", path.display())
                })?))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| format!("can't read {}", path.display())),
        }
    }

    /// Whether it is a crate of ours, which someone may ask about again, and not a copy with a planted bug.
    pub fn is_ours(folder: &str) -> bool {
        folder.starts_with("rattle/")
    }

    /// Replaces that, for a crate of ours.
    pub fn set_record(&self, folder: &str, target: Target, record: &Record) -> Result<()> {
        if !Self::is_ours(folder) {
            return Ok(());
        }
        write(
            &self.record_path(folder, target),
            &serde_json::to_vec(record)?,
        )
    }

    /// Where AnTT's cache for the trials of a crate stays. With another compiler or logic, it is another file.
    pub fn trial_cache(&self, folder: &str, toolchain: Digest) -> PathBuf {
        let name = Digest::of_parts([folder.as_bytes(), toolchain.as_bytes()]);
        self.state().join("trial-cache").join(format!("{name}.tar"))
    }

    /// Where the words of a step that failed go.
    pub fn log(&self, step: &str) -> PathBuf {
        self.state().join("log").join(format!("{step}.txt"))
    }
}

/// Writes a file whole or not at all. A link in its place, which a sandbox may have left there, isn't followed.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    place(path, |file| Ok(std::io::Write::write_all(file, bytes)?))
}

/// The same for what this function writes.
pub fn place(path: &Path, fill: impl FnOnce(&mut NamedTempFile) -> Result<()>) -> Result<()> {
    let folder = path.parent().context("a file has a folder")?;
    let failed = || format!("can't write {}", path.display());
    fs::create_dir_all(folder).with_context(failed)?;
    let mut file = NamedTempFile::new_in(folder).with_context(failed)?;
    fill(&mut file).with_context(failed)?;
    file.persist(path).with_context(failed)?;
    Ok(())
}

/// Whether a source has an `extern` that isn't clearly Rattle's own. It may be in a comment, and then the crate only seems to
/// rest on more than it does.
pub fn declares_foreign(source: &[u8]) -> bool {
    let source = String::from_utf8_lossy(source);
    source.split("extern").skip(1).any(|after| {
        !after.starts_with(|it: char| it.is_alphanumeric() || it == '_')
            && !after.trim_start().starts_with("\"Rattle\"")
    })
}

/// The names of the logic's libraries, which the bundle lists in order.
pub fn logic(pins: &Pins) -> Result<Logic> {
    let names = |file: &str| {
        let path = pins.stdlib.join(file);
        let text =
            fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?;
        let names = text
            .lines()
            .map(|it| it.split_whitespace().next().map(str::to_owned));
        names
            .collect::<Option<Vec<_>>>()
            .with_context(|| format!("{} has an empty line", path.display()))
    };
    Ok(Logic {
        crates: names("logic.hashes")?,
        linux: names("linux_logic.hashes")?,
    })
}

/// The files of Rattle's own that run a crate's tests.
pub fn harness(pins: &Pins, store: &Store) -> Result<BTreeMap<String, Digest>> {
    let files = [
        ("src/main.rt", "harness/plain.rt"),
        ("src/protocol.rt", "harness/protocol.rt"),
        ("run_tests.sh", "run_tests.sh"),
    ];
    let read = |(name, file): (&str, &str)| {
        let path = pins.checkout.join("rattle/bazel").join(file);
        let bytes = fs::read(&path).with_context(|| format!("can't read {}", path.display()))?;
        Ok((name.to_owned(), store.add_bytes(&bytes)?))
    };
    files.into_iter().map(read).collect()
}

/// All that a plan may need besides the crates.
pub fn tools(repo: &Repo, pins: &Pins, store: &Store) -> Result<Tools> {
    Ok(Tools {
        harness: harness(pins, store)?,
        printing: repo.printing(store)?,
    })
}

fn read_into(
    root: &Path,
    path: &str,
    store: &Store,
    files: &mut BTreeMap<String, Digest>,
) -> Result<()> {
    let whole = root.join(path);
    let failed = || format!("can't read {}", whole.display());
    let kind = fs::symlink_metadata(&whole)
        .with_context(failed)?
        .file_type();
    if kind.is_dir() {
        for entry in fs::read_dir(&whole).with_context(failed)? {
            let name = entry?.file_name();
            let name = name
                .to_str()
                .with_context(|| format!("a name in {} isn't UTF-8", whole.display()))?;
            // Python's own, which no step reads.
            if OsStr::new(name) != "__pycache__" {
                read_into(root, &format!("{path}/{name}"), store, files)?;
            }
        }
    } else if kind.is_file() {
        files.insert(
            path.to_owned(),
            store.add_bytes(&fs::read(&whole).with_context(failed)?)?,
        );
    } else {
        // A link could name anything on this host, and Rattle's code would see it.
        bail!("{} is no file or folder", whole.display());
    }
    Ok(())
}
