//! Command-line parsing and process execution for `snek test`.

use super::environment::{Environment, inherited, which};
use super::{miri, process};
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::Args;
use snek::testing::targets::{Chosen, Host, INTERPRETER, Tool, choose, named};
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
    /// Require all named group members and the tools for every native target
    #[arg(long)]
    pub strict_targets: bool,
    /// Take no earlier pass, and record none
    #[arg(long, env = "SNEK_NO_CACHE", value_parser = clap::builder::FalseyValueParser::new())]
    pub no_cache: bool,
    /// Run Cargo with these arguments in this folder instead, as the one target does. No pass counts
    #[arg(last = true, value_name = "CARGO_ARGUMENT", conflicts_with = "crates")]
    pub cargo: Vec<OsString>,
    /// Allow testing stale MIR for local debugging.
    #[arg(long)]
    pub allow_stale_mir: bool,
}

impl Words {
    /// Whether Rattle's own interpreter runs the crates too.
    pub fn is_interpreted(&self) -> bool {
        self.targets.iter().any(|it| it == INTERPRETER)
    }

    /// Whether this run needs the AArch32 personality probe on AArch64 Linux.
    pub fn wants_armv7(&self) -> bool {
        self.targets.is_empty() || self.targets.iter().any(|it| it == "armv7")
    }

    /// Fails before anything runs if this host can't run one of the targets.
    pub fn check(&self) -> Result<()> {
        if self.cargo.is_empty() {
            let environment = inherited();
            self.choose(&host(&environment, self.wants_armv7())?.0, &environment)?;
        }
        Ok(())
    }

    pub(super) fn choose(&self, host: &Host, environment: &Environment) -> Result<Chosen> {
        if self.strict_targets && self.wants_armv7() && host.arch == "aarch64" && host.os == "linux"
        {
            ensure!(
                which(environment, "linux32").is_some(),
                "armv7 needs linux32 to probe AArch32 support"
            );
        }
        let chosen = choose(host, &self.targets)?;
        if self.strict_targets {
            // The default spans mutually exclusive architectures. An explicit group asks for every member.
            if !self.targets.is_empty()
                && let Some((name, why)) = chosen.skipped.first()
            {
                bail!("can't skip {name} with --strict-targets: {why}");
            }
            for target in &chosen.targets {
                require_runner(target, environment)?;
            }
        }
        Ok(chosen)
    }

    /// Whether there is anything else to do.
    pub fn is_only_interpreted(&self) -> bool {
        self.is_interpreted() && self.targets.iter().all(|it| it == INTERPRETER)
    }
}

fn require_runner(
    target: &snek::testing::targets::Target,
    environment: &Environment,
) -> Result<()> {
    if let Some(tool) = target.emulator {
        ensure!(
            which(environment, tool).is_some(),
            "{} needs {tool} on PATH",
            target.name
        );
    }
    Ok(())
}

/// This host, and what its rustc says of itself.
pub(super) fn host(environment: &Environment, wants_armv7: bool) -> Result<(Host, String)> {
    let mut rustc = process::command(environment, OsStr::new("rustc"), &BTreeMap::new());
    let said = rustc.arg("-vV").output().context("can't start rustc")?;
    ensure!(said.status.success(), "rustc doesn't say its version");
    let said = String::from_utf8(said.stdout)?;
    let triple = said.lines().find_map(|it| it.strip_prefix("host: "));
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    // On ARM64, Linux rejects a 32-bit personality when it can't execute AArch32 programs.
    let has_aarch32 = match (arch, os) {
        ("arm", "linux") => true,
        ("aarch64", "linux") if wants_armv7 => {
            let status = process::command(environment, OsStr::new("linux32"), &BTreeMap::new())
                .arg("true")
                .output()
                .map(|it| it.status.success());
            match status {
                Ok(it) => it,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
                Err(error) => return Err(error).context("can't probe AArch32 with linux32 true"),
            }
        }
        _ => false,
    };
    let host = Host {
        arch,
        os,
        triple: triple.context("rustc doesn't name its host")?.to_owned(),
        has_aarch32,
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
    let host = host(&environment, name == "armv7")?.0;
    let target = named(&host, name)?;
    if words.strict_targets {
        require_runner(&target, &environment)?;
    }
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
            .env("SNEK_EMULATOR", emulator);
    }
    if let Some(it) = target.cpu {
        cargo.env("QEMU_CPU", it);
    }
    if target.name == "asan" {
        super::environment::probe_asan(&environment, &target.environment)?;
    }
    process::leave_no_cores()?;
    // What comes after `--` is for the tests.
    let own = words.cargo.iter().take_while(|it| *it != "--");
    let rest = words.cargo.iter().skip_while(|it| *it != "--");
    let error = cargo.args(own).args(&target.arguments).args(rest).exec();
    Err(anyhow!(error).context("can't start Cargo"))
}
