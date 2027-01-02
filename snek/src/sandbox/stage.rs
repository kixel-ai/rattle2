//! Stage a worker's declared inputs in a new read-only tree.
use super::*;
use crate::files::{copy, open_lock};
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Component;

pub fn relative(path: &str) -> Result<&Path> {
    let it = Path::new(path);
    ensure!(
        !path.is_empty() && it.components().all(|it| matches!(it, Component::Normal(_))),
        "invalid staged path {path}"
    );
    Ok(it)
}

pub(super) fn mode(path: &Path, bits: u32) -> Result<()> {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(bits))?;
    Ok(())
}

/// Gives a staged file this mode, unless it has it. The file may be a hard link into the shared cache, whose mode a chmod would
/// change for every run, so another mode is an error there.
fn file_mode(path: &Path, bits: u32) -> Result<()> {
    let found = fs::symlink_metadata(path)?;
    ensure!(found.is_file(), "{} isn't a file", path.display());
    #[cfg(unix)]
    {
        let now = found.mode() & 0o777;
        if now == bits {
            return Ok(());
        }
        ensure!(
            found.nlink() == 1,
            "{} is a hard link with mode {now:o}, and needs {bits:o}",
            path.display()
        );
    }
    mode(path, bits)
}

pub(super) fn freeze(path: &Path) -> Result<()> {
    #[cfg(unix)]
    if fs::metadata(path)?.permissions().mode() & 0o777 == 0o555 {
        return Ok(());
    }
    for it in fs::read_dir(path)? {
        let it = it?;
        if it.file_type()?.is_dir() {
            freeze(&it.path())?;
        } else if it.file_type()?.is_file() {
            #[cfg(unix)]
            file_mode(
                &it.path(),
                if it.metadata()?.permissions().mode() & 0o111 != 0 {
                    0o555
                } else {
                    0o444
                },
            )?;
        }
    }
    mode(path, 0o555)
}

pub(super) fn thaw(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        #[cfg(unix)]
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                thaw(&entry.path())?;
            }
        }
    }
    Ok(())
}

pub(super) fn remove_work(dir: &Path) -> io::Result<()> {
    // An interruption after directory removal can leave just the sibling lock.
    if dir.try_exists()? {
        thaw(dir)?;
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

pub(super) fn report_cleanup(path: &Path, result: io::Result<()>) {
    if let Err(error) = result
        && error.kind() != io::ErrorKind::NotFound
    {
        eprintln!("can't clean up {}: {error}", path.display());
    }
}

pub struct Work<'a> {
    lock: Option<File>,
    pub(super) dir: PathBuf,
    commit: &'a str,
}
impl Drop for Work<'_> {
    fn drop(&mut self) {
        let result = remove_work(&self.dir).and_then(|()| {
            drop(self.lock.take());
            fs::remove_file(self.dir.with_added_extension("lock"))
        });
        report_cleanup(&self.dir, result);
    }
}

impl Sealed {
    pub(crate) fn stage(
        &self,
        files: Vec<(&str, PathBuf)>,
        image: Option<&str>,
        has_checkout: bool,
    ) -> Result<Work<'_>> {
        let gate = open_lock(self.work_root.join(".gate"))?;
        gate.lock()?;
        let dir = tempfile::Builder::new()
            .prefix(&format!("work.{}.", std::process::id()))
            .tempdir_in(&self.work_root)?;
        let lock = File::create_new(dir.path().with_added_extension("lock"))?;
        lock.lock()?;
        let work = Work {
            lock: Some(lock),
            dir: dir.keep(),
            commit: &self.commit,
        };
        drop(gate);
        for name in ["proofs", "crates", "tests", "tmp", "home", "kept"] {
            fs::create_dir(work.path(name))?;
        }
        for (path, from) in files {
            let path = match image {
                Some(name) => crate::image::place(name, path)?,
                None => relative(path)?.to_owned(),
            };
            // Older sweepers would mistake this input for an idle worker's lock.
            ensure!(!path.starts_with(".lock"), "reserved work path .lock");
            ensure!(
                !path.starts_with("tmp") && !path.starts_with("kept") && !path.starts_with("home"),
                "input in scratch space"
            );
            let to = work.path(&path);
            fs::create_dir_all(to.parent().context("missing parent")?)?;
            stage_input(&from, &to)
                .with_context(|| format!("staging {} from {}", to.display(), from.display()))?;
        }
        for entry in fs::read_dir(&work.dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && !["tmp", "home", "kept"]
                    .iter()
                    .any(|n| entry.file_name() == *n)
            {
                freeze(&entry.path())?;
            }
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&self.stdlib, work.path("stdlib"))?;
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&self.stdlib, work.path("stdlib"))?;
        if has_checkout {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&self.checkout, work.path("rattle"))?;
            #[cfg(windows)]
            std::os::windows::fs::symlink_dir(&self.checkout, work.path("rattle"))?;
        }
        mode(&work.dir, 0o555)?;
        Ok(work)
    }
}

/// Cache objects are immutable. Keep the inode shared with the cache and only copy when the
/// source is writable or the two paths are on different filesystems.
fn stage_input(from: &Path, to: &Path) -> Result<()> {
    #[cfg(unix)]
    let readonly = {
        let mode = fs::metadata(from)?.permissions().mode() & 0o777;
        mode == 0o444 || mode == 0o555
    };
    #[cfg(not(unix))]
    let readonly = false;
    if readonly {
        match fs::hard_link(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() != io::ErrorKind::CrossesDevices => return Err(error.into()),
            Err(_) => {}
        }
    }
    let mut file = File::create_new(to)?;
    copy(&mut File::open(from)?, &mut file)?;
    #[cfg(unix)]
    let executable = fs::metadata(from)?.permissions().mode() & 0o111 != 0;
    #[cfg(not(unix))]
    let executable = false;
    mode(to, if executable { 0o555 } else { 0o444 })
}

impl Work<'_> {
    pub fn path(&self, name: impl AsRef<Path>) -> PathBuf {
        self.dir.join(name)
    }
    pub fn command(&self, name: &str) -> Command {
        let mut cmd = Command::new(name);
        cmd.current_dir(&self.dir)
            .env_clear()
            .stdin(Stdio::null())
            .env("HOME", "home")
            .env("TMPDIR", "tmp")
            .env("LANG", "C.UTF-8")
            .env("TERM", "dumb")
            .env("RATTLE_COMMIT", self.commit);
        #[cfg(target_os = "linux")]
        cmd.env(
            "GLIBC_TUNABLES",
            "glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000",
        );
        cmd
    }
    pub(super) fn executable(&self, name: &str) -> Result<Command> {
        file_mode(&self.path(relative(name)?), 0o555)?;
        Ok(self.command(name))
    }
    pub(super) fn output(&self, name: &str) -> Result<File> {
        let file = self.path(destination(name)?);
        ensure!(
            fs::symlink_metadata(&file)
                .with_context(|| format!("step passed without output {name}"))?
                .is_file(),
            "invalid output {name}"
        );
        Ok(File::open(file)?)
    }
}
