//! The cores that the interpreters of all crates share, so that many crates at once start no more of them than one does.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::process::Command;

#[cfg(all(test, target_os = "linux"))]
mod test;

/// A pipe with a byte for each core. Whoever has taken one out may use a core, and puts it back.
pub struct Cores(File);

impl Cores {
    pub fn new(count: usize) -> Result<Self> {
        let (reader, mut writer) = std::io::pipe()?;
        writer.write_all(&vec![b'.'; count])?;
        // Linux opens it once more for both, so that one descriptor is enough.
        let path = format!("/proc/self/fd/{}", reader.as_raw_fd());
        let both = File::options().read(true).write(true).open(path);
        Ok(Cores(both.context("can't open a pipe again")?))
    }

    /// Bash for a script whose descriptor 5 is the pipe, as `rattle/print.sh` expects.
    pub fn bash(&self) -> Result<Command> {
        let mut command = Command::new("bash");
        command
            .args(["-c", "exec bash \"$@\" 5<&0 </dev/null", "bash"])
            .stdin(self.0.try_clone()?);
        Ok(command)
    }
}
