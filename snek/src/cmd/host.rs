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
    let is_proving = is_installing && runner::is_missing(&pins, &store, &root)?;
    #[cfg(feature = "llvm")]
    let supply = {
        let bundle = tools_bundle::ToolsBundle::of(Some(&root), cache()?);
        if !bundle.can_supply() {
            toolchain::ToolsSupply::PathOnly
        } else if bundle.needs_download() {
            toolchain::ToolsSupply::Downloadable
        } else {
            toolchain::ToolsSupply::Cached
        }
    };
    #[cfg(not(feature = "llvm"))]
    let supply = toolchain::ToolsSupply::PathOnly;
    toolchain::check_programs(&pins, is_proving, &path, supply)?;
    toolchain::fetch(&pins, &store)?;
    if is_installing {
        runner::install(&pins, &store, &root)?;
    }
    if let Some(warning) = selection.unverified() {
        eprintln!("{warning}");
    }
    if cfg!(target_os = "macos")
        && !toolchain::has_macos_sdk(&path, std::env::var_os("SDKROOT").as_deref())
    {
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

/// The checkout can be newer than either the ARM64 bundle or SNEK_BIN.
/// Require the embedded sources to match the checkout before using the normal
/// helper plan, which checks the bundle and builds a native tool when stale.
pub(crate) fn stage_printers(
    selection: &Selection,
    expected: [snek::Digest; 2],
    out: &Path,
) -> Result<ExitCode> {
    for (name, hash) in bundle::PRINTING.into_iter().zip(expected) {
        ensure!(
            repo::helper_source_hash(name)? == hash,
            "snek was built from different {name} sources"
        );
    }
    let host = Host::with(Repo::find()?, Policy::Reuse, selection, false, false)?;
    let tools = host.printing_tools(Policy::Reuse)?;
    for name in bundle::PRINTING {
        let digest = tools
            .hosted_helpers
            .get(name)
            .with_context(|| format!("host has no native {name} helper"))?;
        let path = out.join(name);
        host.copy_out(&Older::default(), *digest, &path, true)?;
        repo::ensure_host_arch(name, &path)?;
    }
    Ok(ExitCode::SUCCESS)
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
