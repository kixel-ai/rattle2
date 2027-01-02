//! Age-only caches and the separate release budget. Discover everything before
//! taking opening. Detach frozen tools under it, then walk and thaw them outside it.

use super::*;
use crate::store::{Held, open_lock, thaw};
use std::fs::File;

struct Candidate {
    path: PathBuf,
    version: Version,
    pin: Option<Digest>,
    count: bool,
}

#[derive(Default)]
pub(super) struct Extras {
    files: Vec<Candidate>,
    dirs: Vec<Candidate>,
    releases: Vec<Candidate>,
    tools: Vec<(PathBuf, Digest, Option<Version>)>,
    remote: Vec<Candidate>,
    /// What the repository here pins, which stays however old.
    current: BTreeSet<Digest>,
}

/// Don't follow links into a different cache. Disappearing directories are normal.
fn entries(folder: &Path) -> Result<Vec<(PathBuf, fs::Metadata)>> {
    let mut files = Vec::new();
    if folder.is_symlink() {
        return Ok(files);
    }
    if let Some(entries) = there(fs::read_dir(folder))? {
        for entry in entries {
            if let Some(entry) = there(entry)?
                && let Some(meta) = there(entry.metadata())?
            {
                files.push((entry.path(), meta));
            }
        }
    }
    Ok(files)
}

impl Extras {
    pub(super) fn read(root: &Path, limits: Limits, now: SystemTime) -> Result<Self> {
        let mut scan = Self::default();
        let mut age = |name: &str, suffix: &str| -> Result<()> {
            let folder = root.join(name);
            if folder.is_symlink() {
                return Ok(());
            }
            for (key, meta) in files(&folder, suffix)? {
                let version = Version::of(&meta)?;
                if name == UNPACKING || is_old(version.at, limits, now) {
                    scan.files.push(Candidate {
                        path: folder.join(format!("{key}{suffix}")),
                        version,
                        pin: (name == UNPACKING).then_some(key),
                        count: name == "status",
                    });
                }
            }
            Ok(())
        };
        for name in [UNPACKING, "roots", "status"] {
            age(name, "")?;
        }
        for suffix in Kind::ALL.map(Kind::suffix).into_iter().chain([OLD_MIR]) {
            age("mir", suffix)?;
        }
        let runners = root.join("runners");
        if !runners.is_symlink() {
            // A failed bootstrap can leave just a lock. Even a waiting installer pins its key.
            for (key, meta) in files(&runners, ".lock")? {
                let dir = runners.join(key.to_string());
                let version = Version::of(&meta)?;
                let used = Version::read(&dir)?.map_or(version.at, |it| it.at);
                if is_old(used, limits, now) {
                    scan.files.push(Candidate {
                        path: dir.with_extension("lock"),
                        version,
                        pin: Some(key),
                        count: true,
                    });
                }
            }
            for (key, meta) in files(&runners, ".installed")? {
                let path = runners.join(format!("{key}.installed"));
                let target = fs::read_to_string(&path).ok().and_then(|it| {
                    it.split_whitespace()
                        .last()
                        .and_then(|s| s.parse::<Digest>().ok())
                });
                let version = Version::of(&meta)?;
                let used = target
                    .and_then(|it| Version::read(&runners.join(it.to_string())).ok().flatten())
                    .map_or(version.at, |it| it.at);
                if is_old(used, limits, now) {
                    scan.files.push(Candidate {
                        path,
                        version,
                        pin: target.or(Some(key)),
                        count: true,
                    });
                }
            }
            for (key, meta) in files(&runners, "")? {
                if meta.is_dir() && is_old(meta.modified()?, limits, now) {
                    scan.dirs.push(Candidate {
                        path: runners.join(key.to_string()),
                        version: Version::of(&meta)?,
                        pin: Some(key),
                        count: true,
                    });
                }
            }
        }
        for (name, length) in [("hosted", 64), ("git", 40)] {
            for (path, meta) in entries(&root.join(name))? {
                let Some(id) = path.file_name().and_then(|it| it.to_str()) else {
                    continue;
                };
                if meta.is_dir()
                    && id.len() == length
                    && id.bytes().all(|it| it.is_ascii_hexdigit())
                {
                    let key = if name == "git" {
                        crate::external::commit_key(id)
                    } else {
                        id.parse()?
                    };
                    scan.tool(path, key, limits, now)?;
                }
            }
        }
        for folder in RELEASES {
            for (path, meta) in entries(&root.join(folder))? {
                if meta.is_file() {
                    scan.releases.push(Candidate {
                        path,
                        version: Version::of(&meta)?,
                        pin: None,
                        count: true,
                    });
                }
            }
        }
        scan.releases
            .sort_by(|a, b| (a.version.at, &a.path).cmp(&(b.version.at, &b.path)));
        let rattle = root.join("rattle");
        if !rattle.is_symlink() && rattle.is_dir() {
            if let Ok(repo) = crate::Repo::find() {
                scan.current.insert(crate::toolchain::commit_key(
                    &repo.settings()?.rattle.commit,
                ));
            }
            for (path, meta) in entries(&rattle)? {
                let Some(commit) = path.file_name().and_then(|it| it.to_str()) else {
                    continue;
                };
                if !meta.is_dir()
                    || commit.len() != 40
                    || !commit.bytes().all(|it| it.is_ascii_hexdigit())
                {
                    continue;
                }
                let pin = crate::toolchain::commit_key(commit);
                scan.tool(path, pin, limits, now)?;
            }
            for (path, meta) in entries(&rattle.join("remote"))? {
                if meta.is_dir() && is_old(meta.modified()?, limits, now) {
                    scan.remote.push(Candidate {
                        path,
                        version: Version::of(&meta)?,
                        pin: None,
                        count: true,
                    });
                }
            }
        }
        let tools = root.join(TOOLS);
        if !tools.is_symlink() && tools.is_dir() {
            let pinned = match crate::Repo::find() {
                Ok(repo) => crate::Repo::tool_pin(Some(&repo.settings()?)),
                Err(_) => crate::Repo::tool_pin(None),
            };
            // A repository without one for this host spares none.
            scan.current.extend(pinned.ok().map(|it| it.sha256));
            for (key, meta) in files(&tools, "")? {
                if meta.is_dir() {
                    scan.tool(tools.join(key.to_string()), key, limits, now)?;
                }
            }
        }
        Ok(scan)
    }

    /// Takes a folder of frozen tools for old if nothing says that a run used it lately.
    fn tool(&mut self, path: PathBuf, pin: Digest, limits: Limits, now: SystemTime) -> Result<()> {
        let stamp = path.with_extension("used");
        if stamp.is_symlink() {
            return Ok(());
        }
        let used = Version::read(&stamp)?;
        if used.as_ref().is_none_or(|it| is_old(it.at, limits, now)) {
            self.tools.push((path, pin, used));
        }
        Ok(())
    }

    pub(super) fn remove(
        self,
        pins: &BTreeSet<Digest>,
        done: &mut Collected,
        dry: bool,
        gate: File,
        limits: Limits,
        now: SystemTime,
    ) -> Result<()> {
        let mut detached = Vec::new();
        let mut detach = |path: PathBuf| -> Result<()> {
            if dry {
                detached.push((path, None));
            } else {
                // macOS refuses to rename a directory that is itself read-only.
                // Thaw it before detaching so cleanup works for frozen toolchains
                // on every Unix host.
                thaw(&path)?;
                let tmp =
                    tempfile::tempdir_in(path.parent().context("cache folder has a parent")?)?;
                // On Unix moving a frozen directory across parents needs write access
                // to its "..". Windows cannot rename over an existing directory.
                #[cfg(unix)]
                let to = tmp.path().to_owned();
                #[cfg(not(unix))]
                let to = tmp.path().join("old");
                if there(fs::rename(path, &to))?.is_some() {
                    detached.push((to, Some(tmp)));
                }
            }
            Ok(())
        };
        for (path, key, used) in self.tools {
            let stamp = path.with_extension("used");
            if path.is_symlink() || path.parent().is_some_and(Path::is_symlink) {
                continue;
            }
            let Some(used) = used else {
                // Give installations made before we recorded use one full age interval.
                if !dry && path.is_dir() {
                    match File::create_new(&stamp) {
                        Ok(file) => file.set_modified(now)?,
                        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                        Err(error) => return Err(error.into()),
                    }
                }
                continue;
            };
            if !self.current.contains(&key) && !pins.contains(&key) && used.unchanged(&stamp)? {
                detach(path)?;
                if !dry {
                    there(fs::remove_file(stamp))?;
                }
                done.discard(used.size);
            }
        }
        for dir in self.dirs {
            if dir.eligible(pins)? {
                detach(dir.path)?;
            }
        }
        for file in self.files {
            if file.eligible(pins)? {
                file.remove(done, dry)?;
            }
        }
        drop(gate);
        for (dir, _temp) in detached {
            done.tree(&dir, dry)?;
        }
        for dir in self.remote {
            let lock_path = dir.path.with_added_extension("lock");
            let parent = dir.path.parent().context("remote directory has a parent")?;
            if parent.is_symlink()
                || parent.parent().is_some_and(Path::is_symlink)
                || lock_path.is_symlink()
                || dir.path.is_symlink()
            {
                continue;
            }
            // on.sh truncates this file before each command. rsync may have
            // restored the directory's old mtime even on a very recent upload.
            let used = Version::read(&lock_path)?;
            // Held until its folder is gone.
            let _held = if dry && used.is_none() {
                None
            } else {
                let Some(held) = Held::take(open_lock(&lock_path)?)? else {
                    continue;
                };
                if used.is_some() && !is_old(held.file().metadata()?.modified()?, limits, now) {
                    continue;
                }
                Some(held)
            };
            // Keep the lock file in place. A waiter may already have opened it.
            if dir.version.unchanged(&dir.path)? {
                done.tree(&dir.path, dry)?;
            }
        }
        let mut left = self
            .releases
            .iter()
            .map(|it| it.version.size)
            .fold(0, u64::saturating_add);
        for file in self.releases {
            if (is_old(file.version.at, limits, now) || left > limits.size)
                && file.eligible(pins)?
            {
                left = left.saturating_sub(file.version.size);
                file.remove(done, dry)?;
            }
        }
        done.left = done.left.saturating_add(left);
        Ok(())
    }
}

impl Candidate {
    fn eligible(&self, pins: &BTreeSet<Digest>) -> Result<bool> {
        Ok(!self.pin.is_some_and(|key| pins.contains(&key))
            && self.version.unchanged(&self.path)?)
    }

    fn remove(self, done: &mut Collected, dry: bool) -> Result<()> {
        if (dry || there(fs::remove_file(self.path))?.is_some()) && self.count {
            done.discard(self.version.size);
        }
        Ok(())
    }
}

impl Collected {
    fn discard(&mut self, size: u64) {
        self.copies = self.copies.saturating_add(1);
        self.freed = self.freed.saturating_add(size);
    }

    fn tree(&mut self, dir: &Path, dry: bool) -> Result<()> {
        let mut stack = vec![dir.to_owned()];
        while let Some(folder) = stack.pop() {
            for (path, meta) in entries(&folder)? {
                if meta.is_dir() {
                    stack.push(path);
                } else {
                    self.discard(meta.len());
                }
            }
        }
        if !dry {
            thaw(dir)?;
            fs::remove_dir_all(dir)?;
        }
        Ok(())
    }
}
