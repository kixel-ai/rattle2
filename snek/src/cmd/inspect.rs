use super::super::*;
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Inspect {
    /// Print its MIR as text, which the package only has as JSON
    Mir {
        #[arg(value_name = "CRATE")]
        program: String,
        #[arg(value_name = "FUNCTION")]
        functions: Vec<String>,
    },
    /// List functions whose proof needs 64-bit pointers
    Wide {
        #[arg(long, value_name = "FILE")]
        catalog: Option<PathBuf>,
        #[arg(value_name = "CRATE")]
        programs: Vec<String>,
    },
}

pub(crate) fn mir(program: String, functions: Vec<String>) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let bytes = mir_of(&repo, &manifest, &program)?;
    let text = pkg::text(&bytes, &functions).map_err(|it| anyhow::anyhow!(it))?;
    std::io::stdout().write_all(text.as_bytes())?;
    Ok(ExitCode::SUCCESS)
}

pub(crate) fn wide(catalog: Option<PathBuf>, programs: Vec<String>) -> Result<ExitCode> {
    let repo = Repo::find()?;
    let manifest = repo.manifest()?;
    let catalog = catalog.unwrap_or_else(|| repo.root.join(wide::CATALOG));
    let text = fs::read_to_string(&catalog)
        .with_context(|| format!("can't read {}", catalog.display()))?;
    let catalog = wide::Catalog::read(&text)?;
    let programs = match programs.is_empty() {
        true => manifest.programs().map(|it| it.0.to_owned()).collect(),
        false => programs,
    };
    for name in programs {
        let bytes = mir_of(&repo, &manifest, &name)?;
        let program = pkg::program(&bytes).map_err(|it| anyhow::anyhow!(it))?;
        let found = catalog.check(&program);
        print!(
            "{}",
            found.with_context(|| format!("in {name}"))?.text(&name)
        );
    }
    Ok(ExitCode::SUCCESS)
}
