//! The narrow bridge to the verified native Rattle trust-boundary checker.
//!
//! The planner remains a convenience layer. When `SNEK_RUNNER` names the
//! native executable, this bridge gives it the complete manifest that the
//! planner constructed. The executable reads the checkout again and refuses
//! omitted files, changed or swapped hashes, and lying classifications.

use anyhow::{Context, Result, bail, ensure};
use snek::plan::Crate;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn validate(root: &Path, crates: &[Crate], action: &str) -> Result<()> {
    let binary = std::env::var_os("SNEK_RUNNER")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            let path = root.join(".tmp/proofs/snek_runner");
            path.is_file().then_some(path)
        });
    let Some(binary) = binary else { return Ok(()) };
    let mut command = Command::new(binary);
    command
        .arg(root)
        .arg(action)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().context("can't start SNEK_RUNNER")?;
    let mut input = String::from("snek-runner-v1\n");
    let mut seen = BTreeSet::new();
    for one in crates {
        if !seen.insert(one.folder.clone()) {
            continue;
        }
        for (path, digest) in &one.files {
            let is_program = one.of_program.contains(path);
            input.push_str("file\t");
            input.push_str(&one.folder);
            input.push('\t');
            input.push_str(path);
            input.push('\t');
            input.push_str(&digest.to_string());
            input.push('\t');
            input.push(if one.is_foreign { '1' } else { '0' });
            input.push('\t');
            input.push(if is_program { '1' } else { '0' });
            input.push('\n');
        }
    }
    let mut stdin = child.stdin.take().context("SNEK_RUNNER has no stdin")?;
    stdin
        .write_all(input.as_bytes())
        .context("can't send the native manifest")?;
    drop(stdin);
    let output = child
        .wait_with_output()
        .context("SNEK_RUNNER failed to wait")?;
    ensure!(
        output.status.success(),
        "snek-runner refused the candidate: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let shown = String::from_utf8_lossy(&output.stdout);
    if !shown.starts_with("ok ") {
        bail!("snek-runner returned an invalid response");
    }
    Ok(())
}
