//! Command-line parsing and process execution for `snek test`.

use super::environment::{Environment, inherited, which};
use super::scratch::Scratch;
use super::{miri, process};
use crate::repo::Repo;
use anyhow::{Context, Result, anyhow, bail, ensure};
use clap::Args;
use snek::testing::targets::{Chosen, Host, INTERPRETER, Tool, choose, named};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// How many tests nextest runs at once.
const THREADS: &str = "NEXTEST_TEST_THREADS";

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
    /// Only print how many interpreters a run of Miri may have at once, and how many MiB of memory to reserve for it
    #[arg(long, conflicts_with_all = ["crates", "cargo", "targets"])]
    pub miri_budget: bool,
    /// Allow testing stale MIR for local debugging.
    #[arg(long)]
    pub allow_stale_mir: bool,
}

const SIMD128_REFUSED: &str =
    "simd128 failed the rustc probe (#887). Use --target wasm32 or upgrade rustc.";

impl Words {
    /// Only this repository has the wire_simd refusal fixture.
    pub(super) fn select_simd128(&self, chosen: &mut Chosen, has_translator: bool) -> Result<()> {
        if chosen
            .targets
            .iter()
            .any(|it| it.name == "simd128" && !it.refuses.is_empty())
        {
            if has_translator {
                eprintln!("simd128: checking only the wire_simd compile error (#887)");
            } else {
                ensure!(self.targets.is_empty(), "{SIMD128_REFUSED}");
                chosen.targets.retain(|it| it.name != "simd128");
                chosen.skipped.push(("simd128", SIMD128_REFUSED));
            }
        }
        Ok(())
    }

    /// Whether Rattle's own interpreter runs the crates too.
    pub fn is_interpreted(&self) -> bool {
        self.targets.iter().any(|it| it == INTERPRETER)
    }

    /// Whether this run needs the AArch32 personality probe on AArch64 Linux.
    pub fn wants_armv7(&self) -> bool {
        self.targets.is_empty() || self.targets.iter().any(|it| it == "armv7")
    }

    /// Fails before anything runs if this host can't run one of the targets.
    pub fn check(&self) -> Result<(Host, String)> {
        let environment = inherited();
        let found = host(&environment, self)?;
        if self.cargo.is_empty() && self.is_interpreted() {
            self.choose(&found.0, &environment)?;
        }
        Ok(found)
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
fn host(environment: &Environment, words: &Words) -> Result<(Host, String)> {
    let program = environment
        .get(OsStr::new("RUSTC"))
        .map_or(OsStr::new("rustc"), OsString::as_os_str);
    let rustc = || process::command(environment, program, &BTreeMap::new());
    let said = rustc().arg("-vV").output().context("can't start rustc")?;
    ensure!(said.status.success(), "rustc doesn't say its version");
    let said = String::from_utf8(said.stdout)?;
    let triple = said.lines().find_map(|it| it.strip_prefix("host: "));
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    // On ARM64, Linux rejects a 32-bit personality when it can't execute AArch32 programs.
    let has_aarch32 = match (arch, os) {
        ("arm", "linux") => true,
        ("aarch64", "linux") if words.wants_armv7() => {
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
    let wants_simd128 = words.targets.is_empty()
        || words
            .targets
            .iter()
            .any(|it| matches!(it.as_str(), "host" | "simd128"));
    let has_simd128 = wants_simd128
        && mir2rs::wasm_simd128_lshr_ok(rustc(), "wasm32-wasip1").unwrap_or_else(|error| {
            eprintln!("simd128 probe failed: {error}");
            false
        });
    if wants_simd128 && !has_simd128 {
        eprintln!(
            "simd128: {} failed the wasm32 right-shift probe (#887). Drop +simd128 or upgrade rustc.",
            said.lines().next().unwrap_or("rustc")
        );
    }
    let host = Host {
        arch,
        os,
        triple: triple.context("rustc doesn't name its host")?.to_owned(),
        has_aarch32,
        has_simd128,
    };
    Ok((host, said))
}

/// The place after `nextest run` or `nextest list` in these arguments of Cargo.
pub(super) fn after_nextest(words: &[OsString]) -> Option<usize> {
    let at = words
        .iter()
        .position(|it| it == "nextest")?
        .checked_add(1)?;
    let lists = ["run", "r", "list", "l"];
    let does = words
        .get(at)
        .is_some_and(|it| lists.iter().any(|name| it == name));
    does.then_some(at)?.checked_add(1)
}

/// Takes an option with a value out of these arguments, in either of its forms.
pub(super) fn take_option(words: &mut Vec<OsString>, name: &str) -> Result<Option<OsString>> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let value = |it: &OsString| {
        let rest = it.as_bytes().strip_prefix(name.as_bytes())?;
        Some(OsString::from_vec(rest.strip_prefix(b"=")?.to_vec()))
    };
    let Some(at) = words
        .iter()
        .position(|it| it == name || value(it).is_some())
    else {
        return Ok(None);
    };
    let word = words.remove(at);
    if let Some(value) = value(&word) {
        return Ok(Some(value));
    }
    ensure!(at < words.len(), "{name} has no value");
    Ok(Some(words.remove(at)))
}

/// Writes the configuration that nextest would read for these arguments, and has it bound Miri's interpreters. It replaces a
/// `--config-file` among them.
fn bound_interpreters(
    environment: &Environment,
    words: &mut Vec<OsString>,
    folder: &Path,
    interpreters: usize,
) -> Result<PathBuf> {
    let own = if let Some(path) = take_option(words, "--config-file")? {
        let path = PathBuf::from(path);
        fs::read_to_string(&path).with_context(|| path.display().to_string())?
    } else {
        let mut locate = process::command(environment, OsStr::new("cargo"), &BTreeMap::new());
        locate.args(["locate-project", "--workspace", "--message-format=plain"]);
        if let Some(path) = take_option(&mut words.clone(), "--manifest-path")? {
            locate.arg("--manifest-path").arg(path);
        }
        let found = locate.output().context("can't start cargo")?;
        ensure!(
            found.status.success(),
            "Cargo finds no workspace: {}",
            String::from_utf8_lossy(&found.stderr).trim()
        );
        let manifest = PathBuf::from(String::from_utf8(found.stdout)?.trim_end());
        let root = manifest.parent().context("the workspace has no folder")?;
        match fs::read_to_string(root.join(miri::CONFIG)) {
            Ok(it) => it,
            Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error).context(miri::CONFIG),
        }
    };
    let text = miri::configuration(&own, &folder.join("interpreters"), interpreters, None)?;
    let config = folder.join("nextest.toml");
    fs::write(&config, text)?;
    Ok(config)
}

/// Runs Cargo as a target does, with someone's own arguments, such as on tests of other repositories.
pub(super) fn run_cargo(words: &Words, host: &Host) -> Result<ExitCode> {
    use std::os::unix::process::CommandExt;
    let [name] = &words.targets[..] else {
        bail!("say with one --target how Cargo runs");
    };
    let environment = inherited();
    let target = named(host, name)?;
    ensure!(name != "simd128" || host.has_simd128, "{SIMD128_REFUSED}");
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
    let mut own: Vec<OsString> = own.cloned().collect();
    if target.tool == Tool::Miri {
        let interpreters = crate::jobs::miri()?.interpreters;
        // A `--test-threads` among their arguments, in any of its forms, outranks this, but starts no more at once.
        cargo.env(THREADS, interpreters.to_string());
        if let Some(at) = after_nextest(&own) {
            let scratch = Scratch::new(&Repo::find()?.root, 1, 1)?;
            let config = bound_interpreters(&environment, &mut own, &scratch.folder, interpreters)?;
            own.splice(at..at, ["--config-file".into(), config.into()]);
            scratch.leave()?;
        }
    }
    let rest = words.cargo.iter().skip_while(|it| *it != "--");
    let error = cargo.args(own).args(&target.arguments).args(rest).exec();
    Err(anyhow!(error).context("can't start Cargo"))
}
