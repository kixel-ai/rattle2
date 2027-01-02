//! Everything that can affect a `__step` worker, other than the operation-specific
//! inputs in the plan. Keep the list and the import check together.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;
use std::{fs, io};

pub const PRINT: &[&str] = &["snek/src/sandbox/print.rs"];
pub const INTERPRET: &[&str] = &["snek/src/sandbox/interpret.rs"];
pub const LINES: &[&str] = &["snek/src/lines.rs", "snek/src/sandbox/marks.rs"];

pub const SOURCES: &[&str] = &[
    "snek/src/sandbox.rs",
    "snek/src/sandbox/worker.rs",
    "snek/src/sandbox/stage.rs",
    "snek/src/sandbox/execute.rs",
    "snek/src/sandbox/process.rs",
    "snek/src/sandbox/run.rs",
    "snek/src/sandbox/tool.rs",
    "snek/src/files.rs",
    "snek/src/image.rs",
    "snek/src/cores.rs",
    "snek/src/unix.rs",
    "snek-manifest/src/digest.rs",
    "rattle-ir/src/stdlib.rs",
    "rattle-ir/src/hash.rs",
    "rattle/snek_runner/process.c",
    "rust-toolchain.toml",
    "snek/build.rs",
    "snek/build/worker.rs",
];

pub const PACKAGES: &[&str] = &[
    "anyhow",
    "libc",
    "rattle-ir",
    "serde",
    "sha2",
    "signal-hook",
    "snek-manifest",
    "tar",
    "tempfile",
    "zstd",
];

#[derive(Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    source: Option<String>,
    checksum: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

impl Lock {
    // Cargo omits version and source only when the shorter spelling is unique.
    fn resolve(&self, id: &str) -> io::Result<&Package> {
        let mut matches = self.package.iter().filter(|p| {
            let full = format!("{} {}", p.name, p.version);
            id == p.name
                || id == full
                || p.source
                    .as_ref()
                    .is_some_and(|s| id == format!("{full} ({s})"))
        });
        let Some(package) = matches.next().filter(|_| matches.next().is_none()) else {
            return Err(io::Error::other(format!(
                "missing or ambiguous worker package {id} in Cargo.lock"
            )));
        };
        Ok(package)
    }
}

/// Follow the worker's resolved edges, including transitive registry dependencies.
/// Workspace code is covered file by file above, without pulling in its other modules
/// and dev-dependencies.
fn packages(text: &str) -> io::Result<BTreeSet<String>> {
    let lock: Lock = toml::from_str(text).map_err(io::Error::other)?;
    let root = lock.resolve("snek")?;
    let mut queue = Vec::new();
    for name in PACKAGES {
        let mut matches = root
            .dependencies
            .iter()
            .filter(|id| id.split_whitespace().next() == Some(name));
        let Some(id) = matches.next().filter(|_| matches.next().is_none()) else {
            return Err(io::Error::other(format!(
                "missing or ambiguous worker dependency {name}"
            )));
        };
        queue.push(id);
    }
    let mut seen = BTreeSet::new();
    while let Some(id) = queue.pop() {
        let p = lock.resolve(id)?;
        let source = p.source.as_deref().unwrap_or_default();
        let checksum = p.checksum.as_deref().unwrap_or_default();
        if !seen.insert(format!("{} {} {source} {checksum}", p.name, p.version)) {
            continue;
        }
        match (p.name.as_str(), &p.source) {
            ("rattle-ir" | "snek-manifest", None) => (),
            (_, Some(_)) if !checksum.is_empty() => queue.extend(&p.dependencies),
            _ => {
                return Err(io::Error::other(format!(
                    "uncovered worker dependency {id}"
                )));
            }
        }
    }
    Ok(seen)
}

pub fn digest(root: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut part = |bytes: &[u8]| {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    };
    for path in SOURCES {
        part(path.as_bytes());
        part(&fs::read(root.join(path))?);
    }
    for package in packages(&fs::read_to_string(root.join("Cargo.lock"))?)? {
        part(package.as_bytes());
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
