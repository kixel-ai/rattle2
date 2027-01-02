//! The `snek host` command.

use super::super::*;
use snek::manifest::RootExt as _;

pub(crate) fn list(program: Option<String>, stale: bool) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    if stale {
        for (name, _) in affected::stale_programs(&repo, &manifest)? {
            println!("{name}");
        }
        return Ok(ExitCode::SUCCESS);
    }
    let lines: Vec<_> = match program {
        Some(it) => manifest
            .chain(manifest.folder(&it)?)
            .context("it is a crate")?,
        None => manifest.programs().map(|it| it.0.to_owned()).collect(),
    };
    println!("{}", lines.join("\n"));
    Ok(ExitCode::SUCCESS)
}

pub(crate) fn toolchain(selection: Selection) -> Result<ExitCode> {
    // Outside any repository, the pins are those that `snek` brings.
    let root = match Repo::find_any()? {
        Some(it) => it.manifest()?.root().clone(),
        None => bundle::root()?,
    };
    let pins = Repo::pins(&root, &caches()?)?;
    let store = Store::open(&cache()?, SystemTime::now())?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let is_installing = !selection.unsafe_rust_runner && selection.runner.is_none();
    let is_proving = is_installing && runner::is_missing(&pins, &store)?;
    toolchain::check_programs(&pins, is_proving, &path)?;
    toolchain::fetch(&pins, &store)?;
    if is_installing {
        runner::install(&pins, &store)?;
    }
    if let Some(warning) = selection.unverified() {
        eprintln!("{warning}");
    }
    if cfg!(target_os = "macos") && !has_sdk("xcrun") {
        eprintln!(
            "note: this Mac has no macOS SDK, which `snek prove --executable` and `--tests` link with. Run `xcode-select --install` first"
        );
    }
    Ok(ExitCode::SUCCESS)
}

/// Gets the bundle of LLVM and Binaryen, also if `PATH` has both.
#[cfg(feature = "llvm")]
pub(crate) fn tools() -> Result<()> {
    // Outside any repository, this is the one that `snek` pins.
    let root = match Repo::find_any()? {
        Some(it) => Some(it.manifest()?.root().clone()),
        None => None,
    };
    let bin = tools_bundle::ToolsBundle::of(root.as_ref(), cache()?).prefetch()?;
    println!(
        "LLVM {} and Binaryen {} are in {}",
        mir2llvm::tools::LLVM,
        mir2llvm::tools::BINARYEN,
        bin.display()
    );
    Ok(())
}

/// Whether this `xcrun` finds the SDK. Proofs need none.
fn has_sdk(xcrun: &str) -> bool {
    let found = std::process::Command::new(xcrun)
        .arg("--show-sdk-path")
        .output();
    found.is_ok_and(|it| it.status.success())
}

pub(crate) fn pins(name: Option<String>) -> Result<ExitCode> {
    let manifest = Repo::find()?.manifest()?;
    match name {
        Some(it) => println!("{}", manifest.root().pin(&it)?),
        None => print!("{}", Repo::pins(manifest.root(), &caches()?)?.shell),
    }
    Ok(ExitCode::SUCCESS)
}

pub(crate) fn upstream(harness: String) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let is_known = manifest.sources(&harness)?.is_some();
    ensure!(is_known, "no snek.toml says what {harness} builds");
    crate::upstream::prepare(&repo.root, &manifest, &harness)?;
    Ok(ExitCode::SUCCESS)
}
