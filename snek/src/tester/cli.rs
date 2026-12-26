//! Command-line parsing and process execution for `snek test`.

use super::environment::{Environment, inherited};
use super::{miri, process};
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::Args;
use snek::testing::targets::{Host, INTERPRETER, Tool, choose, named};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::process::ExitCode;
#[derive(Args)]
pub struct Words {
    /// Only these packages, such as `slab`, or `mir2rs` for its runtime
    #[arg(value_name = "CRATE")]
    pub crates: Vec<String>,
    /// Only on these targets: host, asan, tsan, wasm32, armv7, miri, interp, or one that host has, such as avx2
    #[arg(long = "target", value_name = "TARGET", value_delimiter = ',')]
    pub targets: Vec<String>,
    /// Take no earlier pass, and record none
    #[arg(long, env = "RATTLE2_NO_CACHE", value_parser = clap::builder::FalseyValueParser::new())]
    pub no_cache: bool,
    /// Run Cargo with these arguments in this folder instead, as the one target does. No pass counts
    #[arg(last = true, value_name = "CARGO_ARGUMENT", conflicts_with = "crates")]
    pub cargo: Vec<OsString>,
}

impl Words {
    /// Whether Rattle's own interpreter runs the crates too.
    pub fn is_interpreted(&self) -> bool {
        self.targets.iter().any(|it| it == INTERPRETER)
    }

    /// Fails before anything runs if this host can't run one of the targets.
    pub fn check(&self) -> Result<()> {
        if self.cargo.is_empty() {
            choose(&host(&inherited())?.0, &self.targets)?;
        }
        Ok(())
    }

    /// Whether there is anything else to do.
    pub fn is_only_interpreted(&self) -> bool {
        self.is_interpreted() && self.targets.iter().all(|it| it == INTERPRETER)
    }
}

/// This host, and what its rustc says of itself.
pub(super) fn host(environment: &Environment) -> Result<(Host, String)> {
    let mut rustc = process::command(environment, OsStr::new("rustc"), &BTreeMap::new());
    let said = rustc.arg("-vV").output().context("can't start rustc")?;
    ensure!(said.status.success(), "rustc doesn't say its version");
    let said = String::from_utf8(said.stdout)?;
    let triple = said.lines().find_map(|it| it.strip_prefix("host: "));
    let host = Host {
        arch: std::env::consts::ARCH,
        os: std::env::consts::OS,
        triple: triple.context("rustc doesn't name its host")?.to_owned(),
    };
    Ok((host, said))
}

/// Runs Cargo as a target does, with someone's own arguments, such as on tests of other repositories.
pub(super) fn run_cargo(words: &Words) -> Result<ExitCode> {
    use std::os::unix::process::CommandExt;
    let [name] = &words.targets[..] else {
        bail!("say with one --target how Cargo runs");
    };
    let environment = inherited();
    let host = host(&environment)?.0;
    let target = named(&host, name)?;
    let mut cargo = match target.tool {
        Tool::Cargo => process::command(&environment, OsStr::new("cargo"), &target.environment),
        Tool::Miri => {
            let has = |start: &str| {
                let mut words = words.cargo.iter().map(|it| it.to_string_lossy());
                words.any(|it| it.starts_with(start))
            };
            ensure!(
                !(has("--workspace") && (has("-p") || has("--package"))),
                "Cargo ignores -p next to --workspace, and all tests would run; select a crate with -E 'package(NAME)'"
            );
            miri::cargo(&environment, &Repo::find()?.root, &target)?
        }
    };
    if let (Some(triple), Tool::Cargo) = (&target.triple, target.tool) {
        cargo.env("CARGO_BUILD_TARGET", triple);
    }
    if let (Some(emulator), Tool::Cargo) = (target.emulator, target.tool) {
        let triple = target.triple.as_ref().unwrap_or(&host.triple);
        let name = triple.to_uppercase().replace('-', "_");
        cargo
            .env(format!("CARGO_TARGET_{name}_RUNNER"), emulator)
            .env("RATTLE2_EMULATOR", emulator);
    }
    if let Some(it) = target.cpu {
        cargo.env("QEMU_CPU", it);
    }
    process::leave_no_cores()?;
    // What comes after `--` is for the tests.
    let own = words.cargo.iter().take_while(|it| *it != "--");
    let rest = words.cargo.iter().skip_while(|it| *it != "--");
    let error = cargo.args(own).args(&target.arguments).args(rest).exec();
    Err(anyhow!(error).context("can't start Cargo"))
}
