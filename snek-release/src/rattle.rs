//! Input-side release checks for crates whose public Rust is made from Rattle MIR.
//!
//! Rattle proves the MIR. This module only tests the recorded interface and the package plumbing
//! used by release tooling. It deliberately refuses a stale or unverifiable package instead of
//! falling back to the Rust-side checker.

use anyhow::{Context, Result, bail, ensure};
use rattle_ir::pkg::{self, Package};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use snek_semver::{self, Finding as InterfaceFinding, Lists};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use tempfile::NamedTempFile;

use crate::api::{Finding, Source};
use crate::git;
use crate::workspace::{Crate, Workspace};

/// One crate's Rattle-side result.
#[derive(Default)]
pub struct Report {
    pub breaks: Vec<Finding>,
    pub additions: Vec<Finding>,
    pub notes: Vec<String>,
    /// Whether a current Rattle package was compared with a release baseline.
    pub checked: bool,
}

struct RattleCrate {
    source: PathBuf,
    lists: Lists,
    stand_ins: BTreeMap<String, String>,
}

/// Check every changed Rattle package in `crates` against its crate tag.
pub fn check(
    workspace: &Workspace,
    crates: &[&Crate],
    published: &BTreeMap<String, Version>,
) -> Result<BTreeMap<String, Report>> {
    let root = git::toplevel(&workspace.root)?;
    let settings = root_manifest(&root)?;
    let mir_url = settings.mir_url;
    let crates_dir = settings.crates_dir;
    let cache = cache_dir()?;
    let mut reports = BTreeMap::new();
    for krate in crates {
        let mut report = Report::default();
        for rattle in discover(&krate.dir)? {
            let package = enclosing_package(&rattle.source)?;
            // A workspace member owns its own Rattle inputs. Do not attribute a nested member's
            // interface to the enclosing package as well.
            if package != krate.dir {
                continue;
            }
            let source = &rattle.source;
            let hash = committed(source, &root, &crates_dir)?;
            let Some(version) = published.get(&krate.name) else {
                report.notes.push(format!(
                    "{}: no published Rattle baseline, so the interface diff is skipped",
                    source.display()
                ));
                continue;
            };
            let tag = format!("{}-v{version}", krate.name);
            let relative = source
                .strip_prefix(&root)
                .with_context(|| format!("{} is outside the repository", source.display()))?;
            let path = format!("{}/mir/rpkg.sha256", relative.display());
            let baseline_hash = match git::bytes(&root, &["show", &format!("{tag}:{path}")]) {
                Ok(bytes) => hash_line(&bytes).with_context(|| format!("reading {tag}:{path}"))?,
                Err(_) => {
                    report.notes.push(format!(
                        "{}: Rattle baseline tag {tag} has no {path}, so the interface diff is skipped",
                        krate.name
                    ));
                    continue;
                }
            };
            let old_manifest = git::bytes(
                &root,
                &["show", &format!("{tag}:{}/snek.toml", relative.display())],
            )
            .ok()
            .and_then(|bytes| {
                std::str::from_utf8(&bytes)
                    .ok()?
                    .parse::<toml::Table>()
                    .ok()
            })
            .unwrap_or_default();
            // The MIR is the same with other Rust in the place of a crate.
            let moved = snek_semver::diff_stand_ins(&stand_ins(&old_manifest), &rattle.stand_ins);
            report
                .breaks
                .extend(moved.breaks.into_iter().map(to_finding));
            // So it is with other constructors.
            let old_lists = lists(&old_manifest);
            if baseline_hash == hash && old_lists == rattle.lists {
                continue;
            }
            let baseline_hash_bytes = git::bytes(&root, &["show", &format!("{tag}:{path}")])?;
            let baseline = match load_hash_file(&baseline_hash_bytes, &cache, mir_url.as_deref())? {
                Baseline::OlderSchema { version } => {
                    report.notes.push(format!(
                        "{}: Rattle baseline uses older unsupported schema {version}",
                        krate.name
                    ));
                    continue;
                }
                Baseline::Loaded(package) => *package,
                Baseline::First(package) => {
                    report.notes.push(format!(
                        "{}: its baseline has schema 1, which says nothing of a #[repr(C)] struct's source order, a TryFrom's error or a Drop by derive_where, so those aren't compared",
                        krate.name
                    ));
                    *package
                }
            };
            let current = load(&hash, &cache, mir_url.as_deref())
                .with_context(|| format!("loading the current MIR package for {}", krate.name))?;
            let diff = snek_semver::diff_with_lists(
                snek_semver::Callers::Rust,
                &baseline,
                &current,
                &old_lists,
                &rattle.lists,
            );
            report.checked = true;
            report
                .breaks
                .extend(diff.breaks.into_iter().map(to_finding));
            report
                .additions
                .extend(diff.additions.into_iter().map(to_finding));
            report.notes.extend(diff.notes);
        }
        if !report.breaks.is_empty() || !report.additions.is_empty() || !report.notes.is_empty() {
            reports.insert(krate.name.clone(), report);
        }
    }
    Ok(reports)
}

/// Materialize Rattle-backed Cargo packages before `cargo package` or `cargo publish`.
///
/// Generated files are deliberately created only when absent. The returned guard removes files
/// it created when it goes out of scope, leaving a caller's checkout clean after a release step.
pub struct Materialized {
    created: Vec<PathBuf>,
}

impl Drop for Materialized {
    fn drop(&mut self) {
        for path in self.created.iter().rev() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

pub fn materialize(workspace: &Workspace, selected: &[&Crate]) -> Result<Materialized> {
    let root = git::toplevel(&workspace.root)?;
    let root_table = root_manifest(&root)?;
    let crates_dir = &root_table.crates_dir;
    let mut guard = Materialized {
        created: Vec::new(),
    };
    for krate in selected {
        for rattle in discover(&krate.dir)? {
            if enclosing_package(&rattle.source)? != krate.dir {
                continue;
            }
            let generated = rattle.source.join("src/generated");
            let absent = !generated.exists();
            if absent {
                guard.created.push(generated.clone());
            }
            let base = root.join(crates_dir);
            let relative = rattle
                .source
                .strip_prefix(&base)
                .or_else(|_| rattle.source.strip_prefix(&root))
                .context("Rattle source is outside the repository")?;
            let program = relative
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/");
            let executable = std::env::var_os("SNEK").unwrap_or_else(|| "snek".into());
            let status = Command::new(executable)
                .args(["rs", "materialize", &program])
                .current_dir(&root)
                .stdout(std::process::Stdio::from(std::io::stderr()))
                .status()
                .with_context(|| format!("materializing Rattle crate {program}"))?;
            ensure!(
                status.success(),
                "snek rs materialize {program} failed: {status}"
            );
        }
    }
    Ok(guard)
}

/// Return the command-line program names represented by the selected Rattle inputs.
pub fn programs(workspace: &Workspace, selected: &[&Crate]) -> Result<Vec<String>> {
    let root = git::toplevel(&workspace.root)?;
    let root_table = root_manifest(&root)?;
    let crates_dir = &root_table.crates_dir;
    let base = root.join(crates_dir);
    let mut programs = Vec::new();
    for krate in selected {
        for rattle in discover(&krate.dir)? {
            if enclosing_package(&rattle.source)? != krate.dir {
                continue;
            }
            let relative = rattle
                .source
                .strip_prefix(&base)
                .or_else(|_| rattle.source.strip_prefix(&root))
                .context("Rattle source is outside the repository")?;
            programs.push(
                relative
                    .to_string_lossy()
                    .replace(std::path::MAIN_SEPARATOR, "/"),
            );
        }
    }
    programs.sort();
    programs.dedup();
    Ok(programs)
}

fn to_finding(finding: InterfaceFinding) -> Finding {
    Finding {
        source: Source::RattleInterface,
        id: None,
        message: finding.reason,
        items: vec![finding.path],
    }
}

enum Baseline {
    Loaded(Box<Package>),
    /// Of schema 1, which only a baseline may have.
    First(Box<Package>),
    OlderSchema {
        version: u32,
    },
}

fn discover(package: &Path) -> Result<Vec<RattleCrate>> {
    let mut manifests = Vec::new();
    if package.join("snek.toml").is_file() {
        manifests.push(package.to_path_buf());
    }
    let mut pending = vec![package.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in
            fs::read_dir(&folder).with_context(|| format!("reading {}", folder.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                if !matches!(entry.file_name().to_str(), Some(".git" | "target" | ".tmp")) {
                    pending.push(path);
                }
            } else if entry.file_name() == "snek.toml" && path.parent() != Some(package) {
                manifests.push(path.parent().unwrap_or(package).to_path_buf());
            }
        }
    }
    manifests.sort();
    manifests.dedup();
    let mut found = Vec::new();
    for source in manifests {
        let text = fs::read_to_string(source.join("snek.toml"))?;
        if snek_manifest::repository(&text)
            .with_context(|| source.display().to_string())?
            .is_some()
        {
            continue;
        }
        let entry: snek_manifest::Entry = toml::from_str(&text)?;
        let Some(rs) = entry.rs else { continue };
        if !source.join("mir/rpkg.sha256").is_file() {
            continue;
        }
        enclosing_package(&source)?;
        let lists = Lists {
            exports: rs.exports,
            zeroed: rs.zeroed,
            ..Lists::default()
        };
        found.push(RattleCrate {
            source,
            lists,
            stand_ins: rs.stand_ins,
        });
    }
    Ok(found)
}

fn enclosing_package(source: &Path) -> Result<PathBuf> {
    source
        .ancestors()
        .find(|it| it.join("Cargo.toml").is_file())
        .map(Path::to_path_buf)
        .with_context(|| format!("{} has [rs] but no enclosing Cargo.toml", source.display()))
}

/// What an older manifest says, whose other keys may since have changed.
fn lists(table: &toml::Table) -> Lists {
    let list = |name: &str| {
        table
            .get("rs")
            .and_then(|rs| rs.get(name))
            .and_then(toml::Value::as_array)
            .map(|all| {
                all.iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    Lists {
        exports: list("exports"),
        zeroed: list("zeroed"),
        ..Lists::default()
    }
}

/// The `[rs.stand-ins]` of a released manifest, which may have the key of before.
fn stand_ins(table: &toml::Table) -> BTreeMap<String, String> {
    let rs = table.get("rs");
    let own = rs.and_then(|rs| rs.get("stand-ins").or_else(|| rs.get("stand_ins")));
    let all = own.and_then(toml::Value::as_table).into_iter().flatten();
    all.filter_map(|(name, it)| Some((name.clone(), it.as_str()?.to_owned())))
        .collect()
}

fn root_manifest(root: &Path) -> Result<snek_manifest::Root> {
    let path = root.join("snek.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(toml::from_str("")?);
        }
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    Ok(toml::from_str(&text)?)
}

fn cache_dir() -> Result<PathBuf> {
    let root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|it| it.join(".cache")))
        .context("neither HOME nor XDG_CACHE_HOME is set")?;
    let path = root.join("snek/mir");
    fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
    Ok(path)
}

fn hash_line(bytes: &[u8]) -> Result<String> {
    let text = std::str::from_utf8(bytes).context("rpkg.sha256 is not UTF-8")?;
    let hash = text
        .lines()
        .find_map(|line| line.split_once("  "))
        .and_then(|(hash, name)| (name == "rpkg.json" && hash.len() == 64).then_some(hash));
    hash.map(str::to_owned)
        .context("rpkg.sha256 has no valid hash of rpkg.json")
}

/// Verify the committed records before using a package. This catches a merge of MIR from one
/// proof with source records from another proof, which would otherwise make the semver result
/// meaningless.
fn committed(source: &Path, repository: &Path, crates_dir: &str) -> Result<String> {
    let mir = source.join("mir");
    let hash_file = fs::read(mir.join("rpkg.sha256"))
        .with_context(|| format!("reading {}/mir/rpkg.sha256", source.display()))?;
    let text = std::str::from_utf8(&hash_file).context("rpkg.sha256 is not UTF-8")?;
    let mut expected = BTreeSet::new();
    for line in text.lines() {
        let (hash, name) = line
            .split_once("  ")
            .with_context(|| format!("invalid hash line {line:?}"))?;
        ensure!(valid_hash(hash), "invalid hash {hash}");
        if name == "rpkg.json" {
            continue;
        }
        let name = safe_relative(name).with_context(|| format!("invalid MIR path {name:?}"))?;
        let path = mir.join(name);
        let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let actual = hex(Sha256::digest(&bytes));
        ensure!(
            actual == hash,
            "{} has hash {actual}, expected {hash}",
            path.display()
        );
        expected.insert(name.to_string_lossy().into_owned());
    }
    let hash = hash_line(&hash_file)?;
    let sources = mir.join("sources.sha256");
    if sources.is_file() {
        let text = fs::read_to_string(&sources)?;
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let (hash, name) = line
                .split_once("  ")
                .with_context(|| format!("invalid sources.sha256 line {line:?}"))?;
            ensure!(valid_hash(hash), "invalid source hash {hash}");
            if name == "snek.toml"
                || name == "SNEK_PRINT_DIGEST"
                || name == "SNEK_INTERPRET_DIGEST"
                || name.contains(':')
                || bundled_source(name, crates_dir)
            {
                continue;
            }
            let name =
                safe_relative(name).with_context(|| format!("invalid source path {name:?}"))?;
            let local = source.join(name);
            let path = if local.is_file() {
                local
            } else {
                repository.join(name)
            };
            let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
            ensure!(
                hex(Sha256::digest(&bytes)) == hash,
                "{} is stale",
                path.display()
            );
        }
    }
    ensure!(
        expected.contains("sources.sha256") || !sources.is_file(),
        "rpkg.sha256 does not hash sources.sha256"
    );
    Ok(hash)
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn bundled_source(name: &str, crates_dir: &str) -> bool {
    let path = Path::new(name);
    let Ok(rest) = path
        .strip_prefix(crates_dir)
        .or_else(|_| path.strip_prefix("rattle"))
    else {
        return false;
    };
    let Some(Component::Normal(folder)) = rest.components().next() else {
        return false;
    };
    matches!(
        folder.to_str().unwrap_or_default(),
        "mirtext"
            | "interpret"
            | "cpython"
            | "cpython_glue"
            | "cpython_raw"
            | "cpython_values"
            | "ffi_free"
            | "ffi_parked"
            | "ffi_runtime"
            | "history"
            | "jni_raw"
            | "napi_raw"
            | "napi_values"
            | "record"
    )
}

fn safe_relative(path: &str) -> Result<&Path> {
    let path = Path::new(path);
    ensure!(
        !path.is_absolute()
            && path
                .components()
                .all(|component| { matches!(component, Component::Normal(_)) }),
        "path must be relative and contain no parent components"
    );
    Ok(path)
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn load(hash: &str, cache: &Path, mir_url: Option<&str>) -> Result<Package> {
    let path = cache.join(format!("{hash}.rpkg.zst"));
    let (packed, fresh) = packed(hash, cache, mir_url)?;
    let json = match unpack(hash, &packed) {
        Ok(json) => json,
        Err(error) => {
            if !fresh {
                let _ = fs::remove_file(&path);
            }
            return Err(error);
        }
    };
    if fresh {
        let temporary = NamedTempFile::new_in(cache)?;
        fs::write(temporary.path(), &packed)?;
        temporary.persist(&path).map_err(|error| error.error)?;
    }
    match load_bytes(&json)? {
        Baseline::Loaded(package) => Ok(*package),
        Baseline::First(_) => bail!("MIR package uses older schema 1"),
        Baseline::OlderSchema { version } => bail!("MIR package uses older schema {version}"),
    }
}

fn load_hash_file(bytes: &[u8], cache: &Path, mir_url: Option<&str>) -> Result<Baseline> {
    let hash = hash_line(bytes)?;
    let path = cache.join(format!("{hash}.rpkg.zst"));
    let (packed, fresh) = packed(&hash, cache, mir_url)?;
    let json = match unpack(&hash, &packed) {
        Ok(json) => json,
        Err(error) => {
            if !fresh {
                let _ = fs::remove_file(&path);
            }
            return Err(error);
        }
    };
    if fresh {
        let temporary = NamedTempFile::new_in(cache)?;
        fs::write(temporary.path(), &packed)?;
        temporary.persist(&path).map_err(|error| error.error)?;
    }
    load_bytes(&json)
}

fn packed(hash: &str, cache: &Path, mir_url: Option<&str>) -> Result<(Vec<u8>, bool)> {
    let path = cache.join(format!("{hash}.rpkg.zst"));
    if path.is_file() {
        return Ok((fs::read(&path)?, false));
    }
    let base = mir_url
        .context("the MIR package is absent and mir-url is not configured")?
        .trim_end_matches('/');
    let url = format!("{base}/{hash}.rpkg.zst");
    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--url",
            &url,
        ])
        .output()
        .with_context(|| format!("fetching {url}"))?;
    ensure!(
        output.status.success(),
        "fetching {url} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok((output.stdout, true))
}

fn unpack(hash: &str, packed: &[u8]) -> Result<Vec<u8>> {
    let mut decoder = zstd::Decoder::new(packed).context("MIR package is not zstd")?;
    let mut json = Vec::new();
    std::io::Read::read_to_end(&mut decoder, &mut json)?;
    ensure!(
        hex(Sha256::digest(&json)) == hash,
        "MIR package {hash} has the wrong SHA-256"
    );
    Ok(json)
}

fn load_bytes(bytes: &[u8]) -> Result<Baseline> {
    #[derive(serde::Deserialize)]
    struct Header {
        schema_version: u32,
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    let version = Header::deserialize(&mut decoder)
        .context("MIR package has no schema_version")?
        .schema_version;
    if version < pkg::SCHEMA_VERSION {
        if version == 1 {
            return Ok(Baseline::First(Box::new(
                snek_semver::read_v1(bytes).map_err(|error| anyhow::anyhow!(error))?,
            )));
        }
        return Ok(Baseline::OlderSchema { version });
    }
    ensure!(
        version == pkg::SCHEMA_VERSION,
        "MIR package schema {version} is newer than {}",
        pkg::SCHEMA_VERSION
    );
    Ok(Baseline::Loaded(Box::new(
        Package::read(bytes).map_err(|error| anyhow::anyhow!(error))?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stand_ins_of_a_release_have_either_key() {
        for key in ["stand-ins", "stand_ins"] {
            let table = format!("[rs]\nexports = []\n[rs.{key}]\ntls = \"ours::tls\"");
            let found = stand_ins(&table.parse().expect("a manifest"));
            assert_eq!(found.get("tls").map(String::as_str), Some("ours::tls"));
        }
        assert!(stand_ins(&toml::Table::new()).is_empty());
    }

    #[test]
    fn committed_accepts_snek_hash_records() {
        let root = tempfile::tempdir().expect("repository");
        let source = root.path().join("rattle/example");
        let mir = source.join("mir");
        fs::create_dir_all(&mir).expect("mir directory");
        fs::create_dir_all(source.join("src")).expect("source directory");
        fs::write(source.join("src/lib.rt"), b"fn example() {}").expect("source");
        let source_hash = hex(Sha256::digest(b"fn example() {}"));
        let settings =
            "3a768db992370cdc19207df3cac4d2fc942b219847dd8460770d78821d28ed4c  snek.toml\n";
        let markers = "77365ba7ac665341881ac6180bfeedd1e44cb0ed3dc700cbc64c51d20044027c  SNEK_PRINT_DIGEST\nf262a886ccb72302603637c8adb7d54aeeeff11f7f7e2d5f6f4991cec1b5dfec  SNEK_INTERPRET_DIGEST\n";
        let sources = format!(
            "{settings}{markers}{source_hash}  rattle/example/src/lib.rt\n{}  rattle/ffi_runtime/src/lib.rt\n",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        );
        fs::write(mir.join("sources.sha256"), &sources).expect("sources");
        let sources_hash = hex(Sha256::digest(sources.as_bytes()));
        fs::write(mir.join("cases.txt"), b"cases").expect("cases");
        let cases_hash = hex(Sha256::digest(b"cases"));
        let package_hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        fs::write(
            mir.join("rpkg.sha256"),
            format!(
                "{package_hash}  rpkg.json\n{cases_hash}  cases.txt\n{sources_hash}  sources.sha256\n"
            ),
        )
        .expect("hash file");
        assert_eq!(
            committed(&source, root.path(), "rattle").expect("fresh records"),
            package_hash
        );
    }

    #[test]
    fn committed_skips_bundled_sources_under_custom_crates_dir() {
        let root = tempfile::tempdir().expect("repository");
        let source = root.path().join("proofs/rt/example");
        let mir = source.join("mir");
        fs::create_dir_all(&mir).expect("mir directory");
        fs::create_dir_all(source.join("src")).expect("source directory");
        fs::write(source.join("src/lib.rt"), b"fn example() {}").expect("source");
        let source_hash = hex(Sha256::digest(b"fn example() {}"));
        let bundled_hash = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let sources = format!(
            "{source_hash}  proofs/rt/example/src/lib.rt\n{bundled_hash}  proofs/rt/record/src/lib.rt\n"
        );
        fs::write(mir.join("sources.sha256"), &sources).expect("sources");
        let sources_hash = hex(Sha256::digest(sources.as_bytes()));
        let package_hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        fs::write(
            mir.join("rpkg.sha256"),
            format!("{package_hash}  rpkg.json\n{sources_hash}  sources.sha256\n"),
        )
        .expect("hash file");
        assert_eq!(
            committed(&source, root.path(), "proofs/rt").expect("fresh records"),
            package_hash
        );
    }
}
