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
    /// List the functions in the MIR of these crates, or of all, that Rattle has proved only for pointers of 64 bits.
    ///
    /// Those are the ones with a `usize` or `isize` constant that a word of 32 bits cannot hold as it stands, or with an atomic of
    /// 64 bits. It fails if those of the standard library are not the ones that the catalog lists for it.
    Wide {
        /// What another Rattle's library has for 64 bits only, in place of the pinned one's.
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
    let catalog = match catalog {
        Some(file) => wide::Catalog::read(
            &fs::read_to_string(&file).with_context(|| format!("can't read {}", file.display()))?,
        )?,
        None => wide::Catalog::read(wide::CATALOG)?,
    };
    let programs = match programs.is_empty() {
        true => manifest.programs().map(|it| it.0.to_owned()).collect(),
        false => programs,
    };
    for name in programs {
        let bytes = mir_of(&repo, &manifest, &name)?;
        let program = pkg::Package::read(&bytes)
            .map_err(|it| anyhow::anyhow!(it))?
            .program;
        let found = catalog.check(&program);
        print!(
            "{}",
            found.with_context(|| format!("in {name}"))?.text(&name)
        );
    }
    Ok(ExitCode::SUCCESS)
}
