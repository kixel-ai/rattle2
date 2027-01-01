//! Miri, in the nightly shell of this repository's flake.

use super::attempt::{Tester, tail};
use super::process::{Environment, Processes, command};
use anyhow::{Context, Result, ensure};
use snek::testing::targets::{Target, Tool};
use snek::testing::verdict::{Ended, of_report};
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::process::Command;

/// What nextest does in Miri. Its report says how many tests of each crate passed.
const CONFIG: &str = ".config/nextest.toml";

/// `cargo miri` for a target, which still needs its arguments.
pub fn cargo(environment: &Environment, root: &Path, target: &Target) -> Result<Command> {
    let mut command = command(environment, OsStr::new("nix"), &target.environment);
    // mbx only knows the stable toolchain.
    let path = environment.get(OsStr::new("PATH"));
    let path = crate::image::without_mbx(path.context("there is no PATH")?)?;
    command.env("PATH", path).env_remove("RUSTC_WRAPPER");
    let mut shell = OsString::from(root);
    shell.push("#nightly");
    command
        .arg("develop")
        .arg(shell)
        .args(["--command", "cargo", "miri"]);
    Ok(command)
}

/// Miri's version, which has the commit of its rustc and `core` too, and what says how it runs the tests.
pub fn version(processes: &Processes, root: &Path, targets: &[Target]) -> Result<Vec<Vec<u8>>> {
    let mut miri = targets.iter().filter(|it| it.tool == Tool::Miri);
    let Some(target) = miri.next() else {
        return Ok(Vec::new());
    };
    let say = |words: &[&str]| {
        let mut command = cargo(&processes.environment, root, target)?;
        // Not our own, as Cargo would take the `core` that Miri builds there for a crate of ours.
        command.env("TMPDIR", std::env::temp_dir());
        command.args(words).current_dir(root);
        processes.output_of(command).map(String::into_bytes)
    };
    // Prepare each sysroot once before starting the parallel test jobs.
    let triples = std::iter::once(target)
        .chain(miri)
        .filter_map(|it| it.triple.as_deref());
    for triple in triples.collect::<BTreeSet<_>>() {
        say(&["setup", "--target", triple])?;
    }
    let config = fs::read(root.join(CONFIG)).context("nextest has no configuration")?;
    Ok([
        say(&["--version"])?,
        say(&["nextest", "--version"])?,
        config,
    ]
    .into())
}

/// Runs the tests of these crates, and gives how they ended, and the output if one failed. Miri has one core for a program, so nextest
/// starts one for each test.
pub fn interpret(
    tester: &Tester,
    target: &Target,
    folder: &Path,
    names: &BTreeSet<String>,
) -> Result<(Ended, Option<String>)> {
    // The report goes to the target folder of the checkout, which other runs share, unless a file of its own says otherwise.
    let (config, reports) = (folder.join("nextest.toml"), folder.join("nextest"));
    let own = fs::read_to_string(tester.checkout.root.join(CONFIG))?;
    let store = serde_json::to_string(&reports)?;
    fs::write(&config, format!("{own}\n[store]\ndir = {store}\n"))?;
    let mut command = tester.cargo(target)?;
    command
        .args(["nextest", "run", "--config-file"])
        .arg(config)
        .args([
            "--no-fail-fast",
            "--status-level=fail",
            "--final-status-level=fail",
        ])
        .args(&target.select)
        .arg("--target-dir")
        .arg(folder);
    tester.choose(&mut command, target, names)?;
    // nextest has its tests in process groups of their own, and ends them when it is asked to end.
    let done = tester.processes.run(command, false)?;
    let report = reports.join("default-miri/junit.xml");
    // 100 says that a test failed.
    ensure!(
        matches!(done.status, 0 | 100) && report.is_file(),
        "nextest ended with {}:\n{}",
        done.status,
        tail(&done.output)
    );
    let ended = of_report(&fs::read_to_string(report)?, done.status, names);
    let ended = ended.with_context(|| tail(&done.output).to_owned())?;
    let has_failed = !ended.failed.is_empty();
    Ok((ended, has_failed.then(|| tail(&done.output).to_owned())))
}
