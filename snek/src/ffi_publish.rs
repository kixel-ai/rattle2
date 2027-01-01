//! Validated publication of archives produced by snek ffi pack.
use crate::baseline::{self, Baseline};
use crate::ffi::{Language, pack};

fn language_name(language: Language) -> &'static str {
    match language {
        Language::C => "c",
        Language::Cpp => "cpp",
        Language::Go => "go",
        Language::Swift => "swift",
        Language::Python => "python",
        Language::Kotlin => "kotlin",
        Language::Node => "node",
        Language::Web => "web",
    }
}
use crate::repo::Repo;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use flate2::read::GzDecoder;
use rattle_lower::library::Library;
use semver::Version;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest as _, Sha256, Sha512};
use snek_ffi::Caller;
use snek_ffi::lock::{self, Lock};
use snek_manifest::{Ceiling, LibraryRelease, Release};
use snek_semver::{Arguments, Callers, Exported};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;
use zip::ZipArchive;

#[derive(Debug)]
pub(crate) struct Request<'a> {
    pub program: &'a str,
    pub languages: Vec<Language>,
    pub version: String,
    pub artifacts: Option<PathBuf>,
    pub baseline: Option<String>,
    pub first_release: bool,
    pub dry_run: bool,
    pub no_check: bool,
    pub max: Option<Ceiling>,
    pub swift_repo: Option<String>,
    pub go_repo: Option<String>,
    pub maven_group: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    None,
    Additive,
    Breaking,
}
impl Level {
    fn is_within(self, ceiling: Ceiling) -> bool {
        match ceiling {
            Ceiling::Fix => self == Self::None,
            Ceiling::Additive => self <= Self::Additive,
            Ceiling::Breaking => true,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::None => "fix",
            Self::Additive => "additive",
            Self::Breaking => "breaking",
        }
    }
}
#[derive(Debug, Deserialize)]
struct Metadata {
    schema: u32,
    name: String,
    cargo_name: String,
    version: String,
    source_commit: String,
    rattle_commit: String,
    mir: BTreeMap<String, String>,
    artifacts: Vec<String>,
}
#[derive(Debug, Deserialize)]
struct Attestation {
    source_commit: String,
    #[serde(rename = "crate")]
    glue: Option<String>,
    mir: BTreeMap<String, String>,
    name: String,
    version: String,
    #[serde(default)]
    targets: Option<BTreeSet<String>>,
    files: BTreeMap<String, String>,
}

pub(crate) fn run(request: Request<'_>) -> Result<()> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let (folder, is_several) = super::ffi::place(&repo, &manifest, request.program)?;
    let languages = languages(request.languages)?;
    let output = request.artifacts.unwrap_or_else(|| {
        repo.root
            .join(".tmp/ffi-pack")
            .join(request.program.replace('/', "_"))
            .join(&request.version)
    });
    let output = if output.is_absolute() {
        output
    } else {
        std::env::current_dir()?.join(output)
    };
    ensure!(
        output.is_dir(),
        "packed artifacts directory {} does not exist",
        output.display()
    );
    let metadata = metadata(&output)?;
    ensure!(
        metadata.schema == 1,
        "unsupported FFI package metadata schema {}",
        metadata.schema
    );
    ensure!(
        metadata.version == request.version,
        "packed version {} does not match --version {}",
        metadata.version,
        request.version
    );
    let commit = git(&repo.root, &["rev-parse", "HEAD"])?;
    ensure!(
        metadata.source_commit == commit,
        "packed artifacts came from {}, expected current commit {}",
        metadata.source_commit,
        commit
    );
    let expected_rattle = manifest.root().rattle.commit.as_str();
    ensure!(
        metadata.rattle_commit == expected_rattle,
        "packed artifacts were proven by Rattle {}, expected {}",
        metadata.rattle_commit,
        expected_rattle
    );
    super::ffi::fresh_program(&repo, &manifest, request.program, is_several, &folder)?;
    let library = pack::read_library(&folder, &languages)?;
    ensure!(
        metadata.name == library.name,
        "packed package name does not match {}",
        request.program
    );
    let inputs = pack::mir_inputs(&repo, &manifest, &library, &languages)?;
    verify_mir(&repo, &manifest, &metadata, &inputs.all)?;
    let artifacts = verify_artifacts(&output, &metadata, &languages, &inputs)?;
    let release = manifest.root().release.clone().unwrap_or_default();
    let config = release.ffi.get(&metadata.name).cloned().unwrap_or_default();
    let (swift_repo, go_repo) = check_destinations(
        manifest.root().repository.as_deref(),
        &config,
        &languages,
        request.swift_repo.as_deref(),
        request.go_repo.as_deref(),
    )?;
    let maven_url = config
        .maven_url
        .or_else(|| std::env::var("MAVEN_REPOSITORY_URL").ok());
    if let Some(url) = &maven_url {
        validate_maven_url(url)?;
    }
    let maven_group = request
        .maven_group
        .or(config.maven_group)
        .unwrap_or_else(|| "ai.kixel".into());
    validate_maven_group(&maven_group)?;
    if let Some(go_repo) = go_repo.as_deref()
        && languages.contains(&Language::Go)
    {
        go_module_path_for_version(go_repo, &metadata.version)?;
    }
    if languages.contains(&Language::Kotlin) {
        ensure!(
            maven_url.is_some(),
            "Kotlin publishing needs release.ffi.{}.maven_url or MAVEN_REPOSITORY_URL",
            metadata.name
        );
        check_maven_preflight(
            &metadata,
            artifacts
                .get(&Language::Kotlin)
                .context("Kotlin artifacts are missing")?,
            &maven_group,
            maven_url
                .as_deref()
                .context("Maven deployment URL missing")?,
            request.dry_run,
        )?;
    }
    let registry_prior = registry_has_prior(
        &repo.root,
        &metadata.name,
        &metadata.version,
        &languages,
        request.dry_run,
        swift_repo.as_deref(),
        go_repo.as_deref(),
        maven_url.as_deref(),
        &maven_group,
    )?;
    let base = discover_baseline(
        &repo.root,
        &metadata.name,
        &metadata.version,
        request.baseline.as_deref(),
        request.first_release,
    )?;
    ensure!(
        base.is_some() || !registry_prior,
        "a requested registry already has an earlier version, but no local source baseline is available"
    );
    let level = match base.as_deref() {
        Some(reference) => check_baseline(&repo, &folder, reference, &languages)?,
        None => Level::None,
    };
    if let Some(ceiling) = active_ceiling(
        &release,
        &metadata.name,
        Some(&metadata.cargo_name),
        request.max,
        request.no_check,
    ) {
        ensure!(
            level.is_within(ceiling),
            "FFI changes reach the {} phase, above the active ceiling {}",
            level.name(),
            ceiling
        );
    }
    if level == Level::Breaking
        && let Some(reference) = base.as_deref()
    {
        let old = baseline_version(&repo, reference, &folder, &metadata)?;
        let new = Version::parse(&metadata.version).context("--version is not valid semver")?;
        ensure!(
            incompatible(&old, &new),
            "breaking FFI changes require an incompatible version, but {old} -> {new} is compatible"
        );
    }
    check_tools(&languages, request.dry_run)?;
    if !request.dry_run {
        // Nothing is uploaded for one language if the repository of another can't be reached.
        let destinations = [(Language::Swift, &swift_repo), (Language::Go, &go_repo)];
        for (language, remote) in destinations {
            if let Some(files) = artifacts.get(&language) {
                let remote = remote.as_deref().context("destination missing")?;
                destination_preflight(&repo, &metadata, files, remote, language == Language::Go)?;
            }
        }
        source_tag_check(&repo.root, &metadata.name, &metadata.version, &commit)?;
        source_reservation(&repo.root, &metadata.name, &metadata.version, &commit)?;
    }
    if let Err(error) = dispatch(
        &repo,
        &metadata,
        &artifacts,
        &languages,
        swift_repo.as_deref(),
        go_repo.as_deref(),
        &maven_group,
        maven_url.as_deref(),
        &commit,
        request.dry_run,
    ) {
        if !request.dry_run {
            let reference = format!(
                "refs/snek/ffi-pending/{}-v{}",
                metadata.name, metadata.version
            );
            return Err(error.context(format!(
                "release reservation {reference} remains. After confirming that no destination was published, clear it with `git push origin :{reference}` before retrying another commit"
            )));
        }
        return Err(error);
    }
    if !request.dry_run {
        source_tag(&repo.root, &metadata.name, &metadata.version, &commit)?;
        source_reservation_clear(&repo.root, &metadata.name, &metadata.version)?;
    }
    if request.dry_run {
        println!("validated {} {} (dry run)", metadata.name, metadata.version);
        return Ok(());
    }
    println!("published {} {}", metadata.name, metadata.version);
    Ok(())
}
fn languages(mut all: Vec<Language>) -> Result<Vec<Language>> {
    ensure!(!all.is_empty(), "snek ffi publish needs --lang");
    let mut seen = BTreeSet::new();
    all.retain(|it| seen.insert(language_name(*it)));
    Ok(all)
}
fn metadata(root: &Path) -> Result<Metadata> {
    serde_json::from_str(
        &fs::read_to_string(root.join("metadata.json"))
            .context("packed artifacts have no metadata.json")?,
    )
    .context("parse packed metadata.json")
}
fn verify_mir(
    repo: &Repo,
    manifest: &snek::manifest::Manifest,
    metadata: &Metadata,
    required: &BTreeMap<String, String>,
) -> Result<()> {
    ensure!(
        !metadata.rattle_commit.is_empty(),
        "packed metadata has no Rattle commit"
    );
    ensure!(
        !metadata.mir.is_empty(),
        "packed metadata has no MIR inputs"
    );
    for (name, digest) in required {
        let packed = metadata
            .mir
            .get(name)
            .with_context(|| format!("packed metadata lacks MIR input {name}"))?;
        ensure!(
            packed == digest,
            "packed MIR input {name} differs from the current committed mir/rpkg.sha256"
        );
    }
    // A pack can include more languages than this publish. Check those inputs too.
    for (name, digest) in &metadata.mir {
        if required.contains_key(name) {
            continue;
        }
        let folder = manifest
            .folder(name)
            .with_context(|| format!("unknown packed MIR input {name}"))?;
        let path = repo.folder(folder).join("mir/rpkg.sha256");
        let bytes = fs::read(&path)
            .with_context(|| format!("read packed MIR input {name} at {}", path.display()))?;
        ensure!(
            snek::Digest::of(&bytes).to_string() == *digest,
            "packed MIR input {name} differs from the current committed mir/rpkg.sha256"
        );
    }
    Ok(())
}
fn verify_artifacts(
    root: &Path,
    metadata: &Metadata,
    languages: &[Language],
    inputs: &pack::MirInputs,
) -> Result<BTreeMap<Language, Vec<PathBuf>>> {
    let mut result = BTreeMap::new();
    for &language in languages {
        let expected_mir = inputs.for_language(language);
        let mut files = Vec::new();
        let mut targets = BTreeSet::new();
        for name in &metadata.artifacts {
            if matches_artifact(language, name) {
                let path = root.join(name);
                ensure!(
                    path.is_file(),
                    "metadata names missing artifact {}",
                    path.display()
                );
                if matches!(language, Language::Node | Language::Web) {
                    let (package, _) = npm_identity(&path)?;
                    let expected = match language {
                        Language::Node => metadata.name.to_ascii_lowercase(),
                        Language::Web => format!("{}-web", metadata.name.to_ascii_lowercase()),
                        _ => unreachable!(),
                    };
                    if package != expected {
                        continue;
                    }
                }
                targets.extend(verify_artifact(
                    &path,
                    &metadata.name,
                    &metadata.version,
                    &metadata.source_commit,
                    &expected_mir,
                )?);
                files.push(path);
            }
        }
        ensure!(
            !files.is_empty(),
            "packed artifacts contain no {} package",
            language_name(language)
        );
        let expected = expected_targets(language);
        if !expected.is_empty() {
            ensure!(
                targets == expected,
                "packed {} artifacts cover {:?}, expected {:?}. Repack without --target",
                language_name(language),
                targets,
                expected
            );
        }
        result.insert(language, files);
    }
    Ok(result)
}
fn matches_artifact(language: Language, name: &str) -> bool {
    match language {
        Language::C => name.ends_with("-c.tar.gz"),
        Language::Cpp => name.ends_with("-cpp.tar.gz"),
        Language::Go => name.ends_with("-go.tar.gz"),
        Language::Swift => name.ends_with(".xcframework.zip"),
        Language::Python => {
            name.ends_with(".whl")
                || (name.ends_with(".tar.gz")
                    && !name.ends_with("-c.tar.gz")
                    && !name.ends_with("-cpp.tar.gz")
                    && !name.ends_with("-go.tar.gz"))
        }
        Language::Kotlin => name.ends_with("-android.aar") || name.ends_with("-maven.jar"),
        Language::Node | Language::Web => name.ends_with(".tgz"),
    }
}
fn verify_artifact(
    path: &Path,
    name: &str,
    version: &str,
    commit: &str,
    expected_mir: &BTreeMap<String, String>,
) -> Result<BTreeSet<String>> {
    let mut attestation_bytes = BTreeMap::new();
    let mut files = BTreeMap::new();
    let mut add_file = |file: String, entry: &mut dyn Read| -> Result<()> {
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        if Path::new(&file)
            .file_name()
            .is_some_and(|it| it == "snek-ffi.json")
        {
            ensure!(
                attestation_bytes.insert(file, bytes).is_none(),
                "{} contains duplicate attestation",
                path.display()
            );
        } else {
            ensure!(
                files.insert(file, bytes).is_none(),
                "{} contains duplicate archive path",
                path.display()
            );
        }
        Ok(())
    };
    if path.to_string_lossy().ends_with(".tar.gz") || path.to_string_lossy().ends_with(".tgz") {
        let mut archive = tar::Archive::new(GzDecoder::new(File::open(path)?));
        for entry in archive.entries()? {
            let mut entry = entry?;
            let entry_type = entry.header().entry_type();
            if entry_type.is_pax_global_extensions() || entry_type.is_pax_local_extensions() {
                continue;
            }
            let file = entry.path()?.to_string_lossy().into_owned();
            validate_archive_path(&file, path)?;
            ensure!(
                entry_type.is_file(),
                "{} contains unsupported tar entry {file}",
                path.display()
            );
            add_file(file, &mut entry)?;
        }
    } else {
        let mut archive = ZipArchive::new(File::open(path)?)?;
        ensure!(
            !archive.has_duplicate_names(),
            "{} contains duplicate archive path",
            path.display()
        );
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            let file = entry.name()?.to_string();
            validate_archive_path(&file, path)?;
            if entry.is_dir() && !entry.is_symlink() {
                continue;
            }
            ensure!(
                entry.is_file(),
                "{} contains unsupported zip entry {file}",
                path.display()
            );
            add_file(file, &mut entry)?;
        }
    }
    ensure!(
        !attestation_bytes.is_empty(),
        "{} has no snek-ffi.json attestation",
        path.display()
    );
    let mut targets = BTreeSet::new();
    for (file, bytes) in &attestation_bytes {
        let attestation: Attestation = serde_json::from_slice(bytes).with_context(|| {
            format!(
                "{} has an invalid snek-ffi.json attestation at {file}",
                path.display()
            )
        })?;
        ensure!(
            attestation.name == name,
            "{} attests package {}, expected {name}",
            path.display(),
            attestation.name
        );
        ensure!(
            attestation.version == version,
            "{} attests version {}, expected {version}",
            path.display(),
            attestation.version
        );
        ensure!(
            attestation.source_commit == commit,
            "{} was built from {}, expected {}",
            path.display(),
            attestation.source_commit,
            commit
        );
        ensure!(
            attestation.glue.is_none() && !attestation.mir.is_empty(),
            "{} has an invalid snek-ffi.json MIR attestation",
            path.display()
        );
        let names: BTreeSet<_> = expected_mir.keys().chain(attestation.mir.keys()).collect();
        for name in names {
            ensure!(
                attestation.mir.get(name) == expected_mir.get(name),
                "{} attests {name} from the wrong MIR",
                path.display()
            );
        }
        if let Some(attestation_targets) = &attestation.targets {
            targets.extend(attestation_targets.iter().cloned());
        }
        for (file, expected) in &attestation.files {
            let bytes = files
                .get(file)
                .or_else(|| files.get(&format!("package/{file}")))
                .with_context(|| format!("{} attests missing file {file}", path.display()))?;
            ensure!(
                snek::Digest::of(bytes).to_string() == *expected,
                "{} attests {file} with the wrong bytes",
                path.display()
            );
        }
        if attestation.files.len() != files.len() {
            ensure!(
                attestation
                    .files
                    .len()
                    .checked_add(1)
                    .is_some_and(|count| files.len() == count)
                    && files
                        .keys()
                        .any(|file| Path::new(file).file_name().is_some_and(|it| it == "RECORD")),
                "{} has un-attested archive files",
                path.display()
            );
            verify_record(&files, &attestation.files, &attestation_bytes, path)?;
        }
    }
    Ok(targets)
}

fn expected_targets(language: Language) -> BTreeSet<String> {
    let targets = match language {
        Language::C | Language::Cpp => &[
            "android-arm64",
            "android-x64",
            "ios-arm64",
            "ios-simulator-arm64",
            "linux-arm64",
            "linux-x64",
            "mac-arm64",
            "mac-x64",
            "windows-arm64",
            "windows-x64",
        ][..],
        Language::Go => &[
            "linux-x64",
            "linux-arm64",
            "mac-x64",
            "mac-arm64",
            "windows-x64",
            "windows-arm64",
        ][..],
        Language::Swift => &["ios-arm64", "ios-simulator-arm64", "mac-arm64", "mac-x64"][..],
        Language::Python => &[
            "linux-x64",
            "linux-arm64",
            "mac-x64",
            "mac-arm64",
            "windows-x64",
            "windows-arm64",
        ][..],
        Language::Kotlin => &[
            "linux-x64",
            "linux-arm64",
            "mac-x64",
            "mac-arm64",
            "windows-x64",
            "windows-arm64",
            "android-x64",
            "android-arm64",
        ][..],
        Language::Node => &[
            "linux-x64",
            "linux-arm64",
            "mac-x64",
            "mac-arm64",
            "android-x64",
            "android-arm64",
        ][..],
        Language::Web => &[][..],
    };
    targets.iter().map(|it| (*it).to_owned()).collect()
}

fn validate_archive_path(file: &str, archive: &Path) -> Result<()> {
    let path = Path::new(file);
    ensure!(
        !path.is_absolute()
            && path
                .components()
                .all(|component| { matches!(component, std::path::Component::Normal(_)) }),
        "{} contains unsafe archive path {file}",
        archive.display()
    );
    ensure!(
        !path.components().any(|component| {
            matches!(component, std::path::Component::Normal(value) if value == ".git")
        }),
        "{} contains Git metadata path {file}",
        archive.display()
    );
    Ok(())
}

fn verify_record(
    files: &BTreeMap<String, Vec<u8>>,
    attested: &BTreeMap<String, String>,
    attestations: &BTreeMap<String, Vec<u8>>,
    archive: &Path,
) -> Result<()> {
    let record_name = files
        .keys()
        .find(|file| Path::new(file).file_name().is_some_and(|it| it == "RECORD"))
        .context("wheel has no RECORD")?;
    let text = std::str::from_utf8(&files[record_name])?;
    let mut found = BTreeSet::new();
    let mut found_attestations = BTreeSet::new();
    for line in text.lines() {
        let (file, rest) = line
            .split_once(',')
            .with_context(|| format!("{} has malformed RECORD entry", archive.display()))?;
        if file == record_name {
            ensure!(
                rest == ",",
                "{} has a hashed RECORD entry",
                archive.display()
            );
            continue;
        }
        if let Some(bytes) = attestations.get(file) {
            let (hash, size) = rest
                .split_once(',')
                .with_context(|| format!("{} has malformed RECORD entry", archive.display()))?;
            let digest = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .encode(snek::Digest::of(bytes).as_bytes());
            ensure!(
                format!("sha256={digest}") == hash,
                "{} RECORD hashes {file} incorrectly",
                archive.display()
            );
            ensure!(
                size.parse::<usize>()? == bytes.len(),
                "{} RECORD sizes {file} incorrectly",
                archive.display()
            );
            found_attestations.insert(file.to_owned());
            continue;
        }
        let (hash, size) = rest
            .split_once(',')
            .with_context(|| format!("{} has malformed RECORD entry", archive.display()))?;
        let expected = attested
            .get(file)
            .or_else(|| attested.get(file.strip_prefix("package/").unwrap_or(file)))
            .with_context(|| format!("{} RECORD names unattested {file}", archive.display()))?;
        let bytes = files
            .get(file)
            .with_context(|| format!("{} RECORD names missing {file}", archive.display()))?;
        let digest = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(snek::Digest::of(bytes).as_bytes());
        ensure!(
            format!("sha256={digest}") == hash,
            "{} RECORD hashes {file} incorrectly",
            archive.display()
        );
        ensure!(
            size.parse::<usize>()? == bytes.len(),
            "{} RECORD sizes {file} incorrectly",
            archive.display()
        );
        ensure!(
            expected == &snek::Digest::of(bytes).to_string(),
            "{} RECORD disagrees with attestation for {file}",
            archive.display()
        );
        found.insert(file.to_owned());
    }
    ensure!(
        found.len() == attested.len(),
        "{} RECORD omits attested files",
        archive.display()
    );
    ensure!(
        found_attestations.len() == attestations.len(),
        "{} RECORD omits attestation files",
        archive.display()
    );
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn registry_has_prior(
    root: &Path,
    name: &str,
    version: &str,
    languages: &[Language],
    _dry: bool,
    swift_repo: Option<&str>,
    go_repo: Option<&str>,
    maven_url: Option<&str>,
    maven_group: &str,
) -> Result<bool> {
    let requested = Version::parse(version).context("--version is not valid semver")?;
    let mut packages = Vec::new();
    if languages.contains(&Language::Node) {
        packages.push(name.to_ascii_lowercase());
    }
    if languages.contains(&Language::Web) {
        packages.push(format!("{}-web", name.to_ascii_lowercase()));
    }
    for package in packages {
        let output = Command::new("npm")
            .args(["view", &package, "versions", "--json"])
            .output()
            .with_context(|| format!("checking npm package {package}"))?;
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            ensure!(
                error.contains("404"),
                "npm registry check for {package} failed: {}",
                error.trim()
            );
            continue;
        }
        let versions: Value = serde_json::from_slice(&output.stdout)
            .with_context(|| format!("npm registry returned invalid versions for {package}"))?;
        let versions = versions
            .as_array()
            .map(|items| items.iter().filter_map(Value::as_str).collect::<Vec<_>>())
            .or_else(|| versions.as_str().map(|it| vec![it]))
            .unwrap_or_default();
        if versions
            .into_iter()
            .filter_map(|it| Version::parse(it).ok())
            .any(|it| it < requested)
        {
            return Ok(true);
        }
    }
    if languages.contains(&Language::Python) {
        let package = name.replace('_', "-").to_ascii_lowercase();
        let url = format!("https://pypi.org/pypi/{package}/json");
        let output = Command::new("curl")
            .args([
                "--disable",
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--connect-timeout",
                "30",
                "--max-time",
                "600",
                &url,
            ])
            .output()
            .with_context(|| format!("checking PyPI package {package}"))?;
        if output.status.success() {
            let value: Value = serde_json::from_slice(&output.stdout)
                .with_context(|| format!("PyPI returned invalid metadata for {package}"))?;
            if value
                .get("releases")
                .and_then(Value::as_object)
                .is_some_and(|releases| {
                    releases
                        .keys()
                        .filter_map(|it| Version::parse(it).ok())
                        .any(|it| it < requested)
                })
            {
                return Ok(true);
            }
        } else if !String::from_utf8_lossy(&output.stderr).contains("404") {
            bail!(
                "PyPI registry check for {package} failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }
    for (language, remote, prefix) in [
        (Language::Swift, swift_repo, ""),
        (Language::Go, go_repo, "v"),
    ] {
        if languages.contains(&language)
            && let Some(remote) = remote
        {
            let output = Command::new("git")
                .args(["ls-remote", "--tags", remote])
                .output()
                .with_context(|| format!("checking destination repository {remote}"))?;
            ensure!(
                output.status.success(),
                "checking destination repository {remote} failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
            for line in String::from_utf8(output.stdout)?.lines() {
                let Some((_, reference)) = line.split_once('\t') else {
                    continue;
                };
                let Some(tag) = reference.strip_prefix("refs/tags/") else {
                    continue;
                };
                let tag = tag.strip_suffix("^{}").unwrap_or(tag);
                let tag = tag.strip_prefix(prefix).unwrap_or(tag);
                if Version::parse(tag)
                    .ok()
                    .is_some_and(|candidate| candidate < requested)
                {
                    return Ok(true);
                }
            }
        }
    }
    if languages
        .iter()
        .any(|it| matches!(it, Language::C | Language::Cpp | Language::Swift))
    {
        let output = Command::new("git")
            .args(["ls-remote", "--tags", "origin"])
            .current_dir(root)
            .output()
            .context("checking GitHub release tags")?;
        ensure!(
            output.status.success(),
            "checking GitHub release tags failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let prefix = format!("{name}-ffi-v");
        for line in String::from_utf8(output.stdout)?.lines() {
            let Some((_, reference)) = line.split_once('\t') else {
                continue;
            };
            let tag = reference
                .strip_prefix("refs/tags/")
                .unwrap_or_default()
                .strip_suffix("^{}")
                .unwrap_or_else(|| reference.strip_prefix("refs/tags/").unwrap_or_default());
            if let Some(tag) = tag.strip_prefix(&prefix)
                && Version::parse(tag).ok().is_some_and(|it| it < requested)
            {
                return Ok(true);
            }
        }
    }
    if languages.contains(&Language::Kotlin)
        && let Some(url) = maven_url
        && maven_has_prior(url, name, &requested, maven_group)?
    {
        return Ok(true);
    }
    Ok(false)
}

fn maven_has_prior(url: &str, name: &str, requested: &Version, group: &str) -> Result<bool> {
    validate_maven_url(url)?;
    let metadata_url = format!(
        "{}/{}/{}/maven-metadata.xml",
        url.trim_end_matches('/'),
        group.replace('.', "/"),
        name
    );
    let output = maven_curl(
        &[
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            &metadata_url,
        ],
        &format!("checking Maven metadata at {metadata_url}"),
    )?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        ensure!(
            error.contains("404"),
            "Maven registry check failed: {}",
            error.trim()
        );
        return Ok(false);
    }
    Ok(maven_metadata_has_prior(
        &String::from_utf8(output.stdout)?,
        requested,
    ))
}

fn maven_metadata_has_prior(metadata: &str, requested: &Version) -> bool {
    metadata
        .split("<version>")
        .skip(1)
        .filter_map(|part| part.split_once("</version>").map(|(it, _)| it))
        .filter_map(|it| Version::parse(it.trim()).ok())
        .any(|it| it < *requested)
}
fn discover_baseline(
    root: &Path,
    name: &str,
    version: &str,
    explicit: Option<&str>,
    first: bool,
) -> Result<Option<String>> {
    if let Some(reference) = explicit {
        git(
            root,
            &["rev-parse", "--verify", &format!("{reference}^{{commit}}")],
        )?;
        return Ok(Some(reference.to_owned()));
    }
    let prefix = format!("{name}-ffi-v");
    let remote = git(root, &["ls-remote", "--tags", "origin"])?;
    let requested = Version::parse(version).context("--version is not valid semver")?;
    let mut prior: Option<Version> = None;
    let mut any_ffi_tag = false;
    let mut tags = BTreeMap::<String, String>::new();
    for line in remote.lines() {
        let Some((sha, reference)) = line.split_once('\t') else {
            continue;
        };
        let Some(tag) = reference.strip_prefix("refs/tags/") else {
            continue;
        };
        if let Some(tag) = tag.strip_suffix("^{}") {
            tags.insert(tag.to_owned(), sha.to_owned());
        } else {
            tags.entry(tag.to_owned()).or_insert_with(|| sha.to_owned());
        }
    }
    for tag in tags.keys() {
        let Some(raw) = tag.strip_prefix(&prefix) else {
            continue;
        };
        let candidate =
            Version::parse(raw).with_context(|| format!("remote tag {tag} is not valid semver"))?;
        if candidate < requested {
            any_ffi_tag = true;
        }
        if candidate < requested && prior.as_ref().is_none_or(|old| old < &candidate) {
            prior = Some(candidate);
        }
    }
    if let Some(version) = prior {
        ensure!(
            !first,
            "--first-release is only valid when no earlier FFI version exists on origin"
        );
        let tag = format!("{prefix}{version}");
        ensure!(
            git(
                root,
                &["cat-file", "-e", &format!("refs/tags/{tag}^{{commit}}")]
            )
            .is_ok(),
            "remote baseline {tag} is not available locally. Fetch its tag before publishing"
        );
        return Ok(Some(tag));
    }
    ensure!(
        first || !any_ffi_tag,
        "origin has an FFI release tag but no usable baseline"
    );
    Ok(None)
}
fn active_ceiling(
    release: &Release,
    name: &str,
    cargo_name: Option<&str>,
    max: Option<Ceiling>,
    no_check: bool,
) -> Option<Ceiling> {
    if no_check {
        return max;
    }
    let group = release.groups.iter().find_map(|(group, crates)| {
        (crates.iter())
            .any(|it| it == name || Some(it.as_str()) == cargo_name)
            .then_some(group.as_str())
    });
    let configured = [Some(name), cargo_name, group, Some("default")]
        .into_iter()
        .flatten()
        .find_map(|key| release.policy.get(key).copied());
    match (configured, max) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
fn check_baseline(
    repo: &Repo,
    folder: &Path,
    reference: &str,
    languages: &[Language],
) -> Result<Level> {
    let mut level = Level::None;
    let lock = folder.join(lock::FILE);
    let old_lock = git(
        &repo.root,
        &[
            "show",
            &format!("{reference}:{}", relative(&repo.root, &lock)?),
        ],
    );
    let c_required = languages.iter().any(|it| {
        matches!(
            it,
            Language::C | Language::Cpp | Language::Go | Language::Swift
        )
    });
    let old_lock = match old_lock {
        Ok(lock) => Some(lock),
        Err(error) if lock.is_file() || c_required => {
            bail!(
                "baseline {reference} api.json cannot be loaded: {error}. Use --baseline at a commit that contains api.json"
            )
        }
        Err(_) => None,
    };
    if lock.is_file() {
        let now = Lock::of(folder, &lock::Language::ALL).and_then(|it| it.text());
        ensure!(
            fs::read_to_string(&lock)? == now.map_err(anyhow::Error::msg)?,
            "{} is not the current generated API lock. Run `snek ffi {} --lang c --lock`",
            lock.display(),
            folder.display()
        );
    }
    ensure!(
        !c_required || lock.is_file(),
        "C-family publishing requires the current api.json lock. Run `snek ffi {} --lang c --lock`",
        folder.display()
    );
    if let Some(old) = &old_lock {
        if lock.is_file() {
            let old = Lock::read(old).map_err(anyhow::Error::msg)?;
            let now = Lock::read(&fs::read_to_string(&lock)?).map_err(anyhow::Error::msg)?;
            let callers: Vec<_> = languages.iter().map(Language::locked).collect();
            let changes = old.changes(&now, &callers).map_err(anyhow::Error::msg)?;
            if !changes.breaks.is_empty() {
                level = Level::Breaking;
            } else if !changes.additions.is_empty() {
                level = Level::Additive;
            }
            for item in changes.breaks.iter().chain(&changes.additions) {
                println!("api: {item}");
            }
        } else {
            level = Level::Breaking;
            println!(
                "api: the current package has no api.json lock, so the baseline ABI cannot be preserved"
            );
        }
    }
    let url = repo.settings()?.mir_url;
    let cache = cache_dir()?;
    let relative_folder = folder.strip_prefix(&repo.root)?;
    let archive = archive_at(&repo.root, reference, relative_folder)?;
    let is_older = Cell::new(false);
    let baseline_schema = Cell::new(None);
    let package = |folder: &Path| {
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        let loaded = baseline::load(folder, &cache, url.as_deref());
        match loaded.map_err(|error| format!("{error:#}"))? {
            Baseline::Loaded(package) => Ok(package),
            Baseline::First(package) => {
                baseline_schema.set(Some(1));
                println!(
                    "{name}: its baseline has schema 1, which says nothing of a #[repr(C)] struct's source order, a TryFrom's error, a Drop by derive_where or #[non_exhaustive], so those aren't compared"
                );
                Ok(package)
            }
            Baseline::Second(package) => {
                baseline_schema.set(Some(2));
                println!(
                    "{name}: its baseline has schema 2, which predates #[non_exhaustive] metadata, so gains are not compared"
                );
                Ok(package)
            }
            Baseline::OlderSchema { version } => {
                is_older.set(true);
                Err(format!(
                    "its baseline has the unsupported MIR schema {version}"
                ))
            }
        }
    };
    let old = Library::baseline(&archive.path().join(relative_folder), &package);
    let old = match old {
        // The lock still says what changed, if there is one.
        Err(error) if is_older.get() && old_lock.is_some() => {
            println!(
                "warning: {error}, so only {} is compared",
                snek_ffi::lock::FILE
            );
            return Ok(level);
        }
        old => old
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("the MIR of the baseline {reference} can't be compared"))?,
    };
    let new = Library::read_ffi(folder).map_err(anyhow::Error::msg)?;
    Ok(level.max(compare_baseline(
        old,
        new,
        languages,
        baseline_schema.get(),
    )?))
}

/// What changed for those who call these exports, by any of these languages.
#[cfg(test)]
fn compare(old: Library, new: Library, languages: &[Language]) -> Result<Level> {
    compare_baseline(old, new, languages, None)
}

fn compare_baseline(
    old: Library,
    new: Library,
    languages: &[Language],
    baseline_schema: Option<u32>,
) -> Result<Level> {
    let callers = callers(languages);
    let exports = |library: &Library| -> Result<Vec<Vec<String>>> {
        let given = |caller: &Caller| {
            let refused = snek_ffi::refused_for_library(library, *caller)?;
            let all = library.modules().iter().flat_map(|it| &it.exports);
            Ok(all.filter(|it| !refused.contains(it)).cloned().collect())
        };
        let all: Result<_, String> = callers.iter().map(given).collect();
        all.map_err(anyhow::Error::msg)
    };
    let (old_exports, new_exports) = (exports(&old)?, exports(&new)?);
    let (mut level, mut lines) = (Level::None, BTreeSet::new());
    // The packages have only Rattle's names. This also counts a type that no export of a part has, which is on the safe side.
    for path in old.interface().types.keys() {
        let [before, now] = [&old, &new].map(|it| it.type_name(path));
        if new.interface().types.contains_key(path) && before != now {
            level = Level::Breaking;
            lines.insert(format!("[rs.types]: {path} was `{before}`, and is `{now}`"));
        }
    }
    let (old, new) = (old.into_package(), new.into_package());
    for (caller, (old_exports, new_exports)) in
        callers.iter().zip(old_exports.iter().zip(&new_exports))
    {
        let names = languages.iter().any(|it| {
            // A call in one of these can say the name of a parameter.
            let named = matches!(it, Language::Python | Language::Kotlin);
            named && it.caller() == *caller
        });
        let callers = match (caller, names) {
            (Caller::JavaScript, _) => Callers::JavaScript,
            (_, true) => Callers::Foreign(Arguments::Named),
            (_, false) => Callers::Foreign(Arguments::Positional),
        };
        let report = snek_semver::diff_releases_baseline(
            callers,
            Exported {
                package: &old,
                exports: old_exports,
                refused: &[],
                zeroed: &[],
            },
            Exported {
                package: &new,
                exports: new_exports,
                refused: &[],
                zeroed: &[],
            },
            baseline_schema,
        );
        level = level.max(if !report.breaks.is_empty() {
            Level::Breaking
        } else if !report.additions.is_empty() {
            Level::Additive
        } else {
            Level::None
        });
        let changes = report.breaks.iter().chain(&report.additions);
        lines.extend(changes.map(|it| format!("MIR: {it}")));
        lines.extend(report.notes.iter().map(|it| format!("MIR note: {it}")));
        if !report.unchecked.is_empty() {
            lines.insert(format!("MIR unchecked: {}", report.unchecked.join(", ")));
        }
    }
    for line in lines {
        println!("{line}");
    }
    Ok(level)
}
fn baseline_version(
    repo: &Repo,
    reference: &str,
    folder: &Path,
    metadata: &Metadata,
) -> Result<Version> {
    let candidates = [
        folder.join("Cargo.toml"),
        repo.root
            .join("generated")
            .join(&metadata.cargo_name)
            .join("Cargo.toml"),
        repo.root
            .join("generated")
            .join(metadata.cargo_name.replace('-', "_"))
            .join("Cargo.toml"),
    ];
    for path in candidates {
        let Ok(relative) = relative(&repo.root, &path) else {
            continue;
        };
        let Ok(text) = git(&repo.root, &["show", &format!("{reference}:{relative}")]) else {
            continue;
        };
        let table: toml::Table = text.parse()?;
        if let Some(version) = table
            .get("package")
            .and_then(|it| it.get("version"))
            .and_then(toml::Value::as_str)
        {
            return Version::parse(version).context("baseline version is invalid");
        }
    }
    bail!(
        "baseline {reference} has no Cargo.toml for {}",
        metadata.cargo_name
    )
}

fn callers(languages: &[Language]) -> Vec<Caller> {
    let mut result: Vec<Caller> = languages.iter().map(Language::caller).collect();
    result.sort();
    result.dedup();
    result
}

fn archive_at(root: &Path, reference: &str, library: &Path) -> Result<TempDir> {
    let output = Command::new("git")
        .args(["archive", "--format=tar", reference])
        .current_dir(root)
        .output()
        .with_context(|| format!("archive baseline {reference}"))?;
    ensure!(
        output.status.success(),
        "git archive {reference} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let temp = TempDir::new()?;
    let mut links = Vec::new();
    let mut archive = tar::Archive::new(&output.stdout[..]);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_pax_global_extensions() || entry_type.is_pax_local_extensions() {
            continue;
        }
        let path = entry.path()?.to_string_lossy().into_owned();
        validate_archive_path(&path, Path::new("git baseline"))?;
        if entry_type.is_symlink() {
            links.push(PathBuf::from(path));
            continue;
        }
        ensure!(
            !entry_type.is_hard_link(),
            "git archive contains unsupported entry {path}"
        );
        ensure!(
            entry_type.is_file() || entry_type.is_dir(),
            "git archive contains unsupported entry {path}"
        );
        let destination = temp.path().join(&path);
        if entry_type.is_dir() {
            fs::create_dir_all(destination)?;
        } else {
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            entry.unpack(destination)?;
        }
    }
    // Git may list links before snek.toml. Never extract them. Convert only
    // historical root keys before the strict manifest reader sees the archive.
    let settings = temp.path().join("snek.toml");
    if settings.is_file() {
        let mut table: toml::Table = toml::from_str(&fs::read_to_string(&settings)?)?;
        let legacy = table
            .remove("crates-dir")
            .or_else(|| table.remove("crates_dir"));
        let path = if let Some(value) = legacy {
            Some(
                value
                    .as_str()
                    .context("legacy crates-dir isn't a string")?
                    .to_owned(),
            )
        } else if !table.contains_key("crates") {
            Some("rattle".to_owned())
        } else {
            None
        };
        if let Some(path) = path {
            let pattern = if path == "." {
                "*".to_owned()
            } else {
                format!("{path}/*")
            };
            table
                .entry("crates".to_owned())
                .or_insert_with(|| toml::Value::Array([pattern.into()].into()));
            if let Some(skipped) = table.get_mut("skipped").and_then(toml::Value::as_array_mut) {
                for item in skipped {
                    if let Some(text) = item.as_str().map(str::to_owned) {
                        *item = if path == "." || text.starts_with(&format!("{path}/")) {
                            text.into()
                        } else {
                            format!("{path}/{text}").into()
                        };
                    }
                }
            }
            fs::write(&settings, toml::to_string(&table)?)?;
        }
    }
    let baseline = Repo::at(temp.path().to_owned())?;
    validate_archive_path(&baseline.crates_dir, Path::new("git baseline"))?;
    for link in links {
        let in_crates = baseline.crates.iter().any(|pattern| {
            let mut candidate = Some(link.as_path());
            while let Some(path) = candidate {
                let valid_root = path
                    .file_name()
                    .and_then(|it| it.to_str())
                    .is_some_and(|it| !it.starts_with('.') && it != "target");
                if valid_root && path.to_str().is_some_and(|path| pattern.matches(path)) {
                    return true;
                }
                candidate = path.parent();
            }
            false
        });
        ensure!(
            link != Path::new("snek.toml")
                && !in_crates
                && !(link.starts_with(library) || library.starts_with(&link)),
            "git archive contains unsupported symlink {}",
            link.display()
        );
    }
    Ok(temp)
}
fn cache_dir() -> Result<PathBuf> {
    let root = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|path| path.join(".cache")))
        .context("no cache directory")?;
    let path = root.join("snek");
    fs::create_dir_all(&path)?;
    Ok(path)
}
fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn check_destinations(
    repository: Option<&str>,
    config: &LibraryRelease,
    languages: &[Language],
    swift: Option<&str>,
    go: Option<&str>,
) -> Result<(Option<String>, Option<String>)> {
    let swift = swift.or(config.swift_repo.as_deref()).map(str::to_owned);
    let go = go.or(config.go_repo.as_deref()).map(str::to_owned);
    if languages.contains(&Language::Swift) {
        ensure!(
            swift.is_some(),
            "Swift publishing needs a destination repository"
        );
        let repository = repository.context("Swift publishing needs repository in snek.toml")?;
        ensure!(
            repository.split('/').count() == 2
                && repository
                    .split('/')
                    .all(|part| !part.is_empty() && !part.chars().any(char::is_whitespace)),
            "repository in snek.toml must be OWNER/NAME for Swift publishing"
        );
    }
    if languages.contains(&Language::Go) {
        ensure!(go.is_some(), "Go publishing needs a destination repository");
    }
    if let Some(remote) = &swift {
        ensure_remote_url(remote, "Swift")?;
    }
    if let Some(remote) = &go {
        ensure_remote_url(remote, "Go")?;
        go_module_path(remote)?;
    }
    Ok((swift, go))
}

fn ensure_remote_url(remote: &str, language: &str) -> Result<()> {
    ensure!(
        !remote.trim().is_empty(),
        "{language} destination repository is empty"
    );
    ensure!(
        remote.starts_with("https://")
            || remote.starts_with("ssh://")
            || remote.starts_with("git+")
            || remote.starts_with("git@")
            || remote.starts_with("file://")
            || Path::new(remote).is_absolute(),
        "{language} destination repository must be an HTTPS or SSH Git URL"
    );
    Ok(())
}

fn validate_maven_url(url: &str) -> Result<()> {
    ensure!(
        url.starts_with("https://") && !url.chars().any(char::is_whitespace),
        "Maven repository URL must be an HTTPS URL"
    );
    let host = url
        .strip_prefix("https://")
        .and_then(|it| it.split('/').next())
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default();
    ensure!(
        !matches!(
            host,
            "central.sonatype.com"
                | "oss.sonatype.org"
                | "repository.apache.org"
                | "repo1.maven.org"
        ),
        "direct Maven Central publication is unsupported because packed artifacts have no signed, sources, or javadoc JARs"
    );
    Ok(())
}

fn validate_maven_group(group: &str) -> Result<()> {
    ensure!(
        !group.is_empty()
            && group.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            }),
        "invalid Maven group {group:?}"
    );
    Ok(())
}
fn check_tools(languages: &[Language], dry: bool) -> Result<()> {
    if dry {
        return Ok(());
    }
    let mut required = BTreeSet::from(["git"]);
    for language in languages {
        match language {
            Language::Node | Language::Web => {
                required.insert("npm");
            }
            Language::Python => {
                ensure!(
                    python_program(dry).is_ok(),
                    "Python publishing requires uv or twine with usable credentials on PATH"
                );
            }
            Language::Kotlin => {
                required.insert("mvn");
            }
            Language::C | Language::Cpp | Language::Swift => {
                required.insert("gh");
            }
            Language::Go => {}
        }
    }
    for tool in required {
        ensure!(
            command_exists(tool),
            "required publishing CLI {tool} is unavailable"
        );
    }
    if languages
        .iter()
        .any(|it| matches!(it, Language::Node | Language::Web))
        && std::env::var_os("ACTIONS_ID_TOKEN_REQUEST_URL").is_none()
    {
        run_required("npm", &["whoami".into()], None).context("npm credentials are unavailable")?;
    }
    if languages
        .iter()
        .any(|it| matches!(it, Language::C | Language::Cpp | Language::Swift))
    {
        run_required("gh", &["auth".into(), "status".into()], None)
            .context("GitHub credentials are unavailable")?;
    }
    if languages.contains(&Language::Python) {
        python_program(dry)?;
    }
    Ok(())
}

fn python_program(dry: bool) -> Result<&'static str> {
    if dry {
        if command_exists("uv") {
            return Ok("uv");
        }
        ensure!(
            command_exists("twine"),
            "Python publishing requires uv or twine on PATH"
        );
        return Ok("twine");
    }
    for program in ["uv", "twine"] {
        if command_exists(program) && python_credentials_available(program) {
            return Ok(program);
        }
    }
    bail!("Python publishing credentials are unavailable for uv or twine")
}

fn python_credentials_available(program: &str) -> bool {
    let variables = match program {
        "uv" => ["UV_PUBLISH_TOKEN", "UV_PUBLISH_PASSWORD"].as_slice(),
        "twine" => ["TWINE_PASSWORD"].as_slice(),
        _ => return false,
    };
    variables
        .iter()
        .any(|name| std::env::var_os(name).is_some())
        || (program == "uv" && std::env::var_os("ACTIONS_ID_TOKEN_REQUEST_URL").is_some())
        || (program == "twine"
            && std::env::home_dir()
                .map(|home| {
                    home.join(".pypirc").is_file() || home.join(".config/pypa/.pypirc").is_file()
                })
                .unwrap_or(false))
}
#[allow(clippy::too_many_arguments)]
fn dispatch(
    repo: &Repo,
    metadata: &Metadata,
    artifacts: &BTreeMap<Language, Vec<PathBuf>>,
    languages: &[Language],
    swift: Option<&str>,
    go: Option<&str>,
    maven_group: &str,
    maven_url: Option<&str>,
    commit: &str,
    dry: bool,
) -> Result<()> {
    let c_files: Vec<PathBuf> = languages
        .iter()
        .filter(|it| matches!(it, Language::C | Language::Cpp))
        .flat_map(|it| artifacts[it].iter().cloned())
        .collect();
    if !c_files.is_empty() {
        github_release(repo, metadata, &c_files, commit, dry)?;
    }
    for &language in languages {
        let files = &artifacts[&language];
        match language {
            Language::Node | Language::Web => {
                for file in files {
                    npm(file, dry)?
                }
            }
            Language::Python => python(files, dry)?,
            Language::Kotlin => maven(
                metadata,
                files,
                maven_group,
                maven_url.context("Maven deployment URL missing")?,
                dry,
            )?,
            Language::C | Language::Cpp => {}
            Language::Swift => {
                github_release(repo, metadata, files, commit, dry)?;
                destination(
                    repo,
                    metadata,
                    files,
                    swift.context("Swift destination missing")?,
                    false,
                    commit,
                    dry,
                )?;
            }
            Language::Go => destination(
                repo,
                metadata,
                files,
                go.context("Go destination missing")?,
                true,
                commit,
                dry,
            )?,
        }
    }
    Ok(())
}
fn npm(file: &Path, dry: bool) -> Result<()> {
    let (package, version) = npm_identity(file)?;
    let versions = npm_versions(&package)?;
    if let Some(integrity) = npm_published_integrity(&package, &version)? {
        ensure!(
            integrity == npm_integrity(file)?,
            "npm package {package}@{version} is already published with different bytes"
        );
        println!("skipping already-published npm package {package}@{version}");
        return Ok(());
    }
    let mut args = vec!["publish".into(), file.display().to_string()];
    if dry {
        args.push("--dry-run".into());
    }
    let requested =
        Version::parse(&version).context("npm package has an invalid semver version")?;
    let tag = if !requested.pre.is_empty() {
        Some("next".to_owned())
    } else if versions
        .iter()
        .filter_map(|it| Version::parse(it).ok())
        .any(|it| it.pre.is_empty() && it > requested)
    {
        Some(format!("release-{}-{}", requested.major, requested.minor))
    } else {
        None
    };
    if let Some(tag) = tag {
        args.extend(["--tag".into(), tag]);
    }
    if !dry
        && (std::env::var_os("NPM_CONFIG_PROVENANCE").is_some_and(|value| value == "true")
            || std::env::var_os("ACTIONS_ID_TOKEN_REQUEST_URL").is_some())
    {
        args.extend(["--provenance".into(), "--access".into(), "public".into()]);
    }
    run_required("npm", &args, None)
}
fn npm_identity(file: &Path) -> Result<(String, String)> {
    let mut archive = tar::Archive::new(GzDecoder::new(File::open(file)?));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.path()?.to_string_lossy() == "package/package.json" {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            let value: Value = serde_json::from_slice(&bytes)?;
            let name = value
                .get("name")
                .and_then(Value::as_str)
                .context("npm package.json has no name")?;
            let version = value
                .get("version")
                .and_then(Value::as_str)
                .context("npm package.json has no version")?;
            return Ok((name.to_owned(), version.to_owned()));
        }
    }
    bail!("{} has no package/package.json", file.display())
}

fn npm_versions(package: &str) -> Result<Vec<String>> {
    let output = Command::new("npm")
        .args(["view", package, "versions", "--json"])
        .output()
        .with_context(|| format!("checking npm package {package}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        ensure!(
            error.contains("404"),
            "npm registry check for {package} failed: {}",
            error.trim()
        );
        return Ok(Vec::new());
    }
    let versions: Value = serde_json::from_slice(&output.stdout)
        .with_context(|| format!("npm registry returned invalid versions for {package}"))?;
    Ok(if let Some(items) = versions.as_array() {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    } else if let Some(version) = versions.as_str() {
        vec![version.to_owned()]
    } else {
        Vec::new()
    })
}

fn npm_published_integrity(package: &str, version: &str) -> Result<Option<String>> {
    let output = Command::new("npm")
        .args([
            "view",
            &format!("{package}@{version}"),
            "dist.integrity",
            "--json",
        ])
        .output()
        .with_context(|| format!("checking npm package {package}@{version}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        ensure!(
            error.contains("404") || error.contains("E404"),
            "npm registry check for {package}@{version} failed: {}",
            error.trim()
        );
        return Ok(None);
    }
    let value: Value = serde_json::from_slice(&output.stdout).with_context(|| {
        format!("npm registry returned invalid integrity for {package}@{version}")
    })?;
    Ok(value.as_str().map(str::to_owned))
}

fn npm_integrity(file: &Path) -> Result<String> {
    use base64::engine::general_purpose::STANDARD;
    Ok(format!(
        "sha512-{}",
        STANDARD.encode(Sha512::digest(fs::read(file)?))
    ))
}
fn python(files: &[PathBuf], dry: bool) -> Result<()> {
    let program = python_program(dry)?;
    if dry && program == "twine" {
        let mut check = vec!["check".into()];
        check.extend(files.iter().map(|it| it.display().to_string()));
        run_required(program, &check, None)?;
        return Ok(());
    }
    let mut args = if program == "uv" {
        vec!["publish".into()]
    } else {
        vec!["upload".into()]
    };
    if dry && program == "uv" {
        args.push("--dry-run".into());
    }
    args.extend(files.iter().map(|it| it.display().to_string()));
    run_required(program, &args, None)
}
fn maven(metadata: &Metadata, files: &[PathBuf], group: &str, url: &str, dry: bool) -> Result<()> {
    let temporary = TempDir::new()?;
    let jar = files
        .iter()
        .find(|file| file.extension().is_some_and(|it| it == "jar"));
    let pom = temporary.path().join("pom.xml");
    if let Some(jar) = jar {
        let bytes = packed_pom(jar)?;
        validate_packed_pom(&bytes, group, &metadata.name, &metadata.version, jar)?;
        fs::write(&pom, bytes)?;
    } else {
        fs::write(&pom, minimal_pom(group, &metadata.name, &metadata.version))?;
    }
    let mut planned = Vec::new();
    for file in files {
        let extension = file
            .extension()
            .and_then(|it| it.to_str())
            .unwrap_or_default();
        ensure!(
            matches!(extension, "jar" | "aar"),
            "unsupported Maven artifact {}",
            file.display()
        );
        if extension == "aar" {
            verify_aar_load(file)?;
        }
        planned.push((file, extension, extension == "aar"));
    }
    if !dry && maven_already_published(url, group, metadata, &planned)? {
        println!(
            "skipping already-published Maven coordinates {group}:{}:{}",
            metadata.name, metadata.version
        );
        return Ok(());
    }
    let primary_index = planned
        .iter()
        .position(|(_, extension, _)| *extension == "jar")
        .unwrap_or(0);
    let (primary, primary_extension, primary_classifier) = planned
        .get(primary_index)
        .copied()
        .context("Maven publishing has no primary artifact")?;
    let attachments: Vec<_> = planned
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != primary_index)
        .map(|(_, item)| *item)
        .collect();
    ensure!(
        attachments
            .iter()
            .all(|(_, extension, classifier)| *extension == "aar" && *classifier),
        "Maven supports at most one packed JAR and one attached Android AAR"
    );
    if dry {
        println!(
            "maven validate {group}:{}:{}, {}",
            metadata.name,
            metadata.version,
            primary.display()
        );
    } else {
        let mut args = vec![
            "deploy:deploy-file".into(),
            format!("-Dfile={}", primary.display()),
            format!("-DartifactId={}", metadata.name),
            format!("-Dversion={}", metadata.version),
            format!("-DgroupId={group}"),
            format!("-Dpackaging={primary_extension}"),
            format!("-DpomFile={}", pom.display()),
        ];
        if primary_classifier {
            args.push("-Dclassifier=android".into());
        }
        if !attachments.is_empty() {
            args.extend([
                format!(
                    "-Dfiles={}",
                    attachments
                        .iter()
                        .map(|(file, _, _)| file.display().to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                format!(
                    "-Dtypes={}",
                    attachments
                        .iter()
                        .map(|(_, extension, _)| *extension)
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                format!(
                    "-Dclassifiers={}",
                    attachments
                        .iter()
                        .map(|(_, _, _)| "android")
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            ]);
        }
        args.extend([format!("-Durl={url}"), "-DrepositoryId=central".into()]);
        if let Some(settings) = maven_settings(&temporary)? {
            args.extend(["-s".into(), settings.display().to_string()]);
        }
        run_required("mvn", &args, None)?;
    }
    Ok(())
}

fn check_maven_preflight(
    metadata: &Metadata,
    files: &[PathBuf],
    group: &str,
    url: &str,
    dry: bool,
) -> Result<()> {
    let mut planned = Vec::new();
    for file in files {
        let extension = file
            .extension()
            .and_then(|it| it.to_str())
            .unwrap_or_default();
        ensure!(
            matches!(extension, "jar" | "aar"),
            "unsupported Maven artifact {}",
            file.display()
        );
        if extension == "aar" {
            verify_aar_load(file)?;
        }
        planned.push((file, extension, extension == "aar"));
    }
    ensure!(!planned.is_empty(), "Kotlin publishing has no artifacts");
    if let Some(jar) = planned
        .iter()
        .find(|(file, extension, _)| *extension == "jar" && file.is_file())
        .map(|(file, _, _)| file.as_path())
    {
        validate_packed_pom(
            &packed_pom(jar)?,
            group,
            &metadata.name,
            &metadata.version,
            jar,
        )?;
    }
    if !dry {
        ensure!(
            maven_credentials_available(),
            "Maven credentials for repositoryId=central are unavailable"
        );
        let _ = maven_already_published(url, group, metadata, &planned)?;
        maven_dns_ownership(group)?;
    }
    Ok(())
}

fn maven_already_published(
    url: &str,
    group: &str,
    metadata: &Metadata,
    planned: &[(&PathBuf, &str, bool)],
) -> Result<bool> {
    let base = format!(
        "{}/{}/{}/{}",
        url.trim_end_matches('/'),
        group.replace('.', "/"),
        metadata.name,
        metadata.version
    );
    let mut paths = vec![format!("{base}/{}-{}.pom", metadata.name, metadata.version)];
    paths.extend(planned.iter().map(|(_, extension, classifier)| {
        let suffix = if *classifier { "-android" } else { "" };
        format!(
            "{base}/{}-{}{}.{}",
            metadata.name, metadata.version, suffix, extension
        )
    }));
    let present = paths
        .iter()
        .map(|path| maven_exists(path))
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        present.iter().any(|present| *present) == present.iter().all(|present| *present),
        "Maven has a partial {}:{}:{} publication",
        group,
        metadata.name,
        metadata.version
    );
    Ok(present.iter().all(|present| *present))
}

fn maven_credentials_available() -> bool {
    maven_credentials().is_some()
}

fn maven_settings_file() -> Option<PathBuf> {
    let path = std::env::home_dir()?.join(".m2/settings.xml");
    let text = fs::read_to_string(&path).ok()?;
    text.contains("<id>central</id>").then_some(path)
}

fn maven_settings(temporary: &TempDir) -> Result<Option<PathBuf>> {
    if maven_settings_file().is_some() {
        return Ok(None);
    }
    let Some(username) = std::env::var_os("MAVEN_USERNAME") else {
        return Ok(None);
    };
    let password = std::env::var_os("MAVEN_PASSWORD")
        .or_else(|| std::env::var_os("MAVEN_TOKEN"))
        .context("Maven password or token is unavailable")?;
    let settings = temporary.path().join("settings.xml");
    fs::write(
        &settings,
        format!(
            "<settings><servers><server><id>central</id><username>{}</username><password>{}</password></server></servers></settings>\n",
            xml_escape(&username.to_string_lossy()),
            xml_escape(&password.to_string_lossy())
        ),
    )?;
    Ok(Some(settings))
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn packed_pom(jar: &Path) -> Result<Vec<u8>> {
    let mut archive = ZipArchive::new(File::open(jar)?)?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.into_owned();
        if name.starts_with("META-INF/maven/") && name.ends_with("/pom.xml") {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            return Ok(bytes);
        }
    }
    bail!("{} has no packed Maven POM", jar.display())
}

fn validate_packed_pom(
    bytes: &[u8],
    group: &str,
    name: &str,
    version: &str,
    jar: &Path,
) -> Result<()> {
    let text = std::str::from_utf8(bytes)
        .with_context(|| format!("{} has a non-UTF-8 Maven POM", jar.display()))?;
    let document = roxmltree::Document::parse(text)
        .with_context(|| format!("{} has an invalid Maven POM", jar.display()))?;
    let root = document.root_element();
    let value = |element: &str| {
        root.children()
            .find(|node| node.is_element() && node.tag_name().name() == element)
            .and_then(|node| node.text())
            .map(str::trim)
    };
    for (element, expected) in [
        ("groupId", group),
        ("artifactId", name),
        ("version", version),
    ] {
        ensure!(
            value(element) == Some(expected),
            "{} Maven POM {element} does not match {expected:?}",
            jar.display()
        );
    }
    Ok(())
}

fn minimal_pom(group: &str, name: &str, version: &str) -> String {
    format!(
        "<project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>{group}</groupId><artifactId>{name}</artifactId><version>{version}</version></project>\n"
    )
}

fn verify_aar_load(path: &Path) -> Result<()> {
    let mut archive = ZipArchive::new(File::open(path)?)?;
    let mut manifest = false;
    let mut classes = false;
    let mut native = false;
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        let name = entry.name()?;
        manifest |= name == "AndroidManifest.xml";
        classes |= name == "classes.jar";
        native |= name.starts_with("jni/") && name.ends_with(".so");
    }
    ensure!(manifest, "{} has no AndroidManifest.xml", path.display());
    ensure!(classes, "{} has no classes.jar", path.display());
    ensure!(native, "{} has no JNI library", path.display());
    Ok(())
}

fn maven_exists(url: &str) -> Result<bool> {
    let output = maven_curl(
        &[
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--range",
            "0-0",
            "--output",
            "/dev/null",
            "--write-out",
            "%{http_code}",
            url,
        ],
        &format!("checking Maven artifact {url}"),
    )?;
    ensure!(
        output.status.success(),
        "Maven artifact check failed for {url}"
    );
    let status = String::from_utf8(output.stdout)?;
    if status.starts_with('2') || status.starts_with('3') {
        Ok(true)
    } else if status == "404" {
        Ok(false)
    } else {
        bail!("Maven artifact check for {url} returned HTTP {status}")
    }
}

fn maven_curl(arguments: &[&str], context: &str) -> Result<std::process::Output> {
    let credentials = maven_credentials();
    let mut command = Command::new("curl");
    command
        .args(["--disable", "--connect-timeout", "30", "--max-time", "600"])
        .args(arguments);
    if credentials.is_some() {
        command.arg("--config").arg("-");
    }
    if let Some((username, password)) = credentials {
        ensure!(
            !username.contains(['\r', '\n']) && !password.contains(['\r', '\n']),
            "Maven credentials contain a newline"
        );
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("{context}: start curl"))?;
        let config = format!(
            "user = \"{}:{}\"\n",
            curl_config_escape(&username),
            curl_config_escape(&password)
        );
        child
            .stdin
            .take()
            .context("curl has no stdin")?
            .write_all(config.as_bytes())?;
        return child
            .wait_with_output()
            .with_context(|| format!("{context}: wait for curl"));
    }
    command.output().with_context(|| context.to_owned())
}

fn maven_credentials() -> Option<(String, String)> {
    let username = std::env::var("MAVEN_USERNAME").ok();
    let password = std::env::var("MAVEN_PASSWORD")
        .ok()
        .or_else(|| std::env::var("MAVEN_TOKEN").ok());
    if let (Some(username), Some(password)) = (username, password) {
        return Some((username, password));
    }
    let path = maven_settings_file()?;
    let text = fs::read_to_string(path).ok()?;
    let document = roxmltree::Document::parse(&text).ok()?;
    let server = document.descendants().find(|node| {
        node.has_tag_name("server")
            && node
                .children()
                .any(|child| child.has_tag_name("id") && child.text() == Some("central"))
    })?;
    let value = |name: &str| {
        server
            .children()
            .find(|child| child.has_tag_name(name))
            .and_then(|child| child.text())
            .and_then(resolve_maven_setting)
    };
    Some((value("username")?, value("password")?))
}

fn resolve_maven_setting(value: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('{') && value.ends_with('}') {
        return None;
    }
    if let Some(name) = value
        .strip_prefix("${env.")
        .and_then(|it| it.strip_suffix('}'))
    {
        return std::env::var(name).ok().filter(|it| !it.is_empty());
    }
    if value.contains("${") || value.contains('}') {
        return None;
    }
    Some(value.to_owned())
}

fn curl_config_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn maven_dns_ownership(group: &str) -> Result<()> {
    let domain = group.split('.').rev().collect::<Vec<_>>().join(".");
    ensure!(
        command_exists("dig"),
        "Maven publishing requires dig to verify DNS ownership"
    );
    let output = Command::new("dig")
        .args(["+short", "TXT", &domain])
        .output()
        .context("checking Maven Central DNS ownership")?;
    ensure!(
        output.status.success() && !output.stdout.is_empty(),
        "no Maven Central DNS TXT ownership record for {domain}"
    );
    Ok(())
}
fn github_release(
    repo: &Repo,
    metadata: &Metadata,
    files: &[PathBuf],
    commit: &str,
    dry: bool,
) -> Result<()> {
    let tag = format!("{}-ffi-v{}", metadata.name, metadata.version);
    let sums = files.iter().any(|file| {
        file.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with("-c.tar.gz") || name.ends_with("-cpp.tar.gz"))
    });
    if dry {
        println!(
            "gh release upload {tag}{}",
            if sums { " SHA256SUMS" } else { "" }
        );
        return Ok(());
    }
    let draft = release_draft(repo, &tag)?;
    let action = if draft.is_some() { "upload" } else { "create" };
    let mut upload = files.to_vec();
    let mut existing_sums = None;
    let temp = if sums || (action == "upload" && files.iter().any(|file| is_swift_archive(file))) {
        let temp = TempDir::new()?;
        let existing = if action == "upload" {
            release_asset_names(repo, &tag)?
        } else {
            BTreeSet::new()
        };
        if action == "upload" {
            for file in files {
                let name = file
                    .file_name()
                    .and_then(|name| name.to_str())
                    .with_context(|| format!("{} has no UTF-8 filename", file.display()))?;
                if existing.contains(name) {
                    let old = download_release_asset(repo, &tag, name, temp.path())?;
                    ensure!(
                        Sha256::digest(fs::read(old)?) == Sha256::digest(fs::read(file)?),
                        "GitHub Release asset {name} already exists with a different checksum"
                    );
                    upload.retain(|item| item != file);
                }
            }
        }
        let sums_path = temp.path().join("SHA256SUMS");
        let mut checksums = BTreeMap::new();
        if sums && action == "upload" && existing.contains("SHA256SUMS") {
            let old = download_release_asset(repo, &tag, "SHA256SUMS", temp.path())?;
            let bytes = fs::read(old)?;
            existing_sums = Some(bytes.clone());
            for line in String::from_utf8(bytes)?.lines() {
                let mut fields = line.split_whitespace();
                if let (Some(hash), Some(name)) = (fields.next(), fields.next()) {
                    checksums.insert(name.to_owned(), hash.to_owned());
                }
            }
        }
        for file in files {
            checksums.insert(
                file.file_name()
                    .context("artifact has no filename")?
                    .to_string_lossy()
                    .into_owned(),
                hex(Sha256::digest(&fs::read(file)?)),
            );
        }
        let text = checksums
            .into_iter()
            .map(|(name, hash)| format!("{hash}  {name}\n"))
            .collect::<String>();
        fs::write(&sums_path, &text)?;
        if sums {
            let same = existing_sums.as_deref() == Some(text.as_bytes());
            if !same {
                upload.push(sums_path);
            }
        }
        Some(temp)
    } else {
        None
    };
    if !upload.is_empty() {
        let mut args = vec!["release".into(), action.into(), tag.clone()];
        if action == "create" {
            args.extend(["--target".into(), commit.into()]);
        }
        args.extend(upload.iter().map(|it| it.display().to_string()));
        if action == "upload" && sums {
            args.push("--clobber".into());
        }
        run_required("gh", &args, Some(&repo.root))?;
    }
    drop(temp);
    if draft == Some(true) || (draft.is_none() && release_draft(repo, &tag)? == Some(true)) {
        run_required(
            "gh",
            &["release".into(), "edit".into(), tag, "--draft=false".into()],
            Some(&repo.root),
        )?;
    }
    Ok(())
}

fn release_draft(repo: &Repo, tag: &str) -> Result<Option<bool>> {
    let output = Command::new("gh")
        .args([
            "release", "view", tag, "--json", "isDraft", "--jq", ".isDraft",
        ])
        .current_dir(&repo.root)
        .output()?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        ensure!(
            error.trim().is_empty()
                || error.contains("404")
                || error.contains("not found")
                || error.contains("Could not resolve"),
            "checking GitHub Release {tag} failed: {}",
            error.trim()
        );
        return Ok(None);
    }
    let value = String::from_utf8(output.stdout)?.trim().to_owned();
    Ok(Some(match value.as_str() {
        "true" => true,
        "false" => false,
        _ => bail!("gh returned an invalid draft state for release {tag}"),
    }))
}

fn is_swift_archive(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".xcframework.zip"))
}

fn release_asset_names(repo: &Repo, tag: &str) -> Result<BTreeSet<String>> {
    let output = Command::new("gh")
        .args([
            "release",
            "view",
            tag,
            "--json",
            "assets",
            "--jq",
            ".assets[].name",
        ])
        .current_dir(&repo.root)
        .output()
        .context("listing GitHub Release assets")?;
    ensure!(
        output.status.success(),
        "listing GitHub Release assets failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

fn download_release_asset(repo: &Repo, tag: &str, name: &str, directory: &Path) -> Result<PathBuf> {
    run_required(
        "gh",
        &[
            "release".into(),
            "download".into(),
            tag.into(),
            "--pattern".into(),
            name.into(),
            "--dir".into(),
            directory.display().to_string(),
        ],
        Some(&repo.root),
    )?;
    let path = directory.join(name);
    ensure!(path.is_file(), "gh did not download release asset {name}");
    Ok(path)
}

fn destination_preflight(
    repo: &Repo,
    metadata: &Metadata,
    files: &[PathBuf],
    remote: &str,
    go: bool,
) -> Result<()> {
    let tag = if go {
        format!("v{}", metadata.version)
    } else {
        metadata.version.clone()
    };
    let output = Command::new("git")
        .args(["ls-remote", "--tags", remote, &format!("refs/tags/{tag}")])
        .current_dir(&repo.root)
        .output()
        .with_context(|| format!("checking destination repository {remote}"))?;
    ensure!(
        output.status.success(),
        "checking destination repository {remote} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    if !String::from_utf8(output.stdout)?.trim().is_empty() && !go {
        let archive = files.first().context("destination has no artifact")?;
        let checksum = hex(Sha256::digest(fs::read(archive)?));
        let temporary = TempDir::new()?;
        ensure_swift_tag_checksum(remote, &tag, &metadata.name, &checksum, temporary.path())?;
    }
    Ok(())
}

fn destination(
    repo: &Repo,
    metadata: &Metadata,
    files: &[PathBuf],
    remote: &str,
    go: bool,
    _commit: &str,
    dry: bool,
) -> Result<()> {
    let temp = TempDir::new()?;
    if dry {
        println!("git push {remote}");
        return Ok(());
    }
    let archive = files.first().context("destination has no artifact")?;
    let tag = if go {
        format!("v{}", metadata.version)
    } else {
        metadata.version.clone()
    };
    let tag_ref = format!("refs/tags/{tag}");
    let existing = Command::new("git")
        .args(["ls-remote", "--tags", remote, &tag_ref])
        .current_dir(&repo.root)
        .output()
        .with_context(|| format!("checking destination repository {remote}"))?;
    ensure!(
        existing.status.success(),
        "checking destination repository {remote} failed: {}",
        String::from_utf8_lossy(&existing.stderr).trim()
    );
    if !String::from_utf8(existing.stdout)?.trim().is_empty() {
        if !go {
            let checksum = hex(Sha256::digest(&fs::read(archive)?));
            ensure_swift_tag_checksum(remote, &tag, &metadata.name, &checksum, temp.path())?;
        }
        println!("skipping already-published destination tag {tag} at {remote}");
        return Ok(());
    }
    let clone = temp.path().join("repo");
    run_required(
        "git",
        &["clone".into(), remote.into(), clone.display().to_string()],
        Some(&repo.root),
    )?;
    for entry in fs::read_dir(&clone)? {
        let entry = entry?;
        if entry.file_name() != ".git" {
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                fs::remove_dir_all(path)?;
            } else {
                fs::remove_file(path)?;
            }
        }
    }
    if go {
        let unpack = temp.path().join("unpack");
        fs::create_dir_all(&unpack)?;
        unpack_tar_safe(archive, &unpack)?;
        copy_tree(&unpack, &clone)?;
        let module = format!(
            "module {}\n",
            go_module_path_for_version(remote, &metadata.version)?
        );
        let go_mod = clone.join("go.mod");
        if go_mod.is_file() {
            let text = fs::read_to_string(&go_mod)?;
            let mut lines: Vec<_> = text.lines().collect();
            if let Some(line) = lines
                .iter_mut()
                .find(|line| line.trim_start().starts_with("module "))
            {
                *line = module.trim_end();
            } else {
                lines.insert(0, module.trim_end());
            }
            fs::write(go_mod, format!("{}\n", lines.join("\n")))?;
        }
    } else {
        unpack_zip_safe(archive, &clone)?;
        let package = clone.join("Package.swift");
        let text = fs::read_to_string(&package).context("Swift package has no Package.swift")?;
        let repository = repo
            .manifest()?
            .root()
            .repository
            .clone()
            .context("Swift publishing needs repository in snek.toml")?;
        let tag = format!("{}-ffi-v{}", metadata.name, metadata.version);
        let url = format!(
            "https://github.com/{repository}/releases/download/{tag}/{}",
            archive
                .file_name()
                .and_then(|it| it.to_str())
                .context("Swift archive name is not UTF-8")?
        );
        let checksum = hex(Sha256::digest(&fs::read(archive)?));
        let old = format!(
            ".binaryTarget(name: \"C_{}\", path: \"{}.xcframework\")",
            metadata.name, metadata.name
        );
        let new = format!(
            ".binaryTarget(name: \"C_{}\", url: \"{url}\", checksum: \"{checksum}\")",
            metadata.name
        );
        ensure!(
            text.contains(&old),
            "Swift Package.swift has no local binary target to publish"
        );
        fs::write(package, text.replace(&old, &new))?;
    }
    let branch = Command::new("git")
        .args([
            "-C",
            clone.to_str().context("destination path is not UTF-8")?,
            "symbolic-ref",
            "--short",
            "HEAD",
        ])
        .output()?;
    let branch = if branch.status.success() {
        String::from_utf8(branch.stdout)?.trim().to_owned()
    } else {
        "main".to_owned()
    };
    run_required(
        "git",
        &[
            "-C".into(),
            clone.display().to_string(),
            "add".into(),
            "--force".into(),
            "--all".into(),
        ],
        None,
    )?;
    run_required(
        "git",
        &[
            "-C".into(),
            clone.display().to_string(),
            "-c".into(),
            "user.name=snek".into(),
            "-c".into(),
            "user.email=snek@localhost".into(),
            "commit".into(),
            "-m".into(),
            format!("Release {}", metadata.version),
        ],
        None,
    )?;
    run_required(
        "git",
        &[
            "-C".into(),
            clone.display().to_string(),
            "tag".into(),
            tag.clone(),
        ],
        None,
    )?;
    run_required(
        "git",
        &[
            "-C".into(),
            clone.display().to_string(),
            "push".into(),
            "--atomic".into(),
            "origin".into(),
            format!("HEAD:refs/heads/{branch}"),
            format!("HEAD:refs/tags/{tag}"),
        ],
        None,
    )
}

fn ensure_swift_tag_checksum(
    remote: &str,
    tag: &str,
    name: &str,
    checksum: &str,
    temporary: &Path,
) -> Result<()> {
    let clone = temporary.join("swift-existing");
    run_required(
        "git",
        &[
            "clone".into(),
            "--quiet".into(),
            remote.into(),
            clone.display().to_string(),
        ],
        None,
    )?;
    let package = Command::new("git")
        .args([
            "-C",
            clone.to_str().context("Swift checkout path is not UTF-8")?,
            "show",
            &format!("{tag}:Package.swift"),
        ])
        .output()
        .context("read existing Swift Package.swift")?;
    ensure!(
        package.status.success(),
        "Swift destination tag {tag} has no Package.swift"
    );
    let text = String::from_utf8(package.stdout)?;
    let marker = format!(".binaryTarget(name: \"C_{name}\"");
    let line = text
        .lines()
        .find(|line| line.contains(&marker))
        .context("Swift destination tag has no binary target")?;
    ensure!(
        line.contains(&format!("checksum: \"{checksum}\"")),
        "Swift destination tag {tag} contains a different XCFramework checksum"
    );
    Ok(())
}

fn go_module_path(remote: &str) -> Result<String> {
    let mut path = remote.trim().trim_end_matches('/').to_owned();
    if let Some(rest) = path.strip_prefix("https://") {
        path = rest.to_owned();
    } else if let Some(rest) = path.strip_prefix("http://") {
        path = rest.to_owned();
    } else if let Some(rest) = path.strip_prefix("git@") {
        path = rest.replace(':', "/");
    } else if let Some(rest) = path.strip_prefix("ssh://") {
        let (authority, rest) = rest
            .split_once('/')
            .context("Go SSH destination has no repository path")?;
        let authority = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        path = format!("{authority}/{rest}");
    } else if let Some(rest) = path.strip_prefix("git+ssh://") {
        let (authority, rest) = rest
            .split_once('/')
            .context("Go SSH destination has no repository path")?;
        let authority = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        path = format!("{authority}/{rest}");
    }
    if let Some(rest) = path.strip_suffix(".git") {
        path = rest.to_owned();
    }
    let parts: Vec<_> = path.split('/').collect();
    ensure!(
        parts.len() >= 3
            && parts.first().is_some_and(|part| part.contains('.'))
            && parts.iter().all(|part| {
                !part.is_empty()
                    && part != &"."
                    && part != &".."
                    && part
                        .chars()
                        .all(|it| it.is_ascii_alphanumeric() || matches!(it, '.' | '-' | '_'))
            }),
        "Go destination {remote} is not a repository import path"
    );
    Ok(path)
}

fn go_module_path_for_version(remote: &str, version: &str) -> Result<String> {
    let path = go_module_path(remote)?;
    let version = Version::parse(version).context("Go package version is not valid semver")?;
    if version.major < 2 {
        ensure!(
            !path.rsplit('/').next().is_some_and(|part| {
                part.strip_prefix('v')
                    .and_then(|it| it.parse::<u64>().ok())
                    .is_some_and(|major| major >= 2)
            }),
            "Go module path {path} has a major suffix incompatible with {version}"
        );
        return Ok(path);
    }
    let suffix = format!("v{}", version.major);
    if let Some(last) = path.rsplit('/').next()
        && let Some(major) = last.strip_prefix('v').and_then(|it| it.parse::<u64>().ok())
    {
        ensure!(
            major == version.major,
            "Go module path {path} has a major suffix incompatible with {version}"
        );
        Ok(path)
    } else {
        Ok(format!("{path}/{suffix}"))
    }
}

fn unpack_tar_safe(archive: &Path, destination: &Path) -> Result<()> {
    let mut archive_reader = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    for entry in archive_reader.entries()? {
        let mut entry = entry?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_pax_global_extensions() || entry_type.is_pax_local_extensions() {
            continue;
        }
        let path = entry.path()?.to_string_lossy().into_owned();
        validate_archive_path(&path, archive)?;
        ensure!(
            entry_type.is_file() || entry_type.is_dir(),
            "{} contains unsupported archive entry {path}",
            archive.display()
        );
        let target = destination.join(&path);
        if entry_type.is_dir() {
            fs::create_dir_all(target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            entry.unpack(target)?;
        }
    }
    Ok(())
}

fn unpack_zip_safe(archive: &Path, destination: &Path) -> Result<()> {
    let mut zip = ZipArchive::new(File::open(archive)?)?;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let path = entry.name()?.to_string();
        validate_archive_path(&path, archive)?;
        ensure!(
            entry.is_file() || entry.is_dir(),
            "{} contains unsupported archive entry {path}",
            archive.display()
        );
        if entry.is_dir() {
            fs::create_dir_all(destination.join(&path))?;
        } else {
            let target = destination.join(&path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut output = File::create(target)?;
            std::io::copy(&mut entry, &mut output)?;
        }
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&dest)?;
            copy_tree(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}
fn source_tag(root: &Path, name: &str, version: &str, commit: &str) -> Result<()> {
    let missing = source_tag_check(root, name, version, commit)?;
    if !missing {
        return Ok(());
    }
    let tag = format!("{name}-ffi-v{version}");
    run_required(
        "git",
        &[
            "push".into(),
            "origin".into(),
            format!("{commit}:refs/tags/{tag}"),
        ],
        Some(root),
    )
}

fn source_reservation(root: &Path, name: &str, version: &str, commit: &str) -> Result<()> {
    let reference = format!("refs/snek/ffi-pending/{name}-v{version}");
    let remote = git(root, &["ls-remote", "origin", &reference])?;
    if let Some(existing) = remote.split_once('\t').map(|(sha, _)| sha) {
        ensure!(
            existing == commit,
            "release reservation {reference} already points to {existing}, expected {commit}"
        );
        return Ok(());
    }
    run_required(
        "git",
        &[
            "push".into(),
            "origin".into(),
            format!("{commit}:{reference}"),
        ],
        Some(root),
    )
}

fn source_reservation_clear(root: &Path, name: &str, version: &str) -> Result<()> {
    let reference = format!("refs/snek/ffi-pending/{name}-v{version}");
    run_required(
        "git",
        &["push".into(), "origin".into(), format!(":{reference}")],
        Some(root),
    )
}

fn source_tag_check(root: &Path, name: &str, version: &str, commit: &str) -> Result<bool> {
    let tag = format!("{name}-ffi-v{version}");
    if let Ok(existing) = git(
        root,
        &[
            "rev-parse",
            "--verify",
            &format!("refs/tags/{tag}^{{commit}}"),
        ],
    ) {
        ensure!(
            existing == commit,
            "tag {tag} already points to {existing}, expected {commit}"
        );
    }
    let remote = git(
        root,
        &[
            "ls-remote",
            "--tags",
            "origin",
            &tag,
            &format!("{tag}^{{}}"),
        ],
    )?;
    let mut remote_sha = None;
    for line in remote.lines() {
        let Some((sha, reference)) = line.split_once('\t') else {
            continue;
        };
        if reference == format!("refs/tags/{tag}^{{}}")
            || (reference == format!("refs/tags/{tag}") && remote_sha.is_none())
        {
            remote_sha = Some(sha);
        }
    }
    if let Some(existing) = remote_sha {
        ensure!(
            existing == commit,
            "remote tag {tag} already points to {existing}, expected {commit}"
        );
        return Ok(false);
    }
    Ok(true)
}
fn incompatible(old: &Version, new: &Version) -> bool {
    let series = |v: &Version| match (v.major, v.minor) {
        (0, 0) => (0, 0, v.patch),
        (0, minor) => (0, minor, 0),
        (major, _) => (major, 0, 0),
    };
    new > old && series(new) != series(old)
}
fn relative(root: &Path, path: &Path) -> Result<String> {
    Ok(path
        .strip_prefix(root)?
        .to_string_lossy()
        .replace('\\', "/"))
}
fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).current_dir(root).output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
fn command_exists(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|value| std::env::split_paths(&value).any(|path| path.join(name).is_file()))
        .unwrap_or(false)
}
fn run_required(program: &str, args: &[String], cwd: Option<&Path>) -> Result<()> {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let status = command
        .status()
        .with_context(|| format!("required publishing CLI {program} is unavailable"))?;
    ensure!(status.success(), "{program} failed with {status}");
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Write;

    fn git_test(root: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(args)
            .current_dir(root)
            .output()
            .expect("start git");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .expect("git output")
            .trim()
            .to_owned()
    }

    #[test]
    fn baseline_rejects_links_only_in_published_trees() {
        let repo = TempDir::new().unwrap();
        let root = repo.path();
        git_test(root, &["init", "-q"]);
        let archive = || {
            git_test(root, &["add", "."]);
            git_test(root, &["commit", "-qm", "baseline"]);
            archive_at(root, "HEAD", Path::new("ffi"))
        };
        let add_link = |name: &str| {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink("../../elsewhere", path).unwrap();
        };
        add_link(".claude/skills/antt");
        let clean = archive().expect("unrelated symlink");
        assert!(
            clean
                .path()
                .join(".claude/skills/antt")
                .symlink_metadata()
                .is_err()
        );
        fs::write(root.join("snek.toml"), "crates = [\"foo-*\"]\n").unwrap();
        add_link("foo-bar/link");
        let error = archive().unwrap_err().to_string();
        assert!(
            error.contains("unsupported symlink foo-bar/link"),
            "{error}"
        );
        fs::remove_file(root.join("foo-bar/link")).unwrap();
        for (directory, link) in [
            ("rattle", "rattle/demo/link"),
            ("rattle", "ffi/link"),
            ("other/crates", "other/crates/demo/link"),
        ] {
            fs::write(
                root.join("snek.toml"),
                format!("crates = [{:?}]", format!("{directory}/*")),
            )
            .unwrap();
            add_link(link);
            let error = archive().unwrap_err().to_string();
            assert!(
                error.contains(&format!("unsupported symlink {link}")),
                "{error}"
            );
            fs::remove_file(root.join(link)).unwrap();
        }
    }

    #[test]
    fn artifact_suffixes_cover_npm_packages() {
        assert!(matches_artifact(Language::C, "demo-1.0.0-c.tar.gz"));
        assert!(matches_artifact(
            Language::Python,
            "demo-1.0.0-cp311-abi3-linux.whl"
        ));
        assert!(matches_artifact(Language::Web, "demo-web-1.0.0.tgz"));
        assert!(matches_artifact(Language::Node, "demo-web-1.0.0.tgz"));
        assert!(matches_artifact(Language::Web, "demo-web-1.0.0.tgz"));
    }

    #[test]
    fn semver_series_matches_registry_rules() {
        let v = |value: &str| Version::parse(value).unwrap();
        assert!(!incompatible(&v("0.2.1"), &v("0.2.2")));
        assert!(incompatible(&v("0.2.1"), &v("0.3.0")));
        assert!(incompatible(&v("1.2.1"), &v("2.0.0")));
    }

    #[test]
    fn ceilings_tighten() {
        assert!(Level::None.is_within(Ceiling::Fix));
        assert!(!Level::Additive.is_within(Ceiling::Fix));
        assert!(Level::Additive.is_within(Ceiling::Additive));
        assert!(!Level::Breaking.is_within(Ceiling::Additive));
    }

    #[test]
    fn baseline_discovery_accepts_lightweight_and_annotated_tags() {
        let root = tempfile::tempdir().expect("temporary checkout");
        fs::write(root.path().join("file"), "release").expect("write file");
        git_test(root.path(), &["init", "-q"]);
        git_test(root.path(), &["add", "."]);
        git_test(root.path(), &["commit", "-qm", "release"]);
        let bare = tempfile::tempdir().expect("bare remote");
        git_test(bare.path(), &["init", "--bare", "-q"]);
        git_test(
            root.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        git_test(root.path(), &["push", "-q", "origin", "HEAD"]);
        git_test(root.path(), &["tag", "demo-ffi-v1.0.0"]);
        git_test(root.path(), &["push", "-q", "origin", "demo-ffi-v1.0.0"]);
        let found = discover_baseline(root.path(), "demo", "1.1.0", None, false)
            .expect("discover baseline");
        assert_eq!(found.as_deref(), Some("demo-ffi-v1.0.0"));
        git_test(
            root.path(),
            &["tag", "-a", "demo-ffi-v1.0.1", "-m", "annotated"],
        );
        git_test(root.path(), &["push", "-q", "origin", "demo-ffi-v1.0.1"]);
        let found = discover_baseline(root.path(), "demo", "1.1.0", None, false)
            .expect("discover annotated baseline");
        assert_eq!(found.as_deref(), Some("demo-ffi-v1.0.1"));
        git_test(root.path(), &["tag", "-d", "demo-ffi-v1.0.0"]);
        git_test(root.path(), &["tag", "-d", "demo-ffi-v1.0.1"]);
        assert!(discover_baseline(root.path(), "demo", "1.1.0", None, false).is_err());
        assert!(discover_baseline(root.path(), "demo", "1.1.0", None, true).is_err());
    }

    #[test]
    fn source_tag_pushes_a_missing_remote_tag() {
        let root = tempfile::tempdir().expect("temporary checkout");
        fs::write(root.path().join("file"), "release").expect("write file");
        git_test(root.path(), &["init", "-q"]);
        git_test(root.path(), &["add", "."]);
        git_test(root.path(), &["commit", "-qm", "release", "--allow-empty"]);
        let commit = git_test(root.path(), &["rev-parse", "HEAD"]);
        let bare = tempfile::tempdir().expect("bare remote");
        git_test(bare.path(), &["init", "--bare", "-q"]);
        git_test(
            root.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        git_test(root.path(), &["push", "-q", "origin", "HEAD"]);
        source_tag(
            root.path(),
            "demo",
            "1.0.0",
            &git_test(root.path(), &["rev-parse", "HEAD"]),
        )
        .expect("push source tag");
        let remote = git_test(root.path(), &["ls-remote", "--tags", "origin"]);
        assert!(remote.contains("refs/tags/demo-ffi-v1.0.0"));
        assert_eq!(git_test(root.path(), &["rev-parse", "HEAD"]), commit);
    }

    #[test]
    fn wheel_record_and_attestation_are_verified_together() {
        let dir = tempfile::tempdir().expect("temporary archive");
        let path = dir.path().join("demo-1.0.0-cp311.whl");
        let mut writer = zip::ZipWriter::new(File::create(&path).expect("create wheel"));
        let options = zip::write::SimpleFileOptions::default();
        let body = b"body";
        writer
            .start_file("demo/file.py", options)
            .expect("wheel file");
        writer.write_all(body).expect("wheel body");
        let digest = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(snek::Digest::of(body).as_bytes());
        let repo = Repo::find().expect("repo");
        let library =
            pack::read_library(&repo.root.join("ffi"), &[Language::Python]).expect("library");
        let inputs = pack::mir_inputs(
            &repo,
            &repo.manifest().expect("manifest"),
            &library,
            &[Language::Python],
        )
        .expect("Python MIR");
        let attestation = serde_json::json!({
            "name": library.name, "version": "1.0.0", "source_commit": "commit",
            "mir": inputs.all, "targets": ["linux-x64"],
            "files": {"demo/file.py": snek::Digest::of(body).to_string()}
        })
        .to_string();
        let attestation_digest = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(snek::Digest::of(attestation.as_bytes()).as_bytes());
        let record = format!(
            "demo/file.py,sha256={digest},{}\ndemo-1.0.0.dist-info/snek-ffi.json,sha256={attestation_digest},{}\ndemo-1.0.0.dist-info/RECORD,,\n",
            body.len(),
            attestation.len()
        );
        writer
            .start_file("demo-1.0.0.dist-info/snek-ffi.json", options)
            .expect("attestation");
        writer
            .write_all(attestation.as_bytes())
            .expect("attestation body");
        writer
            .start_file("demo-1.0.0.dist-info/RECORD", options)
            .expect("record");
        writer.write_all(record.as_bytes()).expect("record body");
        writer.finish().expect("finish wheel");
        verify_artifact(&path, &library.name, "1.0.0", "commit", &inputs.all)
            .expect("verify wheel");
    }

    #[test]
    fn duplicate_tar_paths_are_rejected_before_attestation() {
        let dir = tempfile::tempdir().expect("temporary archive");
        let path = dir.path().join("demo-1.0.0-go.tar.gz");
        let gzip = flate2::write::GzEncoder::new(
            File::create(&path).expect("create archive"),
            flate2::Compression::fast(),
        );
        let mut archive = tar::Builder::new(gzip);
        for _ in 0..2 {
            let mut header = tar::Header::new_gnu();
            header.set_mode(0o644);
            header.set_size(1);
            archive
                .append_data(&mut header, "duplicate", &b"x"[..])
                .expect("append duplicate");
        }
        archive
            .into_inner()
            .expect("finish tar")
            .finish()
            .expect("finish gzip");
        let error = verify_artifact(&path, "demo", "1.0.0", "commit", &BTreeMap::new())
            .expect_err("duplicate path");
        assert!(error.to_string().contains("duplicate archive path"));
    }

    #[test]
    fn duplicate_zip_paths_are_rejected_before_attestation() {
        let dir = tempfile::tempdir().expect("temporary archive");
        let path = dir.path().join("demo-1.0.0.whl");
        let mut archive = zip::ZipWriter::new(File::create(&path).expect("create archive"));
        let options = zip::write::SimpleFileOptions::default();
        archive
            .start_file("duplicate1", options)
            .expect("first path");
        archive.write_all(b"first").expect("first bytes");
        archive
            .start_file("duplicate2", options)
            .expect("second path");
        archive.write_all(b"second").expect("second bytes");
        archive.finish().expect("finish archive");
        let mut bytes = std::fs::read(&path).expect("read archive");
        for index in 0..bytes.len().saturating_sub(b"duplicate2".len()) {
            if &bytes[index..index + b"duplicate2".len()] == b"duplicate2" {
                bytes[index..index + b"duplicate2".len()].copy_from_slice(b"duplicate1");
            }
        }
        std::fs::write(&path, bytes).expect("rewrite duplicate path");
        let error = verify_artifact(&path, "demo", "1.0.0", "commit", &BTreeMap::new())
            .expect_err("duplicate path");
        assert!(error.to_string().contains("duplicate archive path"));
    }

    #[test]
    fn destination_import_paths_are_normalized() {
        assert_eq!(
            go_module_path("https://github.com/kixel-ai/demo.git").unwrap(),
            "github.com/kixel-ai/demo"
        );
        assert_eq!(
            go_module_path("git@github.com:kixel-ai/demo.git").unwrap(),
            "github.com/kixel-ai/demo"
        );
        assert_eq!(
            go_module_path("ssh://git@github.com/kixel-ai/demo.git").unwrap(),
            "github.com/kixel-ai/demo"
        );
        assert_eq!(
            go_module_path_for_version("https://github.com/kixel-ai/demo.git", "2.1.0").unwrap(),
            "github.com/kixel-ai/demo/v2"
        );
        assert_eq!(
            go_module_path_for_version("https://github.com/kixel-ai/video-go.git", "2.1.0")
                .unwrap(),
            "github.com/kixel-ai/video-go/v2"
        );
        assert!(go_module_path("./demo").is_err());
    }

    #[test]
    fn phase_gates_refuse_interface_and_api_breaks() {
        let ceiling = |level: &str| {
            let release: Release =
                toml::from_str(&format!("[policy]\ndemo = \"{level}\"")).expect("policy");
            active_ceiling(&release, "demo", None, None, false).expect("configured ceiling")
        };
        assert!(Level::None.is_within(ceiling("fix")));
        assert!(!Level::Additive.is_within(ceiling("fix")));
        assert!(!Level::Breaking.is_within(ceiling("fix")));
        let ceiling = ceiling("additive");
        assert!(Level::Additive.is_within(ceiling));
        assert!(!Level::Breaking.is_within(ceiling));

        let mut checkout = std::env::current_dir().expect("current directory");
        while !checkout.join("rattle/boundary/mir/rpkg.sha256").is_file() {
            checkout = checkout.parent().expect("repository root").to_owned();
        }
        let package =
            rattle_ir::proof::package(&checkout.join("rattle/boundary")).expect("boundary package");
        let exported = package
            .interface
            .functions
            .keys()
            .next()
            .expect("exported function")
            .clone();
        let mut interface_break = package.clone();
        interface_break
            .interface
            .functions
            .remove(&exported)
            .expect("remove exported function");
        let of = |package, exports| Exported {
            package,
            exports,
            refused: &[],
            zeroed: &[],
        };
        let only = std::slice::from_ref(&exported);
        let report = snek_semver::diff_releases(
            Callers::Foreign(Arguments::Positional),
            of(&package, only),
            of(&interface_break, &[]),
        );
        assert!(
            !report.breaks.is_empty(),
            "exported Interface break was missed"
        );
        assert!(!Level::Breaking.is_within(ceiling));

        let hidden = package
            .interface
            .functions
            .keys()
            .nth(1)
            .expect("internal function")
            .clone();
        let mut internal_change = package.clone();
        let signature = internal_change
            .interface
            .functions
            .get_mut(&hidden)
            .expect("internal signature");
        signature.is_total = !signature.is_total;
        let report = snek_semver::diff_releases(
            Callers::Foreign(Arguments::Positional),
            of(&package, only),
            of(&internal_change, only),
        );
        assert!(
            report.breaks.is_empty(),
            "unexported change gated the release"
        );
        assert!(!report.notes.is_empty(), "unexported change was not noted");

        let old_text =
            fs::read_to_string(checkout.join("rattle/slab/api.json")).expect("slab API lock");
        let mut changed: Value = serde_json::from_str(&old_text).expect("API JSON");
        changed["api"]["functions"]
            .as_array_mut()
            .expect("functions")
            .pop()
            .expect("API function");
        let old = Lock::read(&old_text).expect("old API lock");
        let new = Lock::read(&serde_json::to_string(&changed).expect("changed API lock"))
            .expect("new API lock");
        assert!(
            !old.changes(&new, &[lock::Language::C])
                .expect("API diff")
                .breaks
                .is_empty()
        );
        assert!(!Level::Breaking.is_within(ceiling));
    }

    #[test]
    fn stale_mir_digest_is_refused_before_publication() {
        let root = tempfile::tempdir().expect("temporary root");
        fs::write(root.path().join("snek.toml"), "[release]\n").expect("root manifest");
        let mir = root.path().join("rattle/demo/mir");
        fs::create_dir_all(&mir).expect("mir folder");
        fs::write(mir.join("rpkg.sha256"), b"current").expect("mir digest");
        let repo = Repo::at(root.path().to_owned()).expect("repo");
        let manifest = repo.manifest().expect("manifest");
        let metadata = Metadata {
            schema: 1,
            name: "demo".into(),
            cargo_name: "demo".into(),
            version: "1.0.0".into(),
            source_commit: "commit".into(),
            rattle_commit: "rattle".into(),
            mir: BTreeMap::from([("demo".into(), snek::Digest::of(b"stale").to_string())]),
            artifacts: Vec::new(),
        };
        let required = BTreeMap::from([("demo".into(), snek::Digest::of(b"current").to_string())]);
        let error = verify_mir(&repo, &manifest, &metadata, &required).expect_err("stale MIR");
        assert!(
            error
                .to_string()
                .contains("differs from the current committed")
        );
    }

    #[test]
    fn maven_settings_placeholders_are_never_sent_as_credentials() {
        assert_eq!(resolve_maven_setting("${env.MAVEN_TOKEN}"), None);
        assert_eq!(resolve_maven_setting("{encrypted}"), None);
        assert_eq!(resolve_maven_setting("${settings.token}"), None);
        assert_eq!(resolve_maven_setting("token"), Some("token".into()));
    }

    #[test]
    fn destinations_commit_and_tag_go_and_swift_packages() {
        let root = tempfile::tempdir().expect("temporary root");
        fs::write(
            root.path().join("snek.toml"),
            "repository = \"kixel-ai/snek\"\n[release]\n",
        )
        .expect("root manifest");
        fs::create_dir(root.path().join("rattle")).expect("rattle folder");
        git_test(root.path(), &["init", "-q"]);

        let make_remote = |name: &str| {
            let remote = tempfile::tempdir().expect("bare remote");
            git_test(remote.path(), &["init", "--bare", "-q"]);
            let import = root.path().join("github.com/kixel-ai");
            fs::create_dir_all(&import).expect("import path");
            std::os::unix::fs::symlink(remote.path(), import.join(format!("{name}.git")))
                .expect("import symlink");
            (remote, format!("github.com/kixel-ai/{name}.git"))
        };
        let (go_remote, go_url) = make_remote("demo-go");
        let (swift_remote, swift_url) = make_remote("demo-swift");
        let files = tempfile::tempdir().expect("artifacts");
        let go_archive = files.path().join("demo-1.0.0-go.tar.gz");
        let gzip = flate2::write::GzEncoder::new(
            File::create(&go_archive).expect("go archive"),
            flate2::Compression::best(),
        );
        let mut tar = tar::Builder::new(gzip);
        let go_mod = b"module old.example/demo\n\ngo 1.22\n";
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_size(go_mod.len() as u64);
        tar.append_data(&mut header, "go.mod", &go_mod[..])
            .expect("go.mod");
        tar.into_inner().expect("go tar").finish().expect("go gzip");

        let swift_archive = files.path().join("demo-1.0.0.xcframework.zip");
        let mut zip = zip::ZipWriter::new(File::create(&swift_archive).expect("swift archive"));
        let options = zip::write::SimpleFileOptions::default();
        let package = "// swift-tools-version: 5.9\n.binaryTarget(name: \"C_demo\", path: \"demo.xcframework\")\n";
        zip.start_file("Package.swift", options)
            .expect("Package.swift");
        zip.write_all(package.as_bytes())
            .expect("Package.swift body");
        zip.finish().expect("swift zip");

        let repo = Repo::at(root.path().to_owned()).expect("repo");
        let metadata = Metadata {
            schema: 1,
            name: "demo".into(),
            cargo_name: "demo".into(),
            version: "1.0.0".into(),
            source_commit: "commit".into(),
            rattle_commit: "rattle".into(),
            mir: BTreeMap::new(),
            artifacts: Vec::new(),
        };
        destination(
            &repo,
            &metadata,
            &[go_archive],
            &go_url,
            true,
            "commit",
            false,
        )
        .expect("publish Go destination");
        let go_mod = git_test(
            go_remote.path(),
            &["--git-dir", ".", "show", "v1.0.0:go.mod"],
        );
        assert!(go_mod.starts_with("module github.com/kixel-ai/demo-go\n"));

        destination(
            &repo,
            &metadata,
            &[swift_archive],
            &swift_url,
            false,
            "commit",
            false,
        )
        .expect("publish Swift destination");
        let swift = git_test(
            swift_remote.path(),
            &["--git-dir", ".", "show", "1.0.0:Package.swift"],
        );
        assert!(swift.contains("releases/download/demo-ffi-v1.0.0/demo-1.0.0.xcframework.zip"));
        assert!(swift.contains(&hex(Sha256::digest(
            fs::read(files.path().join("demo-1.0.0.xcframework.zip")).expect("swift bytes")
        ))));
    }

    /// A repository with a library that lists `session_edge`, which `moq_session` proves and exports for it.
    fn library(session: impl Fn(&mut toml::Table), listed: &str) -> Library {
        let root = tempfile::tempdir().expect("temporary root");
        let mut checkout = std::env::current_dir().expect("current directory");
        while !checkout.join("rattle/moq_session").is_dir() {
            checkout = checkout.parent().expect("repository root").to_owned();
        }
        fs::write(root.path().join("snek.toml"), "repository = \"a/b\"\n").expect("root");
        for name in ["moq_session", "session_edge", "other"] {
            fs::create_dir_all(root.path().join("rattle").join(name)).expect("crate");
        }
        let read = |name: &str| -> toml::Table {
            let path = checkout.join("rattle").join(name).join("snek.toml");
            fs::read_to_string(path)
                .expect("manifest")
                .parse()
                .expect("TOML")
        };
        let mut own = read("moq_session");
        session(&mut own);
        let write = |name: &str, text: &str| {
            fs::write(root.path().join("rattle").join(name), text).expect("manifest");
        };
        write("moq_session/snek.toml", &own.to_string());
        write("session_edge/snek.toml", "");
        // It gives its package the name of another crate.
        write(
            "other/snek.toml",
            "[rs]\npackage = \"moq_session\"\nexports = []",
        );
        fs::create_dir(root.path().join("rattle/moq_session/mir")).expect("mir");
        write("moq_session/mir/rpkg.sha256", "");
        let folder = root.path().join("both");
        fs::create_dir(&folder).expect("library");
        fs::write(
            folder.join("library.toml"),
            format!("name = \"both\"\n{listed}"),
        )
        .expect("library.toml");
        let library = Library::baseline(&folder, &|_| {
            rattle_ir::proof::package(&checkout.join("rattle/moq_session"))
        });
        let library = library.expect("library");
        // The folders have to outlive the refusals that are read of them.
        std::mem::forget(root);
        library
    }

    const EDGE: &str = "session_edge::impl-Stream::serial";
    const BOTH: &str =
        "[[crates]]\ncrate = \"session_edge\"\n[[crates]]\ncrate = \"moq_session\"\n";

    #[test]
    fn a_driver_facade_can_be_published() {
        let mut checkout = std::env::current_dir().expect("current directory");
        while !checkout.join("rattle/courier").exists() {
            checkout = checkout.parent().expect("repository root").to_owned();
        }
        let library = pack::read_library(&checkout.join("rattle/courier"), &[Language::C]);
        assert_eq!(library.expect("a facade has no [rs]").name, "courier");
    }

    #[test]
    fn an_unchanged_library_changes_nothing() {
        let same = || library(|_| (), BOTH);
        let old = same();
        // The export is in the module of its own crate, whichever crate lists it.
        assert!(old.modules()[0].exports.contains(&EDGE.to_owned()));
        assert_eq!(
            compare(old, same(), &[Language::Python]).unwrap(),
            Level::None
        );
        let refuse = |key: &str| {
            let table = format!("{key} = [\"{EDGE}\"]")
                .parse::<toml::Table>()
                .unwrap();
            library(
                |it| drop(it.insert("ffi".into(), table.clone().into())),
                BOTH,
            )
        };
        for key in ["refused", "refused-by-python"] {
            let level = compare(refuse(key), refuse(key), &[Language::Python]).unwrap();
            assert_eq!(level, Level::None, "{key}");
        }
        // One language losing an export is a break, whatever the others keep.
        let both = [Language::Python, Language::Kotlin];
        let level = compare(same(), refuse("refused-by-python"), &both).unwrap();
        assert_eq!(level, Level::Breaking);
        let level = compare(same(), refuse("refused-by-python"), &both[1..]).unwrap();
        assert_eq!(level, Level::None);
    }

    /// `RefUnwindSafe` is only Rust's, so a private `Mutex` in place of bytes breaks nothing here.
    #[test]
    fn a_private_cell_breaks_only_rust() {
        let mut checkout = std::env::current_dir().expect("current directory");
        while !checkout.join("rattle/boundary/mir/rpkg.sha256").is_file() {
            checkout = checkout.parent().expect("repository root").to_owned();
        }
        let folder = checkout.join("rattle/boundary");
        let library = |of: &str| {
            let library = Library::baseline(&folder, &|folder| {
                let mut package = rattle_ir::proof::package(folder)?;
                let own = package.program.definitions[&format!("boundary::owned::{of}")].clone();
                let journal = "boundary::owned::Journal".to_owned();
                package.program.definitions.insert(journal, own);
                Ok(package)
            });
            library.expect("library")
        };
        for language in [
            Language::C,
            Language::Python,
            Language::Kotlin,
            Language::Node,
        ] {
            let level = compare(library("Journal"), library("Vault"), &[language]).unwrap();
            assert_eq!(level, Level::None, "{language:?}");
        }
        // The same change, of an export that each of them has.
        let exports = ["boundary::owned::impl-Journal::new".to_owned()];
        let refused = snek_ffi::refused_for_library(&library("Journal"), Caller::C).unwrap();
        assert!(!refused.contains(&exports[0]));
        let (old, new) = (library("Journal"), library("Vault"));
        let (old, new) = (old.into_package(), new.into_package());
        let of = |package| Exported {
            package,
            exports: &exports,
            refused: &[],
            zeroed: &[],
        };
        let report = snek_semver::diff_releases(Callers::Rust, of(&old), of(&new));
        assert_eq!(report.breaks.len(), 1);
        assert_eq!(report.breaks[0].reason, "lost RefUnwindSafe");
    }

    #[test]
    fn a_library_calls_a_type_differently() {
        let named = |name: &str| {
            let types = format!("\"session_edge::Stream\" = \"{name}\"");
            let types: toml::Table = types.parse().unwrap();
            library(
                |it| {
                    let rs = it["rs"].as_table_mut().expect("[rs]");
                    rs.insert("types".into(), types.clone().into());
                },
                BOTH,
            )
        };
        let plain = || library(|_| (), BOTH);
        for (old, new, level) in [
            (named("Flow"), named("Flow"), Level::None),
            (named("Stream"), plain(), Level::None),
            (plain(), named("Flow"), Level::Breaking),
            (named("Flow"), named("Pipe"), Level::Breaking),
        ] {
            assert_eq!(compare(old, new, &[Language::Kotlin]).unwrap(), level);
        }
    }

    #[test]
    fn a_library_loses_a_crate_or_an_export_of_one_without_a_proof() {
        let less = library(
            |_| (),
            "[[crates]]\ncrate = \"moq_session\"\nexports = [\"moq_session::*\"]\n",
        );
        let level = compare(library(|_| (), BOTH), less, &[Language::Python]).unwrap();
        assert_eq!(level, Level::Breaking);
        let dropped = library(
            |it| {
                let exports = it["rs"]["exports"].as_array_mut().expect("exports");
                exports.retain(|it| it.as_str() != Some(EDGE));
            },
            BOTH,
        );
        assert_eq!(
            compare(dropped, library(|_| (), BOTH), &[Language::Python]).unwrap(),
            Level::Additive
        );
        let dropped = library(
            |it| {
                let exports = it["rs"]["exports"].as_array_mut().expect("exports");
                exports.retain(|it| it.as_str() != Some(EDGE));
            },
            BOTH,
        );
        assert_eq!(
            compare(library(|_| (), BOTH), dropped, &[Language::Python]).unwrap(),
            Level::Breaking
        );
    }

    #[test]
    fn packed_maven_pom_coordinates_are_checked() {
        let pom = br#"<project><groupId>ai.kixel</groupId><artifactId>demo</artifactId><version>1.0.0</version></project>"#;
        validate_packed_pom(pom, "ai.kixel", "demo", "1.0.0", Path::new("demo.jar"))
            .expect("matching Maven POM");
        assert!(
            validate_packed_pom(pom, "dev.moq", "demo", "1.0.0", Path::new("demo.jar")).is_err()
        );
    }

    #[test]
    fn maven_metadata_detects_prior_versions() {
        let version = Version::parse("1.1.0").unwrap();
        assert!(maven_metadata_has_prior(
            "<versions><version>1.0.0</version><version>1.1.0</version></versions>",
            &version
        ));
        assert!(!maven_metadata_has_prior(
            "<versions><version>1.1.0</version></versions>",
            &version
        ));
    }

    #[test]
    fn full_target_sets_reject_partial_packs() {
        let mut c = expected_targets(Language::C);
        assert_eq!(c.len(), 10);
        c.remove("linux-x64");
        assert_ne!(c, expected_targets(Language::C));
        assert!(expected_targets(Language::Web).is_empty());
    }
}
