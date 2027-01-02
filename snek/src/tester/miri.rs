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
pub const CONFIG: &str = ".config/nextest.toml";

/// The name of our wrapper there.
const SLOT: &str = "snek-interpreter";

/// What a rule of nextest's `scripts` starts an interpreter with, to list tests and to run one.
const WRAPPERS: [&str; 2] = ["list-wrapper", "run-wrapper"];

/// The text of a configuration of nextest, with which each interpreter first takes one of the `interpreters` slots in `slots`.
/// `--test-threads` can't bound them all. To list tests, nextest starts two for each test program, and as many programs at once as there
/// are cores, and these have the most memory. Someone's own `--test-threads` may also be more than what the gate reserved.
pub fn configuration(
    own: &str,
    slots: &Path,
    interpreters: usize,
    store: Option<&Path>,
) -> Result<String> {
    let mut all: toml::Table = toml::from_str(own).context("nextest's configuration")?;
    let profiles = all.get("profile").and_then(toml::Value::as_table);
    let rules = profiles.into_iter().flat_map(toml::Table::values);
    let mut rules = rules
        .filter_map(|it| it.get("scripts")?.as_array())
        .flatten();
    ensure!(
        !rules.any(|it| WRAPPERS.iter().any(|name| it.get(name).is_some())),
        "nextest's configuration has a wrapper script, which would replace the one that bounds Miri's interpreters"
    );
    let text = |it: &Path| {
        let it = it.to_str().map(str::to_owned);
        it.context("nextest needs paths in UTF-8")
    };
    let snek = std::env::current_exe().context("can't tell where `snek` is")?;
    let command = [
        text(&snek)?,
        crate::heavy::ENTER.to_owned(),
        text(slots)?,
        interpreters.to_string(),
    ];
    let experimental = all
        .entry("experimental")
        .or_insert_with(|| toml::Value::Array(Vec::new()));
    let experimental = experimental.as_array_mut();
    let experimental = experimental.context("nextest's `experimental` isn't a list")?;
    if !experimental
        .iter()
        .any(|it| it.as_str() == Some("wrapper-scripts"))
    {
        experimental.push("wrapper-scripts".into());
    }
    let wrapper = table(table(&mut all, "scripts")?, "wrapper")?;
    let script = table(wrapper, SLOT)?;
    script.insert("command".to_owned(), command.to_vec().into());
    // That is `cargo miri` itself.
    script.insert("target-runner".to_owned(), "within-wrapper".into());
    // Every profile has what the default one has.
    let profile = table(table(&mut all, "profile")?, "default")?;
    let rules = profile
        .entry("scripts")
        .or_insert_with(|| toml::Value::Array(Vec::new()));
    let wrappers = WRAPPERS.map(|it| (it.to_owned(), SLOT.into()));
    let mut rule: toml::Table = wrappers.into_iter().collect();
    rule.insert("filter".to_owned(), "all()".into());
    let rules = rules.as_array_mut();
    rules
        .context("nextest's `scripts` isn't a list")?
        .push(rule.into());
    if let Some(store) = store {
        table(&mut all, "store")?.insert("dir".to_owned(), text(store)?.into());
    }
    Ok(toml::to_string(&all)?)
}

fn table<'a>(all: &'a mut toml::Table, name: &str) -> Result<&'a mut toml::Table> {
    let found = all
        .entry(name)
        .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    let found = found.as_table_mut();
    found.with_context(|| format!("nextest's `{name}` isn't a table"))
}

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
/// starts one for each test, as many at once as the run may have.
pub fn interpret(
    tester: &Tester,
    target: &Target,
    folder: &Path,
    names: &BTreeSet<String>,
) -> Result<(Ended, Option<String>)> {
    // The report goes to the target folder of the checkout, which other runs share, unless a file of its own says otherwise.
    let (config, reports) = (folder.join("nextest.toml"), folder.join("nextest"));
    let own = fs::read_to_string(tester.checkout.root.join(CONFIG))?;
    let slots = tester.scratch.folder.join("interpreters");
    let text = configuration(&own, &slots, tester.interpreters, Some(&reports))?;
    fs::write(&config, text)?;
    let mut command = tester.cargo(target)?;
    command
        .args(["nextest", "run", "--config-file"])
        .arg(config)
        .args([
            "--no-fail-fast",
            "--status-level=fail",
            "--final-status-level=fail",
        ])
        // Not in `CONFIG`, which is in the key of each pass.
        .arg(format!("--test-threads={}", tester.interpreters))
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
