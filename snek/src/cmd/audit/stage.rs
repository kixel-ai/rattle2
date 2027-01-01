//! Local snapshots and proof-only workspaces. Read Git blobs directly:
//! checkout filters and archive export-ignore/export-subst can change proofs.

use crate::repo::{self, PARTS, Repo};
use crate::{Host, Selection, affected, caches, external, glue, upstream};
use anyhow::{Context, Result, ensure};
use snek::manifest::{Manifest, module_name};
use snek::session::Policy;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tempfile::TempDir;

pub(super) struct Revision {
    pub commit: String,
    pub workspace: Workspace,
    _files: TempDir,
}

impl Revision {
    pub fn open(repo: &Repo, reference: &str) -> Result<Self> {
        let git = || {
            let mut git = upstream::git(&repo.root);
            git.env("GIT_NO_LAZY_FETCH", "1")
                .env("GIT_ALLOW_PROTOCOL", "")
                .env("GIT_NO_REPLACE_OBJECTS", "1");
            git
        };
        let commit = repo::output(git().args([
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{commit}}"),
        ]))?
        .trim()
        .to_owned();
        let files = tempfile::tempdir()?;
        let listing = repo::output(git().args(["ls-tree", "-rz", &commit]))?;
        let mut request = tempfile::tempfile()?;
        let mut wanted = Vec::new();
        for item in listing.split_terminator('\0') {
            let (head, path) = item
                .split_once('\t')
                .context("invalid git ls-tree output")?;
            ensure!(
                path.split('/').all(|it| !matches!(it, "" | "." | "..")),
                "invalid Git path {path}"
            );
            let to = files.path().join(path);
            fs::create_dir_all(to.parent().context("missing parent")?)?;
            if to.file_name().is_some_and(|it| it == "snek.toml")
                || path.ends_with("/library.toml")
                || path.split('/').rev().nth(1) == Some("mir")
                || path.ends_with(".rt")
                || path.ends_with(".antt")
                || path.ends_with(".axioms")
            {
                ensure!(
                    head.starts_with("100"),
                    "{commit}: {path} is not a regular file"
                );
                let blob = head
                    .split_whitespace()
                    .next_back()
                    .context("missing Git blob")?;
                writeln!(request, "{blob}")?;
                wanted.push((blob, to));
            }
        }
        request.rewind()?;
        let mut child = git()
            .args(["cat-file", "--batch"])
            .stdin(request)
            .stdout(Stdio::piped())
            .spawn()?;
        let read = || -> Result<()> {
            let mut stream = BufReader::new(child.stdout.take().context("no git cat-file output")?);
            let mut header = String::new();
            for (blob, to) in wanted {
                header.clear();
                stream.read_line(&mut header)?;
                let size: u64 = header
                    .trim_end()
                    .strip_prefix(&format!("{blob} blob "))
                    .with_context(|| format!("missing local Git blob {blob}"))?
                    .parse()?;
                let count = std::io::copy(
                    &mut stream.by_ref().take(size),
                    &mut fs::File::create_new(to)?,
                )?;
                let mut newline = [0];
                stream.read_exact(&mut newline)?;
                ensure!(
                    count == size && newline == *b"\n",
                    "truncated Git blob {blob}"
                );
            }
            Ok(())
        };
        let result = read();
        let status = child.wait()?;
        result?;
        ensure!(status.success(), "git cat-file failed for {commit}");
        let file = files.path().join("snek.toml");
        let mut table = toml::from_str(&fs::read_to_string(&file)?)?;
        // Normalize historical roots without inheriting skips from the working copy.
        repo::adapt(&mut table, toml::Table::new())?;
        fs::write(file, toml::to_string(&table)?)?;
        let workspace = Workspace::open(files.path().to_owned(), None)
            .with_context(|| format!("reading {commit}"))?;
        Ok(Self {
            commit,
            workspace,
            _files: files,
        })
    }

    fn owns(&self, url: &str) -> bool {
        let url = url.trim_end_matches('/').to_ascii_lowercase();
        self.workspace
            .manifest
            .root()
            .repository
            .as_ref()
            .is_some_and(|repo| {
                url.trim_end_matches(".git")
                    .eq_ignore_ascii_case(&format!("https://github.com/{repo}"))
            })
    }

    pub fn check_toolchain(&self, candidate: &Revision) -> Result<()> {
        let cache = caches()?;
        let old = Repo::pins(self.workspace.manifest.root(), &cache)?;
        let new = Repo::pins(candidate.workspace.manifest.root(), &cache)?;
        ensure!(
            old.commit == new.commit
                && old.compiler == new.compiler
                && old.stdlib_hash == new.stdlib_hash
                && old.manifest == new.manifest,
            "different Rattle pins for this host: baseline {} and candidate {}",
            old.commit,
            new.commit
        );
        Ok(())
    }

    fn library(&self, name: &str) -> Result<&str> {
        let folder = self.workspace.manifest.folder(name)?;
        ensure!(
            !self.workspace.manifest.is_brought(folder)
                && self
                    .workspace
                    .root
                    .join(folder)
                    .join("src/lib.rt")
                    .is_file(),
            "{name} is not a local library at {}",
            self.commit
        );
        Ok(folder)
    }

    pub fn targets(&self, words: &[String]) -> Result<BTreeSet<String>> {
        words
            .iter()
            .map(|word| Ok(module_name(self.library(word)?)))
            .collect()
    }

    pub fn replacements(&self, targets: &BTreeSet<String>) -> Result<BTreeSet<String>> {
        let mut replace = BTreeSet::new();
        for name in targets {
            let folder = self.library(name)?;
            ensure!(
                module_name(folder) == *name,
                "candidate changed library identity for {name}"
            );
            replace.extend(
                self.workspace
                    .manifest
                    .library_chain(folder)
                    .context("missing library chain")?,
            );
        }
        Ok(replace)
    }
}

pub(super) struct Workspace {
    root: PathBuf,
    manifest: Manifest,
    externals: external::Externals,
}

#[derive(Default)]
pub(super) struct Frozen {
    pub available: BTreeSet<String>,
    pub unsupported: BTreeMap<String, String>,
    written: BTreeMap<String, repo::Written>,
}

pub(super) struct Pair {
    pub before: Host,
    pub after: Host,
    _files: TempDir,
}

impl Workspace {
    pub fn open(root: PathBuf, base: Option<&Revision>) -> Result<Self> {
        let manifest = Repo::at(root.clone())?.manifest()?;
        let (manifest, externals) = match base {
            Some(base) => external::downstream(manifest, &caches()?.join("snek"), |from| {
                base.owns(&from.git)
            })?,
            None => (manifest, external::Externals::default()),
        };
        Ok(Self {
            root,
            manifest,
            externals,
        })
    }

    pub fn compiler(&self) -> &str {
        &self.manifest.root().rattle.commit
    }

    // Check the MIR against the actual baseline inputs before translating it.
    // Snapshots have no Git index. Enumerate the same source parts directly.
    fn generate(
        repo: &Repo,
        folder: &str,
        it: &snek::manifest::Generated,
    ) -> Result<BTreeMap<String, repo::Written>> {
        let manifest = repo.manifest()?;
        let given = glue::given(repo, &manifest, it)?;
        let mut files = BTreeSet::new();
        for input in &given {
            for dep in manifest
                .declared(input)
                .context("missing generator input")?
            {
                if manifest.is_brought(&dep) || manifest.outside(&dep).is_some() {
                    continue;
                }
                let answers = manifest.oracle(&dep).and_then(|it| it.answers.as_deref());
                for part in PARTS.into_iter().chain(["stand-ins.axioms"]).chain(answers) {
                    let path = format!("{dep}/{part}");
                    if repo.root.join(&path).try_exists()? {
                        repo::walk(&repo.root, &path, &mut |file, _| {
                            files.insert(file.to_owned());
                            Ok(())
                        })?;
                    }
                }
            }
        }
        let mut sources = repo.sources_from(files)?;
        for input in &given {
            ensure!(
                !affected::is_stale(repo, &manifest, &mut sources, input)?,
                "stale baseline MIR for {input}"
            );
        }
        let generated = glue::generate(repo, &manifest, it, &[folder])?;
        // A newer generator must not silently change the baseline proofs.
        for (name, files) in &generated {
            if manifest.kept_in(name).is_none() {
                continue;
            }
            let ledger = fs::read_to_string(repo.folder(name).join("mir/sources.sha256"))?;
            let prefix = format!("{name}/");
            let expected: BTreeSet<_> = ledger
                .lines()
                .filter(|line| {
                    line.split_once("  ")
                        .and_then(|(_, file)| file.strip_prefix(&prefix))
                        .is_some_and(snek_manifest::is_rattle_part)
                })
                .map(str::to_owned)
                .collect();
            let actual: BTreeSet<_> = files
                .iter()
                .filter(|(path, _)| snek_manifest::is_rattle_part(path))
                .map(|(path, text)| format!("{}  {name}/{path}", snek::Digest::of(text.as_bytes())))
                .collect();
            ensure!(
                expected == actual,
                "{name}: generated sources differ from baseline mir/sources.sha256"
            );
        }
        Ok(generated)
    }

    /// Regenerate glue only on the caller side, before either proof. A missing
    /// local MIR package rules out its consumers, never unrelated callers.
    pub fn freeze(&self, callers: &BTreeSet<String>) -> Result<Frozen> {
        let repo = Repo::at(self.root.clone())?;
        let mut result = Frozen::default();
        let mut failed = BTreeMap::new();
        for caller in callers {
            if crate::is_native() && self.manifest.foreign(caller).is_some() {
                result.unsupported.insert(caller.clone(), "the native x86_64-linux runner requires a linked [foreign] image, which an offline caller audit cannot build".into());
                continue;
            }
            for folder in self
                .manifest
                .chain(caller)
                .context("missing caller chain")?
            {
                let Some(it) = self.manifest.generated(&folder) else {
                    continue;
                };
                if !result.written.contains_key(&folder) && !failed.contains_key(&folder) {
                    match Self::generate(&repo, &folder, it) {
                        Ok(files) => result.written.extend(files),
                        Err(error) => {
                            failed.insert(folder.clone(), format!("{folder}: {error:#}"));
                        }
                    }
                }
                if let Some(why) = failed.get(&folder) {
                    result.unsupported.insert(caller.clone(), why.clone());
                    break;
                }
                ensure!(
                    result.written.contains_key(&folder),
                    "missing generated {folder}"
                );
            }
            if !result.unsupported.contains_key(caller) {
                result.available.insert(caller.clone());
            }
        }
        Ok(result)
    }

    /// A downstream pin can name the target or a library above it. A matching
    /// module name in another repository is never enough to identify a pin.
    fn upstream<'a>(&self, folder: &str, base: &'a Revision) -> Result<Option<&'a str>> {
        let Some(pin) = self.manifest.outside(folder) else {
            return Ok(None);
        };
        if !base.owns(&pin.from.git) {
            return Ok(None);
        }
        let library = base.library(&pin.from.path)?;
        ensure!(
            library == pin.from.path,
            "external path {} differs from {library}",
            pin.from.path
        );
        Ok(Some(library))
    }

    pub fn callers(&self, base: &Revision, targets: &BTreeSet<String>) -> Result<BTreeSet<String>> {
        let mut affected = BTreeSet::new();
        let local = self.root == base.workspace.root;
        for folder in self.manifest.crates() {
            if self.manifest.is_brought(folder) || (local && targets.contains(&module_name(folder)))
            {
                continue;
            }
            for dep in self
                .manifest
                .chain(folder)
                .context("missing caller chain")?
            {
                let uses = if local {
                    self.manifest.has(&dep) && targets.contains(&module_name(&dep))
                } else if let Some(pin) = self.upstream(&dep, base)? {
                    base.workspace
                        .manifest
                        .library_chain(pin)
                        .context("missing pinned library")?
                        .iter()
                        .any(|d| targets.contains(&module_name(d)))
                } else {
                    false
                };
                if uses {
                    affected.insert(folder.to_owned());
                    break;
                }
            }
        }
        Ok(affected)
    }

    pub fn stage(
        &self,
        base: &Revision,
        candidate: &Revision,
        inputs: &Frozen,
        replace: &BTreeSet<String>,
    ) -> Result<Pair> {
        let callers = &inputs.available;
        let files = tempfile::tempdir()?;
        let before = files.path().join("baseline");
        let after = files.path().join("candidate");
        let mut frozen = BTreeMap::new();
        for caller in callers {
            for dep in self
                .manifest
                .chain(caller)
                .context("missing caller chain")?
            {
                if let Some(pin) = self.upstream(&dep, base)? {
                    for folder in base
                        .workspace
                        .manifest
                        .library_chain(pin)
                        .context("missing pinned library")?
                    {
                        insert(&mut frozen, &base.workspace, folder)?;
                    }
                } else {
                    insert(&mut frozen, self, dep)?;
                }
            }
        }
        let mut next = frozen.clone();
        for dep in replace {
            let name = module_name(dep);
            if let Some(pin) = candidate.workspace.manifest.outside(dep) {
                ensure!(
                    base.workspace
                        .manifest
                        .outside(dep)
                        .is_some_and(|old| old.from == pin.from),
                    "cannot transplant a change to external pin {name}"
                );
                insert(&mut next, &base.workspace, dep.clone())?;
                continue;
            }
            if let Some((workspace, folder)) = frozen.get(&name) {
                ensure!(
                    workspace.root == base.workspace.root
                        && !(workspace.root == self.root && callers.contains(folder)),
                    "candidate library dependency {dep} would overwrite frozen caller or downstream crate {folder}"
                );
            }
            next.insert(name, (&candidate.workspace, dep.clone()));
        }
        // Read even a dirty downstream checkout only once. The second tree
        // takes every unchanged input from the first, never from the checkout.
        let root: toml::Table = toml::from_str(&fs::read_to_string(self.root.join("snek.toml"))?)?;
        let old = materialize(&before, &root, &frozen, inputs, None)?;
        let new = materialize(
            &after,
            &root,
            &next,
            inputs,
            Some((&before, &candidate.workspace)),
        )?;
        Ok(Pair {
            before: old,
            after: new,
            _files: files,
        })
    }
}

type Sources<'a> = BTreeMap<String, (&'a Workspace, String)>;

fn insert<'a>(sources: &mut Sources<'a>, workspace: &'a Workspace, folder: String) -> Result<()> {
    let name = module_name(&folder);
    if let Some((other, path)) = sources.get(&name) {
        if let (Some(a), Some(b)) = (
            other.manifest.outside(path),
            workspace.manifest.outside(&folder),
        ) {
            ensure!(a.from == b.from, "different pins for {name}");
            // Prefer the resolved intermediate. Its dependencies may lead back
            // to a library we are substituting.
            if other.externals.place(path).is_some() {
                return Ok(());
            }
        } else {
            ensure!(
                other.root == workspace.root && path == &folder,
                "ambiguous library {folder} and {path}"
            );
        }
    }
    sources.insert(name, (workspace, folder));
    Ok(())
}

fn materialize(
    to: &Path,
    root: &toml::Table,
    sources: &Sources<'_>,
    inputs: &Frozen,
    overlay: Option<(&Path, &Workspace)>,
) -> Result<Host> {
    let mut roots = Vec::new();
    let mut pins = toml::Table::new();
    for (name, (workspace, folder)) in sources {
        let manifest = &workspace.manifest;
        let target = to.join(folder);
        if let Some(pin) = manifest.outside(folder) {
            // Only localize an intermediate if it reaches a substituted pin
            // (the only pins downstream discovery leaves without a checkout).
            // Keep all other pins external, including those shared transitively
            // with dependencies of a baseline library.
            if workspace.externals.place(folder).is_some()
                && manifest
                    .library_chain(folder)
                    .context("missing intermediate chain")?
                    .iter()
                    .any(|dep| {
                        manifest.outside(dep).is_some() && workspace.externals.place(dep).is_none()
                    })
            {
                roots.push(toml::Value::String(folder.clone()));
                fs::create_dir_all(&target)?;
                let entry = toml::Table::from_iter([
                    ("deps".to_owned(), toml::Value::try_from(&pin.deps)?),
                    ("model-only".to_owned(), pin.is_model_only.into()),
                ]);
                fs::write(target.join("snek.toml"), toml::to_string(&entry)?)?;
                for (path, bytes) in workspace.externals.files(folder)? {
                    write_source(&target, &path, &bytes)?;
                }
                continue;
            }
            let from = &pin.from;
            let entry = toml::Table::from_iter([
                ("git".to_owned(), from.git.clone().into()),
                ("rev".to_owned(), from.rev.clone().into()),
                ("path".to_owned(), from.path.clone().into()),
            ]);
            pins.insert(name.clone(), entry.into());
            continue;
        }
        if manifest.is_brought(folder) {
            continue;
        }
        let from = match overlay {
            Some((before, candidate)) if workspace.root != candidate.root => before,
            _ => &workspace.root,
        };
        let source = from.join(folder);
        roots.push(toml::Value::String(folder.clone()));
        fs::create_dir_all(&target)?;
        let mut entry: toml::Table =
            toml::from_str(&fs::read_to_string(source.join("snek.toml"))?)?;
        if entry.remove("generated").is_some() {
            let files = inputs
                .written
                .get(folder)
                .with_context(|| format!("missing frozen sources for {folder}"))?;
            for (path, text) in files {
                write_source(&target, path, text.as_bytes())?;
            }
        }
        if !inputs.available.contains(folder) {
            // Like external libraries, dependencies supply only library edges
            // and the model flag. Package and program metadata belongs to the owner.
            entry.retain(|key, _| matches!(key, "deps" | "model-only"));
        }
        fs::write(target.join("snek.toml"), toml::to_string(&entry)?)?;
        let axioms = manifest.foreign(folder).map(|it| it.axioms.as_str());
        let hosted_axioms = manifest
            .foreign(folder)
            .and_then(|it| it.hosted.as_ref())
            .map(|it| it.axioms.as_str());
        for part in PARTS
            .into_iter()
            .chain(["imports.axioms", "stand-ins.axioms"])
            .chain(axioms)
            .chain(hosted_axioms)
        {
            if !source.join(part).try_exists()? {
                continue;
            }
            repo::walk(&source, part, &mut |path, input| {
                let dest = target.join(path);
                fs::create_dir_all(dest.parent().context("missing parent")?)?;
                fs::copy(input, dest)?;
                Ok(())
            })?;
        }
    }
    let mut root = root.clone();
    root.insert("crates".into(), toml::Value::Array(roots));
    root.remove("skipped");
    // Pins into the audited repo became local crates. Any remaining pins
    // must already be present and match the hashes in the Git cache.
    root.insert("external".into(), pins.into());
    fs::write(to.join("snek.toml"), toml::to_string(&root)?)?;
    let roots: Vec<_> = inputs.available.iter().cloned().collect();
    let repo = Repo::at(to.to_owned())?;
    let pin = repo.settings()?.rattle.commit;
    Host::prepare(
        repo,
        Policy::Reuse,
        &Selection::default(),
        false,
        false,
        |manifest, cache| external::resolve_cached(manifest, cache, &roots),
    )
    .with_context(|| format!("preparing caller proofs with Rattle {pin}"))
}

fn write_source(target: &Path, path: &str, bytes: &[u8]) -> Result<()> {
    ensure!(
        Path::new(path)
            .components()
            .all(|it| matches!(it, std::path::Component::Normal(_))),
        "invalid source path {path}"
    );
    let dest = target.join(path);
    fs::create_dir_all(dest.parent().context("missing parent")?)?;
    fs::write(dest, bytes)?;
    Ok(())
}
