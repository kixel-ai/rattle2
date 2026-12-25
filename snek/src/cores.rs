//! The cores that the interpreters of all crates share, so that many crates at once start no more of them than one does.

use anyhow::{Context, Result, ensure};
use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::process::Command;

#[cfg(all(test, target_os = "linux"))]
mod test;

/// A pipe with a byte for each core. Whoever has taken one out may use a core, and puts it back.
pub struct Cores(File);

impl Cores {
    pub fn new(count: usize) -> Result<Self> {
        // One with a name can be opened for both ends at once. The name is only needed until then.
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("cores");
        let made = Command::new("mkfifo").arg(&path).status();
        ensure!(
            made.context("can't start `mkfifo`")?.success(),
            "`mkfifo` failed"
        );
        let mut pipe = File::options().read(true).write(true).open(path)?;
        pipe.write_all(&vec![b'.'; count])?;
        Ok(Cores(pipe))
    }

    /// A command for this program whose descriptor 5 is the pipe, as `rattle/interpret.sh` expects.
    pub fn lend(&self, program: impl AsRef<OsStr>) -> Result<Command> {
        let mut command = Command::new("bash");
        command
            .args(["-c", "exec \"$@\" 5<&0 </dev/null", "bash"])
            .arg(program)
            .stdin(self.0.try_clone()?);
        Ok(command)
    }
}
