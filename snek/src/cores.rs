//! Interpreter slots shared by all the steps of one run.

use anyhow::{Result, ensure};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use crate::store::Held;

#[cfg(all(test, unix))]
mod test;

pub struct Cores {
    pub descriptor: File,
    path: PathBuf,
    _folder: tempfile::TempDir,
}

impl Cores {
    pub fn new(count: usize) -> Result<Self> {
        ensure!(count > 0, "no interpreter slots");
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("cores");
        let mut descriptor = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)?;
        for index in 0..count {
            File::create_new(folder.path().join(index.to_string()))?;
        }
        if count > 1 {
            File::create_new(folder.path().join("turn"))?;
        }
        descriptor.write_all(&u64::try_from(count)?.to_le_bytes())?;
        descriptor.write_all(folder.path().as_os_str().as_encoded_bytes())?;
        Ok(Self {
            descriptor,
            path,
            _folder: folder,
        })
    }

    /// The native runner opens this once and passes it to each worker as fd 5.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(unix)]
fn acquire(descriptor: &File) -> Result<Held> {
    use std::os::unix::{ffi::OsStrExt, fs::FileExt};

    // Even across workers the offset belongs to the same open file description.
    let len = usize::try_from(descriptor.metadata()?.len())?;
    ensure!(
        (9..=8usize.saturating_add(libc::PATH_MAX as usize)).contains(&len),
        "invalid interpreter slot descriptor"
    );
    let mut bytes = vec![0; len];
    descriptor.read_exact_at(&mut bytes, 0)?;
    let (count, path) = bytes.split_at(8);
    let count = usize::try_from(u64::from_le_bytes(count.try_into()?))?;
    let folder = Path::new(std::ffi::OsStr::from_bytes(path));
    ensure!(
        count > 0 && folder.is_absolute(),
        "invalid interpreter slot pool"
    );

    // Each lock needs its own open file description. The kernel drops it even
    // on SIGKILL. File::open here would make exclusive flock fail on NFS.
    let open = |path| File::options().read(true).write(true).open(path);
    if count == 1 {
        return Ok(Held::lock(open(folder.join("0"))?)?);
    }
    // Only one contender scans, even across processes. Waiting on a particular
    // busy slot could idle every other core for the duration of the longest case.
    let _turn = Held::lock(open(folder.join("turn"))?)?;
    loop {
        for index in 0..count {
            if let Some(slot) = Held::take(open(folder.join(index.to_string()))?)? {
                return Ok(slot);
            }
        }
        // Keep cross-worker handoff below the cost of a short interpreter job
        // (see the single-CPU measurements in PR #798).
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

pub fn using<T>(descriptor: &File, run: impl FnOnce() -> Result<T>) -> Result<T> {
    #[cfg(unix)]
    let _slot = acquire(descriptor)?;
    #[cfg(not(unix))]
    let _ = descriptor;
    run()
}
