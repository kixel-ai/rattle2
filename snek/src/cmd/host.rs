//! The `snek host` command.

use super::super::*;

pub(crate) fn list(program: Option<String>) -> Result<ExitCode> {
    let manifest = Repo::find()?.manifest()?;
    let lines: Vec<_> = match program {
        Some(it) => manifest
            .chain(manifest.folder(&it)?)
            .context("it is a crate")?,
        None => manifest.programs().map(|it| it.0.to_owned()).collect(),
    };
    println!("{}", lines.join("\n"));
    Ok(ExitCode::SUCCESS)
}

pub(crate) fn toolchain(root: bool) -> Result<ExitCode> {
    if root {
        println!("{}", toolchain::root(&caches()?)?);
    } else {
        let manifest = Repo::find()?.manifest()?;
        let pins = Repo::pins(manifest.root(), &caches()?)?;
        toolchain::fetch(&pins)?;
        runner::install(&pins)?;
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
