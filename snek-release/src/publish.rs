//! Publish a release batch, then tag and release it.

use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::NamedTempFile;

use crate::archive;
use crate::detect;
use crate::git;
use crate::index::{self, Index};
use crate::order;
use crate::plan::CheckedPlan;
use crate::rattle;
use crate::scope::Scope;
use crate::workspace::{Ceiling, Crate, PathDependency, Workspace};

const VISIBLE_TIMEOUT: Duration = Duration::from_secs(600);
const POLL_MAX: Duration = Duration::from_secs(30);

pub struct Options<'a> {
    pub manifest: Option<&'a Path>,
    pub index: &'a Index,
    pub commit: Option<&'a str>,
    pub batch: &'a [String],
    pub archive: Option<&'a Path>,
    pub dry_run: bool,
    pub no_check: bool,
    pub max: Option<Ceiling>,
}

pub fn publish(options: Options<'_>) -> Result<()> {
    let here = Workspace::load(options.manifest)?;
    let root = git::toplevel(&here.root)?;
    let relative = crate::workspace::strip_prefix(&here.root, &root)
        .context("the workspace is outside its repository")?
        .to_path_buf();
    let commit = git::commit(&root, options.commit.unwrap_or("HEAD"))?;
    let clean = git::git(&root, &["status", "--porcelain"])?.is_empty();
    // An ignored file of this checkout could be in a given archive and in the one that it is compared with, so that needs its own.
    let is_here = clean && git::commit(&root, "HEAD")? == commit;
    let checkout = if is_here && options.archive.is_none() {
        None
    } else {
        Some(git::Checkout::worktree(&root, &commit)?)
    };
    let manifest = checkout.as_ref().map_or_else(
        || here.root.join("Cargo.toml"),
        |it| it.dir().join(&relative).join("Cargo.toml"),
    );
    let workspace = Workspace::load(Some(&manifest))?;
    let explicit = parse_batch(&workspace, options.batch)?;
    let resume = resume_indexed_tags(&workspace, options.index, &root, &commit, options.dry_run)?;
    let allow_missing_tags = resume
        .iter()
        .map(|(name, (version, _))| (name.clone(), version.clone()))
        .collect();
    let plan = crate::plan::with_options(
        Some(&manifest),
        options.index,
        &Scope::Workspace,
        crate::api::Checks::All,
        false,
        !options.no_check,
        options.max,
        allow_missing_tags,
    )?
    .enforce(!options.no_check, options.max)?;
    release(
        &options, &plan, &workspace, &root, &commit, &resume, explicit,
    )
}

/// Publish what `plan` has of `workspace`, which is a checkout of `commit`, and what `resume` found half done.
fn release(
    options: &Options<'_>,
    plan: &CheckedPlan,
    workspace: &Workspace,
    root: &Path,
    commit: &str,
    resume: &BTreeMap<String, (Version, bool)>,
    explicit: BTreeMap<String, Version>,
) -> Result<()> {
    let manifest = workspace.root.join("Cargo.toml");
    let mut wanted: BTreeMap<String, Version> = if explicit.is_empty() {
        plan.crates
            .iter()
            .filter(|it| it.published.as_deref() != Some(it.next.as_str()))
            .map(|it| {
                Version::parse(&it.next)
                    .map(|version| (it.name.clone(), version))
                    .with_context(|| format!("{}'s plan version", it.name))
            })
            .collect::<Result<_>>()?
    } else {
        explicit
    };
    for (name, (version, _)) in resume {
        wanted
            .entry(name.clone())
            .or_insert_with(|| version.clone());
    }
    for (name, version) in &wanted {
        let planned = plan
            .crates
            .iter()
            .find(|krate| &krate.name == name)
            .with_context(|| format!("{name} is not in the release plan"))?;
        let next = Version::parse(&planned.next)?;
        ensure!(
            *version == next,
            "{name} is at {version}, but the release plan requires {next}; run `snek release bump` first"
        );
        let manifest_version = workspace
            .get(name)
            .with_context(|| format!("{name} is not in the workspace"))?
            .version
            .clone();
        ensure!(
            manifest_version == *version,
            "{name}'s manifest is {manifest_version}, but the release plan requires {version}; run `snek release bump` first"
        );
    }
    if wanted.is_empty() {
        eprintln!("nothing to publish at {commit}");
        return Ok(());
    }
    if let Some(archive) = options.archive {
        ensure!(
            wanted.len() == 1,
            "--archive supplies one crate archive and one NAME@VERSION"
        );
        ensure!(
            archive.is_file(),
            "archive {} does not exist",
            archive.display()
        );
    }
    let selected: Vec<_> = workspace
        .crates
        .iter()
        .filter(|krate| wanted.contains_key(&krate.name))
        .collect();
    let _materialized = rattle::materialize(workspace, &selected)?;
    // Before a dry run ends too, and before any token exists.
    let archive = match (options.archive, &selected[..]) {
        (Some(path), [krate]) => Some(verified_archive(workspace, krate, commit, path)?),
        _ => None,
    };

    let mut entries = BTreeMap::new();
    for krate in workspace.releasable() {
        entries.insert(krate.name.clone(), options.index.versions(&krate.name)?);
    }
    let ships = |name: &str| {
        wanted.contains_key(name) && !entries[name].iter().any(|e| e.vers == wanted[name])
    };
    let published = |dep: &PathDependency| {
        index::matching(&entries[&dep.package], &dep.req, &dep.features).is_some()
    };
    let mut steps = Vec::new();
    for krate in order::order(workspace, ships, published)? {
        if let Some(version) = wanted.get(&krate.name) {
            steps.push(Step {
                name: krate.name.clone(),
                version: version.clone(),
                uploaded: entries[&krate.name].iter().any(|e| e.vers == *version),
                first: entries[&krate.name].is_empty()
                    || resume.get(&krate.name).is_some_and(|(_, first)| *first),
                tagged: local_tag(root, &tag(&krate.name, version), commit)?,
                release: false,
            });
        }
    }

    if options.dry_run {
        for step in &steps {
            println!(
                "{} {}{}{}",
                step.name,
                step.version,
                if step.uploaded {
                    " (already indexed)"
                } else {
                    ""
                },
                if step.tagged { " (already tagged)" } else { "" },
            );
        }
        // It may need what an upload before it gives.
        eprintln!(
            "note: a dry run doesn't run `snek rs verify-package`, which each upload does first"
        );
        return Ok(());
    }

    let oidc = Oidc::from_env();
    let registry = if steps.iter().any(|step| !step.uploaded) {
        Some(Registry::new(options.index, oidc.as_ref())?)
    } else {
        None
    };
    for step in &mut steps {
        step.release = github_release_exists(root, workspace, &tag(&step.name, &step.version))?;
    }
    let trust = steps
        .iter()
        .find(|step| step.first && !step.release)
        .map(|step| {
            TrustedPublisher::from_env(
                options.index,
                oidc.as_ref(),
                &tag(&step.name, &step.version),
            )
        })
        .transpose()?;

    for step in &steps {
        let release_tag = tag(&step.name, &step.version);
        if !step.uploaded {
            // What it depends on is in the registry by now. A given archive has the files that this packs.
            let krate = selected.iter().find(|it| it.name == step.name);
            let krate = krate.context("a step is of a selected crate")?;
            for program in rattle::programs(workspace, &[krate])? {
                rattle::verify_package(&workspace.root, &program, None)?;
            }
            let registry = registry.as_ref().context("registry setup was skipped")?;
            let (token, revoke) = registry.token(step.first)?;
            let uploaded = if let Some(archive) = &archive {
                upload_archive(&registry.api, archive, &step.name, &step.version, &token)
            } else {
                cargo_publish(
                    &manifest,
                    &workspace.target_dir,
                    &step.name,
                    &registry.url,
                    &token,
                )
            };
            let revoked = if revoke {
                registry.revoke(&token)
            } else {
                Ok(())
            };
            uploaded.and(revoked)?;
            wait_visible(options.index, &step.name, &step.version)?;
        }
        if step.first && !step.release {
            trust
                .as_ref()
                .context("trusted publisher setup was skipped")?
                .register(&step.name)?;
        }
        // Verify or push the tag even when it exists locally. GitHub must release this commit.
        push_tag(root, &release_tag, commit)?;
        if !step.release {
            create_github_release(root, workspace, &release_tag, &step.version)?;
        }
    }
    Ok(())
}

/// Recover the one state a rerun cannot otherwise reach: an archive is visible in the index, but
/// the tag push failed. Only tag a commit after rebuilding the archive and matching its checksum,
/// so a later source edit can never be silently attached to the published version.
fn resume_indexed_tags(
    workspace: &Workspace,
    index: &Index,
    repository_root: &Path,
    commit: &str,
    dry_run: bool,
) -> Result<BTreeMap<String, (Version, bool)>> {
    let mut candidates = Vec::new();
    for krate in workspace.releasable() {
        let entries = index.versions(&krate.name)?;
        let Some(entry) = index::latest(&entries) else {
            continue;
        };
        let remote = match remote_tag(repository_root, &tag(&krate.name, &krate.version)) {
            Ok(remote) => remote,
            Err(error) if dry_run => {
                eprintln!("publish dry-run could not inspect origin tags: {error:#}");
                continue;
            }
            Err(error) => return Err(error),
        };
        if entry.vers == krate.version && remote.is_none() {
            candidates.push((krate, entry.clone(), entries.len() == 1));
        } else if !dry_run
            && entry.vers == krate.version
            && remote.as_deref() == Some(commit)
            && !github_release_exists(
                repository_root,
                workspace,
                &tag(&krate.name, &krate.version),
            )?
        {
            // The tag was pushed, but GitHub Release creation failed. Return it to the normal
            // publish loop so registration, tag verification, and release creation are retried in
            // their intended order.
            candidates.push((krate, entry.clone(), entries.len() == 1));
        }
    }
    if candidates.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut resume = BTreeMap::new();
    for (krate, _, first) in &candidates {
        resume.insert(krate.name.clone(), (krate.version.clone(), *first));
    }
    let selected: Vec<_> = candidates.iter().map(|(krate, _, _)| *krate).collect();
    let _materialized = rattle::materialize(workspace, &selected)?;
    for (krate, entry, _) in candidates {
        let bytes = index.download(&krate.name, &entry)?;
        verify_archive_bytes(
            workspace,
            krate,
            commit,
            &bytes,
            &format!("published {}", krate.name),
        )
        .with_context(|| {
            format!(
                "published {} does not match the current checkout, so its missing tag cannot be resumed",
                krate.name
            )
        })?;
    }
    Ok(resume)
}

/// The `.crate` that Cargo makes of this checkout, whose generated Rust is there already.
fn repackage(workspace: &Workspace, krate: &Crate, scratch: &Path) -> Result<Vec<u8>> {
    let mut cargo = crate::toolchain::cargo(&workspace.root)?;
    let status = cargo
        .args([
            "package",
            "--locked",
            "--allow-dirty",
            "--no-verify",
            "--target-dir",
        ])
        .arg(scratch)
        .args(["--manifest-path"])
        .arg(workspace.root.join("Cargo.toml"))
        .args(["-p", &krate.name])
        .stdout(Stdio::from(std::io::stderr()))
        .status()
        .with_context(|| format!("rebuilding {} from the release commit", krate.name))?;
    ensure!(
        status.success(),
        "cargo package {} failed at the release commit",
        krate.name
    );
    let archive = scratch
        .join("package")
        .join(format!("{}-{}.crate", krate.name, krate.version));
    std::fs::read(&archive).with_context(|| format!("reading {}", archive.display()))
}

/// The bytes of the archive at `path`, once they are what `commit` makes: it says so itself, and each of its files, generated Rust
/// and the hash of its MIR among them, is the one that Cargo packages of this checkout.
fn verified_archive(
    workspace: &Workspace,
    krate: &Crate,
    commit: &str,
    path: &Path,
) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    verify_archive_bytes(
        workspace,
        krate,
        commit,
        &bytes,
        &path.display().to_string(),
    )
}

fn verify_archive_bytes(
    workspace: &Workspace,
    krate: &Crate,
    commit: &str,
    bytes: &[u8],
    label: &str,
) -> Result<Vec<u8>> {
    let scratch = workspace.scratch()?;
    let prefix = format!("{}-{}", krate.name, krate.version);
    let given = scratch.path().join("given");
    let files = archive::unpack(bytes, &prefix, &given)
        .with_context(|| format!("{label} is no archive of {prefix}"))?;
    let vcs = detect::vcs(&given)?
        .with_context(|| format!("{label} doesn't say which commit it is of"))?;
    ensure!(
        vcs.git.sha1 == commit,
        "{label} is of commit {}, not of the release commit {commit}",
        vcs.git.sha1
    );
    // The release commit may be in a worktree of its own.
    let dir = detect::relative(&git::toplevel(&workspace.root)?, &krate.dir)?;
    ensure!(
        vcs.path_in_vcs.as_ref() == Some(&dir),
        "{label} is of {:?} in the repository, but {} is in {dir:?}",
        vcs.path_in_vcs,
        krate.name
    );
    let made = scratch.path().join("made");
    let packed = repackage(workspace, krate, scratch.path())?;
    let wanted = archive::unpack(&packed, &prefix, &made)?;
    let mut differ: BTreeSet<String> = files.symmetric_difference(&wanted).cloned().collect();
    for file in files.intersection(&wanted) {
        // It also says whether the tree had changes, and those show in the files.
        if file != detect::VCS_INFO
            && std::fs::read(given.join(file))? != std::fs::read(made.join(file))?
        {
            differ.insert(file.clone());
        }
    }
    let (is, was) = (archive::modes(bytes)?, archive::modes(&packed)?);
    let paths = is.keys().chain(was.keys());
    for path in paths.filter(|it| is.get(*it) != was.get(*it)) {
        let inner = path.strip_prefix(&format!("{prefix}/")).unwrap_or(path);
        differ.insert(inner.to_owned());
    }
    ensure!(
        differ.is_empty(),
        "{label} isn't what {commit} packages: {} differ",
        differ.into_iter().collect::<Vec<_>>().join(", ")
    );
    Ok(bytes.to_owned())
}

struct Step {
    name: String,
    version: Version,
    uploaded: bool,
    first: bool,
    tagged: bool,
    release: bool,
}

fn parse_batch(workspace: &Workspace, batch: &[String]) -> Result<BTreeMap<String, Version>> {
    let mut out = BTreeMap::new();
    for value in batch {
        let (name, version) = value
            .split_once('@')
            .with_context(|| format!("{value} is not NAME@VERSION"))?;
        let version = Version::parse(version).with_context(|| format!("{value}'s version"))?;
        ensure!(
            !workspace.excluded(name),
            "{name} is excluded from the publish batch by release = false"
        );
        let krate = workspace
            .get(name)
            .filter(|it| workspace.is_releasable(it))
            .with_context(|| format!("{name} is not a published workspace crate"))?;
        ensure!(
            krate.version == version,
            "{name} is at {}, not {version}",
            krate.version
        );
        ensure!(
            out.insert(name.to_owned(), version).is_none(),
            "{name} appears more than once in the publish batch"
        );
    }
    Ok(out)
}

fn tag(name: &str, version: &Version) -> String {
    format!("{name}-v{version}")
}

/// Whether `tag` exists locally, and whether it points at the release commit.
fn local_tag(root: &Path, tag: &str, commit: &str) -> Result<bool> {
    match git::git(
        root,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("refs/tags/{tag}^{{commit}}"),
        ],
    ) {
        Ok(found) => {
            ensure!(
                found.trim() == commit,
                "tag {tag} points at {}, not release commit {commit}",
                found.trim()
            );
            Ok(true)
        }
        Err(_) => Ok(false),
    }
}

fn push_tag(root: &Path, tag: &str, commit: &str) -> Result<()> {
    let local = local_tag(root, tag, commit)?;
    if let Some(found) = remote_tag(root, tag)? {
        ensure!(
            found == commit,
            "remote tag {tag} points at {found}, not release commit {commit}"
        );
        if !local {
            git::git(root, &["tag", tag, commit])?;
        }
        return Ok(());
    }
    let result = git::git(
        root,
        &["push", "origin", &format!("{commit}:refs/tags/{tag}")],
    );
    if let Err(error) = result
        && remote_tag(root, tag)?.as_deref() != Some(commit)
    {
        return Err(error).with_context(|| format!("pushing tag {tag}"));
    }
    if !local {
        git::git(root, &["tag", tag, commit])?;
    }
    Ok(())
}

fn remote_tag(root: &Path, tag: &str) -> Result<Option<String>> {
    let output = git::git(
        root,
        &[
            "ls-remote",
            "--tags",
            "origin",
            &format!("refs/tags/{tag}^{{}}"),
            &format!("refs/tags/{tag}"),
        ],
    )?;
    let mut unpeeled = None;
    for line in output.lines() {
        let Some((sha, reference)) = line.split_once('\t') else {
            continue;
        };
        if reference == format!("refs/tags/{tag}^{{}}") {
            return Ok(Some(sha.to_owned()));
        }
        if reference == format!("refs/tags/{tag}") {
            unpeeled = Some(sha.to_owned());
        }
    }
    Ok(unpeeled)
}

fn cargo_publish(
    manifest: &Path,
    target: &Path,
    name: &str,
    index_url: &str,
    token: &str,
) -> Result<()> {
    let mut cargo =
        crate::toolchain::cargo(manifest.parent().context("Cargo.toml has no parent")?)?;
    cargo
        .args([
            "publish",
            "--locked",
            "--allow-dirty",
            "-p",
            name,
            "--manifest-path",
        ])
        .arg(manifest)
        .env("CARGO_TARGET_DIR", target)
        .stdout(Stdio::from(std::io::stderr()));
    if index_url.trim_end_matches('/') == index::CRATES_IO.trim_end_matches('/') {
        cargo.env("CARGO_REGISTRY_TOKEN", token);
    } else {
        cargo
            .args(["--registry", "snek-release"])
            .env(
                "CARGO_REGISTRIES_SNEK_RELEASE_INDEX",
                format!("sparse+{index_url}"),
            )
            .env("CARGO_REGISTRIES_SNEK_RELEASE_TOKEN", token)
            .env_remove("CARGO_REGISTRY_TOKEN");
    }
    let status = cargo.status().context("running cargo publish")?;
    ensure!(status.success(), "cargo publish {name} failed: {status}");
    Ok(())
}

fn wait_visible(index: &Index, name: &str, version: &Version) -> Result<()> {
    let start = Instant::now();
    let mut pause = Duration::from_secs(1);
    let mut last_error = None;
    loop {
        match index.versions(name) {
            Ok(entries) if entries.iter().any(|it| &it.vers == version) => return Ok(()),
            Ok(_) => {}
            Err(error) => last_error = Some(error.to_string()),
        }
        if start.elapsed() >= VISIBLE_TIMEOUT {
            bail!(
                "{name} {version} was uploaded but is not visible in the sparse index after {VISIBLE_TIMEOUT:?}{}; rerun publish to resume",
                last_error.map_or(String::new(), |error| format!(" (last error: {error})")),
            );
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(POLL_MAX);
    }
}

fn upload_archive(
    api: &str,
    bytes: &[u8],
    name: &str,
    version: &Version,
    token: &str,
) -> Result<()> {
    let manifest = archive_file(bytes, "Cargo.toml").context("reading archived Cargo.toml")?;
    let table: toml::Table = manifest.parse().context("parsing archived Cargo.toml")?;
    let package = table
        .get("package")
        .and_then(toml::Value::as_table)
        .context("archived Cargo.toml has no [package]")?;
    ensure!(
        package.get("name").and_then(toml::Value::as_str) == Some(name),
        "archive package name does not match {name}"
    );
    ensure!(
        package.get("version").and_then(toml::Value::as_str) == Some(version.to_string().as_str()),
        "archive package version does not match {name}@{version}"
    );
    let mut deps = Vec::new();
    for (section, kind) in [
        ("dependencies", "normal"),
        ("dev-dependencies", "dev"),
        ("build-dependencies", "build"),
    ] {
        if let Some(entries) = table.get(section).and_then(toml::Value::as_table) {
            add_dependencies(&mut deps, entries, kind, None);
        }
    }
    if let Some(targets) = table.get("target").and_then(toml::Value::as_table) {
        for (target, value) in targets {
            let Some(value) = value.as_table() else {
                continue;
            };
            for (section, kind) in [
                ("dependencies", "normal"),
                ("dev-dependencies", "dev"),
                ("build-dependencies", "build"),
            ] {
                if let Some(entries) = value.get(section).and_then(toml::Value::as_table) {
                    add_dependencies(&mut deps, entries, kind, Some(target));
                }
            }
        }
    }
    let mut metadata = json!({"name": name, "vers": version.to_string(), "deps": deps});
    if let Some(rust_version) = package.get("rust-version") {
        metadata["rust_version"] = serde_json::to_value(rust_version)?;
    }
    for key in [
        "authors",
        "description",
        "documentation",
        "homepage",
        "keywords",
        "categories",
        "license",
        "license-file",
        "repository",
        "links",
    ] {
        if let Some(value) = package.get(key) {
            let output = if key == "license-file" {
                "license_file"
            } else {
                key
            };
            metadata[output] = serde_json::to_value(value)?;
        }
    }
    if let Some(readme) = package.get("readme").and_then(toml::Value::as_str) {
        metadata["readme"] = serde_json::Value::String(
            archive_file(bytes, readme)
                .with_context(|| format!("reading archived readme {readme}"))?,
        );
    }
    if let Some(features) = table.get("features") {
        metadata["features"] = serde_json::to_value(features)?;
    }
    let metadata = serde_json::to_vec(&metadata)?;
    let mut body = Vec::with_capacity(8 + metadata.len() + bytes.len());
    body.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
    body.extend_from_slice(&metadata);
    body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    body.extend_from_slice(bytes);
    let url = format!("{}/api/v1/crates/new", api.trim_end_matches('/'));
    ensure!(
        !token.contains(['\r', '\n']),
        "registry token contains a newline"
    );
    let header = NamedTempFile::new().context("creating a private curl header file")?;
    std::fs::write(header.path(), format!("Authorization: Bearer {token}\n"))?;
    let mut child = Command::new("curl")
        .args([
            "--disable",
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            if index::loopback_http(&url) {
                "=http,https"
            } else {
                "=https"
            },
            "--proto-redir",
            if index::loopback_http(&url) {
                "=http,https"
            } else {
                "=https"
            },
            "--connect-timeout",
            "30",
            "--max-time",
            "600",
            "-X",
            "PUT",
            "--header",
        ])
        .arg(format!("@{}", header.path().display()))
        .args(["--data-binary", "@-", &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::from(std::io::stderr()))
        .spawn()
        .context("running curl for archive upload")?;
    child.stdin.take().context("curl stdin")?.write_all(&body)?;
    let status = child.wait()?;
    ensure!(
        status.success(),
        "uploading {name} {version} failed: {status}"
    );
    Ok(())
}

fn add_dependencies(
    output: &mut Vec<Value>,
    entries: &toml::Table,
    kind: &str,
    target: Option<&str>,
) {
    for (key, value) in entries {
        let (
            version_req,
            package_name,
            features,
            optional,
            default_features,
            registry,
            explicit_name_in_toml,
        ) = match value {
            toml::Value::String(req) => (
                req.clone(),
                key.clone(),
                Vec::new(),
                false,
                true,
                None,
                None,
            ),
            toml::Value::Table(value) => (
                value
                    .get("version")
                    .and_then(toml::Value::as_str)
                    .unwrap_or("*")
                    .to_owned(),
                value
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(key)
                    .to_owned(),
                value
                    .get("features")
                    .and_then(toml::Value::as_array)
                    .map(|it| {
                        it.iter()
                            .filter_map(toml::Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
                value
                    .get("optional")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false),
                value
                    .get("default-features")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(true),
                value.get("registry").and_then(toml::Value::as_str),
                value
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .is_some_and(|package| package != key)
                    .then(|| key.clone()),
            ),
            _ => (
                "*".to_owned(),
                key.clone(),
                Vec::new(),
                false,
                true,
                None,
                None,
            ),
        };
        let mut dependency = json!({
            "name": package_name,
            "version_req": version_req,
            "features": features,
            "optional": optional,
            "default_features": default_features,
            "kind": kind,
        });
        if let Some(name) = explicit_name_in_toml {
            dependency["explicit_name_in_toml"] = Value::String(name);
        }
        if let Some(target) = target {
            dependency["target"] = Value::String(target.to_owned());
        }
        if let Some(registry) = registry {
            dependency["registry"] = Value::String(registry.to_owned());
        }
        output.push(dependency);
    }
}

fn archive_file(bytes: &[u8], wanted: &str) -> Result<String> {
    let mut decoder = flate2::read::GzDecoder::new(bytes);
    let mut tar = tar::Archive::new(&mut decoder);
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        // Below the archive's one folder, as a test fixture may have one of the same name.
        if path.components().skip(1).eq(Path::new(wanted).components()) {
            drop(path);
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            return Ok(text);
        }
    }
    bail!("archive has no {wanted}")
}

fn repository(root: &Path, workspace: &Workspace) -> Result<String> {
    workspace
        .config
        .repository
        .clone()
        .or_else(|| remote_repository(root).ok())
        .context("GitHub Release needs repository in the root snek.toml or an origin GitHub remote")
}

fn github_release_exists(root: &Path, workspace: &Workspace, tag: &str) -> Result<bool> {
    let repository = repository(root, workspace)?;
    let output = Command::new("gh")
        .args(["release", "view", tag, "--repo", &repository])
        .output()
        .context("running gh release view")?;
    if output.status.success() {
        return Ok(true);
    }
    let error = String::from_utf8_lossy(&output.stderr);
    if error.to_ascii_lowercase().contains("release not found")
        || error.to_ascii_lowercase().contains("release with tag")
    {
        return Ok(false);
    }
    bail!("checking GitHub Release {tag} failed: {error}")
}

fn create_github_release(
    root: &Path,
    workspace: &Workspace,
    tag: &str,
    version: &Version,
) -> Result<()> {
    let repository = repository(root, workspace)?;
    let status = Command::new("gh")
        .args([
            "release",
            "create",
            tag,
            "--repo",
            &repository,
            "--verify-tag",
            "--title",
        ])
        .arg(format!("{tag} ({version})"))
        .arg("--generate-notes")
        .status()
        .context("running gh release create")?;
    ensure!(
        status.success(),
        "creating GitHub Release {tag} failed: {status}"
    );
    Ok(())
}

fn remote_repository(root: &Path) -> Result<String> {
    let url = git::git(root, &["remote", "get-url", "origin"])?;
    let url = url.trim().trim_end_matches(".git");
    let path = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("http://github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))
        .context("origin is not a GitHub remote")?;
    ensure!(
        path.split('/').count() == 2,
        "origin does not name owner/repository"
    );
    Ok(path.to_owned())
}

struct Registry<'a> {
    url: String,
    api: String,
    oidc: Option<&'a Oidc>,
}

impl<'a> Registry<'a> {
    fn new(index: &Index, oidc: Option<&'a Oidc>) -> Result<Self> {
        let url = index
            .url()
            .context("publishing needs an http(s) index, not a directory")?
            .to_owned();
        let api = index
            .api()
            .context("the index's config.json names no api to publish to")?
            .to_owned();
        Ok(Self { url, api, oidc })
    }

    fn token(&self, first: bool) -> Result<(String, bool)> {
        if first {
            return Ok((
                std::env::var("CARGO_REGISTRY_TOKEN")
                    .context("a crate's first release needs CARGO_REGISTRY_TOKEN")?,
                false,
            ));
        }
        let oidc = self.oidc.context(
            "publishing an existing crate needs GitHub Actions OIDC (`permissions: id-token: write`)",
        )?;
        Ok((self.exchange(oidc)?, true))
    }

    fn exchange(&self, oidc: &Oidc) -> Result<String> {
        let jwt = oidc.token(&self.api)?;
        let (status, body) = request(
            "POST",
            &format!(
                "{}/api/v1/trusted_publishing/tokens",
                self.api.trim_end_matches('/')
            ),
            &["Content-Type: application/json"],
            Some(&json!({ "jwt": jwt }).to_string()),
        )?;
        ensure!(
            status == 200,
            "the registry refused a Trusted Publishing token: HTTP {status}: {body}"
        );
        #[derive(Deserialize)]
        struct Token {
            token: String,
        }
        Ok(serde_json::from_str::<Token>(&body)
            .context("parsing the Trusted Publishing token")?
            .token)
    }

    fn revoke(&self, token: &str) -> Result<()> {
        let (status, body) = request(
            "DELETE",
            &format!(
                "{}/api/v1/trusted_publishing/tokens",
                self.api.trim_end_matches('/')
            ),
            &[&format!("Authorization: Bearer {token}")],
            None,
        )?;
        ensure!(
            (200..300).contains(&status),
            "revoking the Trusted Publishing token: HTTP {status}: {body}"
        );
        Ok(())
    }
}

struct Oidc {
    url: String,
    bearer: String,
}

impl Oidc {
    fn from_env() -> Option<Self> {
        Some(Self {
            url: std::env::var("ACTIONS_ID_TOKEN_REQUEST_URL")
                .ok()
                .filter(|url| !url.is_empty())?,
            bearer: std::env::var("ACTIONS_ID_TOKEN_REQUEST_TOKEN").ok()?,
        })
    }

    fn token(&self, api: &str) -> Result<String> {
        let audience = api
            .split_once("://")
            .map_or(api, |(_, rest)| rest)
            .split(['/', ':'])
            .next()
            .unwrap_or_default();
        let separator = if self.url.contains('?') { '&' } else { '?' };
        let (status, body) = request(
            "GET",
            &format!("{}{separator}audience={audience}", self.url),
            &[&format!("Authorization: Bearer {}", self.bearer)],
            None,
        )?;
        ensure!(
            status == 200,
            "GitHub refused an OIDC token: HTTP {status}: {body}"
        );
        #[derive(Deserialize)]
        struct Token {
            value: String,
        }
        Ok(serde_json::from_str::<Token>(&body)
            .context("parsing the OIDC token")?
            .value)
    }
}

struct TrustedPublisher {
    api: String,
    token: String,
    owner: String,
    repo: String,
    workflow: String,
    environment: Option<String>,
}

impl TrustedPublisher {
    fn from_env(index: &Index, oidc: Option<&Oidc>, tag: &str) -> Result<Self> {
        let what = format!("registering {tag}'s trusted publisher, as a crate's first release,");
        let api = index
            .api()
            .context("the index's config.json names no api")?
            .to_owned();
        let token = std::env::var("CARGO_REGISTRY_TOKEN")
            .with_context(|| format!("{what} needs CARGO_REGISTRY_TOKEN"))?;
        let repository = std::env::var("GITHUB_REPOSITORY")
            .with_context(|| format!("{what} needs GITHUB_REPOSITORY (owner/name)"))?;
        let (owner, repo) = repository
            .split_once('/')
            .with_context(|| format!("GITHUB_REPOSITORY {repository} is not owner/name"))?;
        let reference = std::env::var("GITHUB_WORKFLOW_REF")
            .with_context(|| format!("{what} needs GITHUB_WORKFLOW_REF"))?;
        let workflow = reference
            .split('@')
            .next()
            .and_then(|path| path.rsplit('/').next())
            .filter(|file| !file.is_empty())
            .with_context(|| format!("GITHUB_WORKFLOW_REF {reference} names no workflow file"))?;
        let oidc = oidc.with_context(|| {
            format!(
                "{what} needs GitHub Actions OIDC (`permissions: id-token: write`) to learn the job's environment"
            )
        })?;
        let claims = claims(&oidc.token(&api)?)?;
        let environment = match &claims["environment"] {
            Value::Null => None,
            Value::String(name) => Some(name.clone()),
            other => bail!("the OIDC token's environment claim is {other}, not a name"),
        };
        Ok(Self {
            api,
            token,
            owner: owner.to_owned(),
            repo: repo.to_owned(),
            workflow: workflow.to_owned(),
            environment,
        })
    }

    fn url(&self) -> String {
        format!(
            "{}/api/v1/trusted_publishing/github_configs",
            self.api.trim_end_matches('/')
        )
    }

    fn registered(&self, name: &str) -> Result<bool> {
        let (status, body) = request(
            "GET",
            &format!("{}?crate={name}", self.url()),
            &[&format!("Authorization: {}", self.token)],
            None,
        )?;
        ensure!(
            status == 200,
            "listing {name}'s trusted publishers: HTTP {status}: {body}"
        );
        let configs: Value = serde_json::from_str(&body).context("parsing trusted publishers")?;
        let Some(configs) = configs["github_configs"].as_array() else {
            bail!("listing {name}'s trusted publishers returned no github_configs")
        };
        Ok(configs.iter().any(|config| {
            config["repository_owner"]
                .as_str()
                .is_some_and(|owner| owner.eq_ignore_ascii_case(&self.owner))
                && config["repository_name"]
                    .as_str()
                    .is_some_and(|repo| repo.eq_ignore_ascii_case(&self.repo))
                && config["workflow_filename"] == self.workflow.as_str()
                && config["environment"].as_str() == self.environment.as_deref()
        }))
    }

    fn register(&self, name: &str) -> Result<()> {
        if self.registered(name)? {
            return Ok(());
        }
        let (status, body) = request(
            "POST",
            &self.url(),
            &[
                &format!("Authorization: {}", self.token),
                "Content-Type: application/json",
            ],
            Some(
                &json!({
                    "github_config": {
                        "crate": name,
                        "repository_owner": self.owner,
                        "repository_name": self.repo,
                        "workflow_filename": self.workflow,
                        "environment": self.environment,
                    }
                })
                .to_string(),
            ),
        )?;
        ensure!(
            (200..300).contains(&status),
            "registering {name}'s trusted publisher: HTTP {status}: {body}"
        );
        Ok(())
    }
}

fn claims(jwt: &str) -> Result<Value> {
    let payload = jwt
        .split('.')
        .nth(1)
        .context("the OIDC token is not a JWT")?;
    let payload = base64url(payload).context("decoding the OIDC token's claims")?;
    serde_json::from_slice(&payload).context("parsing the OIDC token's claims")
}

fn base64url(text: &str) -> Result<Vec<u8>> {
    let (mut bytes, mut acc, mut bits) = (Vec::new(), 0u32, 0);
    for byte in text.bytes() {
        let sextet = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => bail!("{:?} is not base64url", byte as char),
        };
        acc = (acc << 6 | u32::from(sextet)) & 0xfff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
        }
    }
    ensure!(
        bits < 6,
        "base64url text of impossible length {}",
        text.len()
    );
    Ok(bytes)
}

fn request(method: &str, url: &str, headers: &[&str], body: Option<&str>) -> Result<(u16, String)> {
    ensure!(
        url.starts_with("https://") || index::loopback_http(url),
        "unsupported URL {url}"
    );
    for header in headers {
        ensure!(
            !header.contains(['\r', '\n']),
            "HTTP header contains a newline"
        );
    }
    fn quote(value: &str) -> String {
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
        )
    }
    let proto = if index::loopback_http(url) {
        "=http,https"
    } else {
        "=https"
    };
    let mut config = format!(
        "disable\nsilent\nshow-error\nlocation\nconnect-timeout = 30\nmax-time = 600\nproto = \"{proto}\"\nproto-redir = \"{proto}\"\nrequest = {}\nwrite-out = \"\\n%{{http_code}}\"\nurl = {}\n",
        quote(method),
        quote(url)
    );
    for header in headers {
        config.push_str(&format!("header = {}\n", quote(header)));
    }
    if let Some(body) = body {
        config.push_str(&format!("data-raw = {}\n", quote(body)));
    }
    let mut curl = Command::new("curl");
    let mut child = curl
        .args(["--disable", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl")?;
    child
        .stdin
        .take()
        .context("curl stdin")?
        .write_all(config.as_bytes())?;
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success(),
        "curl request failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let output = String::from_utf8(output.stdout).context("curl returned non-UTF-8")?;
    let (body, status) = output
        .rsplit_once('\n')
        .context("curl returned no HTTP status")?;
    Ok((
        status
            .trim()
            .parse()
            .with_context(|| format!("curl returned invalid HTTP status {status:?}"))?,
        body.to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{Version, add_dependencies, base64url, remote_tag, upload_archive};
    use serde_json::Value;
    use std::io::{Read, Write};

    #[test]
    fn base64url_decodes_every_length() {
        assert_eq!(base64url("").unwrap(), b"");
        assert_eq!(base64url("Zg").unwrap(), b"f");
        assert_eq!(base64url("Zm8").unwrap(), b"fo");
        assert_eq!(base64url("Zm9v").unwrap(), b"foo");
        assert_eq!(base64url("-__8").unwrap(), [0xfb, 0xff, 0xfc]);
        assert!(base64url("Zm9vY").is_err());
        assert!(base64url("Zm9v+").is_err());
    }

    #[test]
    fn remote_tag_prefers_the_peeled_commit_of_an_annotated_tag() {
        let root = tempfile::tempdir().unwrap();
        let bare = tempfile::tempdir().unwrap();
        let run = |dir: &std::path::Path, args: &[&str]| {
            let output = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).unwrap()
        };
        run(root.path(), &["init", "-q"]);
        run(root.path(), &["config", "user.email", "test@example.com"]);
        run(root.path(), &["config", "user.name", "test"]);
        std::fs::write(root.path().join("file"), "x").unwrap();
        run(root.path(), &["add", "file"]);
        run(root.path(), &["commit", "-qm", "initial"]);
        let commit = run(root.path(), &["rev-parse", "HEAD"]).trim().to_owned();
        run(bare.path(), &["init", "--bare", "-q"]);
        run(
            root.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        run(root.path(), &["tag", "-am", "release", "demo-v1.0.0"]);
        run(
            root.path(),
            &["push", "-q", "origin", "refs/tags/demo-v1.0.0"],
        );
        assert_eq!(
            remote_tag(root.path(), "demo-v1.0.0").unwrap().as_deref(),
            Some(commit.as_str())
        );
    }

    #[test]
    fn upload_archive_includes_rust_version_in_registry_metadata() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 8192];
            let body_start = loop {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&buffer[..count]);
                if let Some(index) = request.windows(4).position(|it| it == b"\r\n\r\n") {
                    break index + 4;
                }
            };
            let headers = String::from_utf8_lossy(&request[..body_start]);
            let length = headers
                .lines()
                .find_map(|line| line.strip_prefix("Content-Length: "))
                .unwrap()
                .parse::<usize>()
                .unwrap();
            while request.len() < body_start + length {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&buffer[..count]);
            }
            let body = &request[body_start..body_start + length];
            let metadata_length = u32::from_le_bytes(body[..4].try_into().unwrap()) as usize;
            let metadata: Value = serde_json::from_slice(&body[4..4 + metadata_length]).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
            metadata
        });
        let manifest =
            b"[package]\nname = \"demo\"\nversion = \"1.0.0\"\nrust-version = \"1.85\"\n";
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(manifest.len() as u64);
        builder
            .append_data(&mut header, "demo-1.0.0/Cargo.toml", &manifest[..])
            .unwrap();
        let archive = builder.into_inner().unwrap().finish().unwrap();
        upload_archive(
            &format!("http://{address}"),
            &archive,
            "demo",
            &Version::parse("1.0.0").unwrap(),
            "token",
        )
        .unwrap();
        let metadata = server.join().unwrap();
        assert_eq!(metadata["rust_version"], "1.85");
    }

    #[test]
    fn archive_dependencies_only_name_renames_explicitly() {
        let table: toml::Table =
            "serde = \"1\"\nrenamed = { package = \"serde\", version = \"1\" }"
                .parse()
                .unwrap();
        let mut dependencies = Vec::new();
        add_dependencies(&mut dependencies, &table, "normal", None);
        let plain = dependencies
            .iter()
            .find(|dependency| {
                dependency["name"] == "serde" && !dependency["explicit_name_in_toml"].is_string()
            })
            .unwrap();
        assert!(
            !plain
                .as_object()
                .unwrap()
                .contains_key("explicit_name_in_toml")
        );
        let renamed = dependencies
            .iter()
            .find(|dependency| dependency["explicit_name_in_toml"] == "renamed")
            .unwrap();
        assert_eq!(
            renamed["explicit_name_in_toml"],
            Value::String("renamed".into())
        );
    }
}
