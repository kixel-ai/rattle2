//! Prepare a hosted link once, before either cache can answer. The linker gets
//! private copies of the very objects and staticlibs whose bytes made the key.
use super::{Builder, LIMIT, with_hint};
use anyhow::{Context, Result, ensure};
use mir2llvm::{library, tools};
use serde::Deserialize;
use snek::Digest;
use snek_manifest::Hosted;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) struct HostedInputs {
    pub(super) declared: Hosted,
    pub(crate) axioms: String,
    pub(crate) digest: Digest,
    pub(super) objects: Vec<PathBuf>,
    pub(super) flags: Vec<String>,
    _work: tempfile::TempDir,
}

/// In particular, don't follow a directory symlink and fingerprint only its name.
fn local_file(root: &Path, path: &Path) -> Result<()> {
    let relative = path.strip_prefix(root).with_context(|| {
        format!(
            "hosted foreign path escapes the checkout: {}",
            path.display()
        )
    })?;
    let mut at = root.to_path_buf();
    for part in relative.components() {
        ensure!(
            matches!(part, std::path::Component::Normal(_)),
            "invalid hosted foreign path {}",
            path.display()
        );
        at.push(part);
        let metadata = at
            .symlink_metadata()
            .with_context(|| format!("can't read {}", at.display()))?;
        ensure!(
            !metadata.is_symlink(),
            "hosted foreign input is a symlink: {}",
            at.display()
        );
    }
    ensure!(
        path.is_file(),
        "expected hosted foreign file {}",
        path.display()
    );
    Ok(())
}

#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    packages: Vec<Package>,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    source: Option<String>,
    manifest_path: PathBuf,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    dependencies: Vec<String>,
}

/// Follow Cargo's resolved edges, not every member of the workspace or every
/// file in the checkout. Cargo itself decides which registry sources to use.
fn driver_inputs(root: &Path, manifest: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    let mut cargo = Command::new("cargo");
    tools::forward(&mut cargo);
    cargo
        .current_dir(root)
        .args([
            "metadata",
            "--locked",
            "--format-version=1",
            "--manifest-path",
        ])
        .arg(manifest);
    let json = tools::run_within(&mut cargo, LIMIT).map_err(anyhow::Error::msg)?;
    let metadata: Metadata = serde_json::from_str(&json)?;
    for name in ["Cargo.toml", "Cargo.lock"] {
        let path = metadata.workspace_root.join(name);
        local_file(root, &path)?;
        files.insert(path);
    }
    let driver = metadata
        .packages
        .iter()
        .find(|it| it.manifest_path == manifest)
        .with_context(|| format!("{} is not a Cargo package", manifest.display()))?;
    let nodes: BTreeMap<_, _> = metadata
        .resolve
        .nodes
        .into_iter()
        .map(|it| (it.id, it.dependencies))
        .collect();
    let mut seen = BTreeSet::new();
    let mut pending = vec![&driver.id];
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            pending.extend(nodes.get(id).context("Cargo omitted a dependency")?);
        }
    }
    for package in &metadata.packages {
        if package.source.is_none() && seen.contains(&package.id) {
            let path = &package.manifest_path;
            local_file(root, path)?;
            let dir = path.parent().context("driver manifest has no parent")?;
            package_files(dir, files)?;
        }
    }
    Ok(())
}

fn package_files(dir: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        ensure!(
            !kind.is_symlink(),
            "hosted driver input is a symlink: {}",
            path.display()
        );
        if kind.is_dir() {
            if matches!(entry.file_name().to_str(), Some("target" | ".git" | ".tmp"))
                || path.join("Cargo.toml").is_file()
            {
                continue;
            }
            package_files(&path, files)?;
        } else {
            ensure!(
                kind.is_file(),
                "unsupported hosted driver input: {}",
                path.display()
            );
            files.insert(path);
        }
    }
    Ok(())
}

impl Builder {
    pub(super) fn compile_c(&self, source: &Path, object: &Path, include: &Path) -> Result<()> {
        let mut clang = tools::clang(self.target).map_err(anyhow::Error::msg)?;
        // __FILE__ and assert() must not embed a fresh scratch path on every build.
        let staged = source.parent().context("C snapshot has no parent")?;
        clang
            .arg(format!("-ffile-prefix-map={}=/snek", staged.display()))
            .args([
                "-std=c23", "-O2", "-Wall", "-Wextra", "-Werror", "-c", "-fPIE", "-pthread", "-I",
            ])
            .arg(include)
            .arg(source)
            .arg("-o")
            .arg(object);
        tools::run_within(&mut clang, LIMIT).map_err(|it| with_hint(self.target, it))?;
        Ok(())
    }

    pub(crate) fn prepare(
        &self,
        root: &Path,
        folder: &str,
        declared: &Hosted,
    ) -> Result<HostedInputs> {
        let work = tempfile::tempdir_in(self.cache.scratch())?;
        let list = root.join(folder).join(&declared.axioms);
        local_file(root, &list)?;
        let axioms =
            fs::read_to_string(&list).with_context(|| format!("can't read {}", list.display()))?;
        let mut hashes = vec![
            Digest::of(&serde_json::to_vec(declared)?),
            Digest::of(axioms.as_bytes()),
        ];
        let mut objects = Vec::new();
        for (index, name) in declared.c.iter().enumerate() {
            let path = root.join(name);
            local_file(root, &path)?;
            let source = work.path().join(format!("foreign{index}.c"));
            let object = source.with_extension("o");
            let bytes = fs::read(&path)?;
            hashes.push(Digest::of(&bytes));
            fs::write(&source, bytes)?;
            // The compiled object covers transitive headers, even outside the C directory.
            self.compile_c(
                &source,
                &object,
                path.parent().context("C source has no parent")?,
            )?;
            objects.push(object);
        }
        let manifests: BTreeSet<_> = declared.drivers.iter().map(PathBuf::from).collect();
        let mut files = BTreeSet::new();
        for relative in &manifests {
            let manifest = root.join(relative);
            local_file(root, &manifest)?;
            driver_inputs(root, &manifest, &mut files)?;
        }
        for file in files {
            hashes.push(Digest::of(
                file.strip_prefix(root)?.as_os_str().as_encoded_bytes(),
            ));
            hashes.push(crate::hash(&file)?);
        }
        let drivers = library::compile_drivers(root, &manifests, self.target, LIMIT)
            .map_err(anyhow::Error::msg)?;
        for (index, archive) in drivers.archives.iter().enumerate() {
            let snapshot = work.path().join(format!("driver{index}.a"));
            fs::copy(archive, &snapshot)?;
            objects.push(snapshot);
        }
        let mut flags = drivers.search;
        flags.extend(drivers.flags);
        flags.extend_from_slice(&declared.libraries);
        flags.extend_from_slice(&declared.flags);
        hashes.push(Digest::of(&serde_json::to_vec(&flags)?));
        for file in &objects {
            hashes.push(crate::hash(file)?);
        }
        Ok(HostedInputs {
            declared: declared.clone(),
            axioms,
            digest: Digest::of_parts(hashes.iter().map(Digest::as_bytes)),
            objects,
            flags,
            _work: work,
        })
    }
}
