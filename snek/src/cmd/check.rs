//! The `snek check` command.

use super::super::*;

pub(crate) fn run(
    chosen: Chosen,
    only: Vec<String>,
    raw: bool,
    limits: Limits,
) -> Result<ExitCode> {
    let host = Host::with(
        Repo::find()?,
        Policy::Reuse,
        &chosen.selection,
        false,
        false,
    )?;
    let chains = if chosen.crates.is_empty() {
        let (lines, _) = host.standings(&[], Some(Target::Mir))?;
        let proven = |it: &Chain| {
            let folder = it
                .folders
                .last()
                .and_then(|it| it.strip_prefix(&host.repo.root).ok());
            lines
                .iter()
                .any(|line| line.standing.is_good() && folder == Some(Path::new(&line.folder)))
        };
        host.all()?.into_iter().filter(|it| !proven(it)).collect()
    } else {
        host.crates().chains(&chosen.crates, Folders::Each)?
    };
    let mut ran = host.run(
        &chains,
        &Mode::Trial { only },
        Policy::Reuse,
        Answers::Skip,
        O3Options::default(),
    );
    if let Ok((outcome, _)) = &mut ran {
        outcome.runner_warning = chosen.selection.unverified(is_native());
        misses::explain(&host, &chains, outcome);
    }
    tidy(&host.store, limits);
    finish(ran?, chosen.json, raw)
}
