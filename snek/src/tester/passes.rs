//! What passed before, by the hash of all that it depends on. A pass is a file in ~/.cache/snek/tests, which all checkouts of a host
//! share.

use super::checkout::{Checkout, Written};
use super::environment::{Environment, which};
use super::process::Processes;
use anyhow::{Context, Result};
use snek::Digest;
use snek::testing::key;
use snek::testing::targets::{Target, Tool};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The text of all that builds, runs, judges and makes these keys, as it is in this program. So an edit there makes every host test
/// all crates again, and no pass outlives a key that lacked something. The targets aren't here, whose settings are in the keys.
pub const DECIDING: [(&str, &str); 11] = [
    (
        "../../snek-manifest/src/digest.rs",
        include_str!("../../../snek-manifest/src/digest.rs"),
    ),
    ("testing.rs", include_str!("../testing.rs")),
    ("testing/cargo.rs", include_str!("../testing/cargo.rs")),
    ("testing/verdict.rs", include_str!("../testing/verdict.rs")),
    (
        "testing/workspace.rs",
        include_str!("../testing/workspace.rs"),
    ),
    ("tester/attempt.rs", include_str!("attempt.rs")),
    ("tester/checkout.rs", include_str!("checkout.rs")),
    ("tester/miri.rs", include_str!("miri.rs")),
    ("tester/passes.rs", include_str!("passes.rs")),
    ("tester/deciding.rs", include_str!("deciding.rs")),
    ("tester/environment.rs", include_str!("environment.rs")),
];

const UNUSED_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const FORGET_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const FORGET_STAMP: &str = ".forget-stamp";

/// The tools that build and run the tests.
const TOOLS: [&str; 5] = ["rustc", "cc", "ld", "wasmtime", "qemu-x86_64"];

pub struct Passes {
    folder: PathBuf,
    is_off: bool,
    /// The hash of the tools, and each setting that Cargo and rustc read from the environment and outside the repository.
    host: Digest,
    /// The resolved C compiler, which the Darwin ASan target uses as its linker without making it global to every target.
    clang: Vec<u8>,
    /// Miri's version and what else says how it runs the tests, where a target needs it.
    miri: Vec<Vec<u8>>,
    profiles: std::collections::BTreeMap<String, Vec<u8>>,
}

impl Passes {
    pub fn new(
        folder: PathBuf,
        is_off: bool,
        checkout: &Checkout,
        processes: &Processes,
        rustc: &str,
        miri: Vec<Vec<u8>>,
    ) -> Result<Self> {
        let environment = &processes.environment;
        let fingerprint = |name: &str| -> Result<Vec<u8>> {
            let Some(path) = which(environment, name) else {
                return Ok(Vec::new());
            };
            let digest = crate::hash(&path)?;
            // A wrapper can also select its tool relative to its own path.
            let path = fs::canonicalize(path)?;
            Ok(
                Digest::of_parts([path.as_os_str().as_encoded_bytes(), digest.as_bytes()])
                    .as_bytes()
                    .to_vec(),
            )
        };
        let clang = fingerprint("clang")?;
        let tools = TOOLS
            .into_iter()
            .map(fingerprint)
            .collect::<Result<Vec<_>>>()?;
        let home = match environment.get(OsStr::new("CARGO_HOME")) {
            Some(it) if !it.is_empty() => PathBuf::from(it),
            _ => std::env::home_dir()
                .context("no home folder")?
                .join(".cargo"),
        };
        let mut configs = Vec::new();
        for it in cargo_configs(&home, &checkout.root) {
            configs.push(fs::read(it)?);
        }
        let cargo = fs::read_to_string(checkout.root.join("Cargo.toml"))?;
        let profiles = package_profiles(&cargo)?;
        let host = key(&[
            [std::env::consts::ARCH, rustc]
                .map(|it| it.as_bytes().to_vec())
                .into(),
            tools,
            settings(environment, &checkout.root),
            configs,
            [manifest(&cargo)?].into(),
            DECIDING.map(|it| it.1.as_bytes().to_vec()).into(),
        ]);
        Ok(Passes {
            folder,
            is_off,
            host,
            clang,
            miri,
            profiles,
        })
    }

    /// How a target builds and runs a crate, besides what each key has.
    pub fn of_target(&self, target: &Target) -> Vec<Vec<u8>> {
        let mut parts = vec![target.settings().into_bytes()];
        if target.tool == Tool::Miri {
            parts.extend(self.miri.iter().cloned());
        }
        if target.name == "asan" && target.environment.get("CC").is_some_and(|it| it == "clang") {
            parts.push(self.clang.clone());
        }
        parts
    }

    /// The key for a crate, with the Rust of each generated one below it.
    pub fn of_crate(
        &self,
        checkout: &Checkout,
        name: &str,
        written: &Written,
        how: &[Vec<u8>],
        what: &[&str],
    ) -> Result<Digest> {
        let closure = checkout.workspace.closure(name)?;
        let mut files = Vec::new();
        for file in checkout.workspace.inputs(name)? {
            files.push(checkout.hash(&file)?.as_bytes().to_vec());
            files.push(file.into_bytes());
        }
        let mut rust = Vec::new();
        for it in &closure.own {
            if checkout.workspace.is_generated(it) {
                let digest = written.digests.get(it);
                let digest = digest.with_context(|| format!("no Rust was written for {it}"))?;
                rust.push(digest.as_bytes().to_vec());
                rust.push(it.clone().into_bytes());
            }
        }
        let what = [name].into_iter().chain(what.iter().copied());
        let other_names: Vec<_> = closure
            .others
            .iter()
            .map(|it| {
                checkout
                    .workspace
                    .dependency_name(it)
                    .with_context(|| format!("Cargo metadata has no package for dependency `{it}`"))
            })
            .collect::<Result<_>>()?;
        let profiles = self.profile_parts(
            closure.own.iter().map(String::as_str),
            other_names.iter().copied(),
        );
        let others = closure.others.into_iter();
        Ok(self.key(&[
            what.map(|it| it.as_bytes().to_vec()).collect(),
            profiles,
            how.to_vec(),
            others.map(String::into_bytes).collect(),
            files,
            rust,
        ]))
    }

    /// The key for the runtime's own tests.
    pub fn of_runtime(&self, checkout: &Checkout, how: &[Vec<u8>]) -> Result<Digest> {
        let mut files = Vec::new();
        for file in checkout.runtime() {
            files.push(checkout.hash(file)?.as_bytes().to_vec());
            files.push(file.as_bytes().to_vec());
        }
        let profiles = self.profile_parts(["mir2rs-rt"].into_iter(), [].into_iter());
        Ok(self.key(&[
            [b"the runtime".to_vec()].into(),
            profiles,
            how.to_vec(),
            files,
        ]))
    }

    fn profile_parts<'a>(
        &self,
        own: impl Iterator<Item = &'a str>,
        others: impl Iterator<Item = &'a str>,
    ) -> Vec<Vec<u8>> {
        let mut packages: std::collections::BTreeSet<_> = own.collect();
        packages.extend(others);
        self.profiles
            .iter()
            .filter(|(name, _)| {
                *name == "*"
                    || name.contains("://")
                    || packages.contains(name.as_str())
                    || packages.iter().any(|package| {
                        name.strip_prefix(package)
                            .is_some_and(|rest| rest.starts_with('@') || rest.starts_with(' '))
                    })
            })
            .map(|(name, settings)| [name.as_bytes(), b"\0", settings.as_slice()].concat())
            .collect()
    }

    fn key(&self, lists: &[Vec<Vec<u8>>]) -> Digest {
        key(&[
            [self.host.as_bytes().to_vec()].into(),
            [key(lists).as_bytes().to_vec()].into(),
        ])
    }

    fn path(&self, key: Digest) -> PathBuf {
        self.folder.join(key.to_string())
    }

    /// Whether this passed, which keeps the pass for another month.
    pub fn has(&self, key: Digest) -> bool {
        let path = self.path(key);
        if self.is_off {
            return false;
        }
        let Ok(_lock) = self.lock_shared_existing() else {
            return false;
        };
        if let Ok(it) = fs::File::options().append(true).open(path) {
            let _ = it.set_modified(SystemTime::now());
            return true;
        }
        false
    }

    pub fn record(&self, key: Digest, what: &str) -> Result<()> {
        if self.is_off {
            return Ok(());
        }
        // `repo::write` publishes via temp file + atomic rename, so concurrent recorders
        // need only a shared lock to stay ordered against `forget()`'s exclusive cleanup.
        let _lock = self.lock_shared()?;
        crate::repo::write(&self.path(key), format!("{what}\n").as_bytes())
    }

    fn lock_shared_existing(&self) -> std::io::Result<crate::store::Held> {
        crate::store::Held::shared(fs::File::open(&self.folder)?)
    }

    fn lock_shared(&self) -> Result<crate::store::Held> {
        let file = match fs::File::open(&self.folder) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(&self.folder)?;
                fs::File::open(&self.folder)?
            }
            Err(error) => return Err(error.into()),
        };
        Ok(crate::store::Held::shared(file)?)
    }

    fn lock(&self) -> Result<crate::store::Held> {
        fs::create_dir_all(&self.folder)?;
        Ok(crate::store::Held::lock(fs::File::open(&self.folder)?)?)
    }

    /// Removes what nobody asked for in a month, at most once a day.
    pub fn forget(&self) {
        let Ok(_lock) = self.lock() else {
            return;
        };
        let stamp = self.folder.join(FORGET_STAMP);
        let recent = fs::metadata(&stamp)
            .and_then(|it| it.modified())
            .ok()
            .and_then(|it| it.elapsed().ok())
            .is_some_and(|it| it < FORGET_EVERY);
        if recent || fs::write(&stamp, []).is_err() {
            return;
        }
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            if entry.file_name() == FORGET_STAMP {
                continue;
            }
            let used = entry.metadata().and_then(|it| it.modified());
            let age = used.ok().and_then(|it| it.elapsed().ok());
            if age.is_some_and(|it| it > UNUSED_FOR) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// The variables that Cargo, rustc and the tools read, without those that only say where or how fast. Nix's dev shell has the
/// checkout's own path in some, and every checkout shares these passes.
pub fn settings(environment: &Environment, root: &Path) -> Vec<Vec<u8>> {
    let read = [
        "RUST",
        "MIRI",
        "NEXTEST",
        "CARGO_ENCODED_",
        "CARGO_PROFILE_",
        "CARGO_BUILD_",
        "CARGO_TARGET_",
        "CARGO_UNSTABLE_",
        "CC",
        "CFLAGS",
        "LDFLAGS",
        "NIX_CFLAGS",
        "NIX_LDFLAGS",
        "ASAN_OPTIONS",
        "TSAN_OPTIONS",
        "LSAN_OPTIONS",
        "LOOM_",
        "QEMU_",
        "WASMTIME_",
        "LD_LIBRARY_PATH",
        "DYLD_",
    ];
    let ignored = [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_JOBS",
        "NEXTEST_TEST_THREADS",
        "RUST_BACKTRACE",
    ];
    let mut found = Vec::new();
    for (name, value) in environment {
        let name = name.to_string_lossy();
        if read.iter().any(|it| name.starts_with(it)) && !ignored.contains(&&*name) {
            let value = value.to_string_lossy();
            let value = value.replace(&*root.to_string_lossy(), ".");
            found.push(format!("{name}={value}").into_bytes());
        }
    }
    found
}

/// The files of settings that Cargo reads for a checkout: those of its home, and those above the checkout. Below the home
/// directory one is both, and Cargo reads it once too. So the same files give the same keys wherever a checkout is.
pub fn cargo_configs(home: &Path, checkout: &Path) -> Vec<PathBuf> {
    let above = checkout.ancestors().map(|it| it.join(".cargo"));
    let mut found = Vec::new();
    for folder in [home.to_owned()].into_iter().chain(above) {
        // Cargo still reads the first of these, which is older.
        for name in ["config", "config.toml"] {
            let Ok(file) = fs::canonicalize(folder.join(name)) else {
                continue;
            };
            if file.is_file() && !found.contains(&file) {
                found.push(file);
            }
        }
    }
    found
}

/// The root's manifest without its lists of what is a member, what isn't, and of dependencies. A new member changes none of the
/// others, and Cargo's own answers say what it resolved. Each list is optional.
fn manifest(text: &str) -> Result<Vec<u8>> {
    let mut found: toml::Table = toml::from_str(text)?;
    let workspace = found.get_mut("workspace").and_then(|it| it.as_table_mut());
    let workspace = workspace.context("the root's Cargo.toml has no workspace")?;
    for list in ["members", "exclude", "dependencies"] {
        workspace.remove(list);
    }
    if let Some(profiles) = found.get_mut("profile").and_then(toml::Value::as_table_mut) {
        for (_, profile) in profiles.iter_mut() {
            if let Some(table) = profile.as_table_mut() {
                table.remove("package");
            }
        }
        profiles.retain(|_, profile| profile.as_table().is_some_and(|it| !it.is_empty()));
    }
    if found
        .get("profile")
        .and_then(toml::Value::as_table)
        .is_some_and(|it| it.is_empty())
    {
        found.remove("profile");
    }
    Ok(serde_json::to_vec(&found)?)
}

fn package_profiles(text: &str) -> Result<std::collections::BTreeMap<String, Vec<u8>>> {
    let found: toml::Table = toml::from_str(text)?;
    let mut packages: std::collections::BTreeMap<String, toml::Table> =
        std::collections::BTreeMap::new();
    let Some(profiles) = found.get("profile").and_then(toml::Value::as_table) else {
        return Ok(packages
            .into_iter()
            .map(|(name, table)| (name, serde_json::to_vec(&table).unwrap_or_default()))
            .collect());
    };
    for (profile, value) in profiles {
        let Some(entries) = value.get("package").and_then(toml::Value::as_table) else {
            continue;
        };
        for (name, settings) in entries {
            packages
                .entry(name.clone())
                .or_default()
                .insert(profile.clone(), settings.clone());
        }
    }
    packages
        .into_iter()
        .map(|(name, table)| Ok((name, serde_json::to_vec(&table)?)))
        .collect()
}
