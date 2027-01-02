//! File primitives shared by the cache and the worker.
use anyhow::{Context, Result};
use sha2::{Digest as _, Sha256};
use snek_manifest::Digest;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::Path;

/// Reads or writes, and hashes what goes by.
pub struct Hashing<T> {
    inner: T,
    hasher: Sha256,
}

impl<T> Hashing<T> {
    pub fn new(inner: T) -> Self {
        Hashing {
            inner,
            hasher: Sha256::new(),
        }
    }

    pub fn digest(self) -> Digest {
        Digest::from_hash(self.hasher.finalize().into())
    }
}

impl<T: Write> Write for Hashing<T> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.inner.write(bytes)?;
        self.hasher.update(bytes.get(..count).unwrap_or(bytes));
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// The hash of what is in a file.
pub fn hash(mut file: &File) -> Result<Digest> {
    let mut hashing = Hashing::new(io::sink());
    copy(&mut file, &mut hashing)?;
    Ok(hashing.digest())
}

/// `io::copy` with room for more bytes at once.
pub fn copy(from: &mut impl Read, to: &mut impl Write) -> Result<u64> {
    Ok(io::copy(&mut BufReader::with_capacity(1 << 20, from), to)?)
}

/// Truncating a lock file on open conflicts with an existing lock on Windows.
pub fn open_lock(path: impl AsRef<Path>) -> Result<File> {
    let path = path.as_ref();
    File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .with_context(|| format!("can't open {}", path.display()))
}

/// A file that this has locked alone, and unlocks before it closes. A process that another thread starts has a copy of each open file
/// until it runs its program, and closing ours alone would leave the lock to that copy.
pub struct Held(File);

impl Held {
    pub(crate) fn lock(file: File) -> io::Result<Self> {
        file.lock()?;
        Ok(Self(file))
    }

    /// `None` if someone else has it.
    pub fn take(file: File) -> io::Result<Option<Self>> {
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(error)) => Err(error),
        }
    }

    pub fn file(&self) -> &File {
        &self.0
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // Closing it comes next, which is all that would be left to do.
        let _ = self.0.unlock();
    }
}
