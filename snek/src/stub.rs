//! Programs that stand in for others in tests.
//!
//! A test can't write a script and run it: a process that another test's thread starts meanwhile has a copy of the file that is open for
//! writing, and Linux runs no such file. So what runs is always [`stub.sh`](stub.sh) of the checkout, which only reads what a test wrote.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Has the program at `path` do what `script` says, whose `$0` is `path`.
pub fn install(path: &Path, script: &str) -> io::Result<()> {
    let own = env::var_os("CARGO_MANIFEST_DIR")
        .ok_or_else(|| io::Error::other("Cargo runs the tests"))?;
    let own = PathBuf::from(own).canonicalize()?.join("src/stub.sh");
    fs::write(path.with_added_extension("sh"), script)?;
    match std::os::unix::fs::symlink(own, path) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        it => it,
    }
}
