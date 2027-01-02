//! The `snek prove` command.

use super::super::*;
use snek::manifest::CratePattern;
use snek_manifest::is_rattle_part;

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    chosen: Chosen,
    no_cache: bool,
    recheck: bool,
    write: bool,
    bootstrap_cases: bool,
    affected: bool,
    stale: bool,
    upload: bool,
    check: bool,
    hosted: bool,
    executable: bool,
    o3: bool,
    notes: bool,
    no_fallback: bool,
    tests: bool,
    unproved: bool,
    foreign: bool,
    image: Option<PathBuf>,
    axiom: Vec<String>,
    out: Option<PathBuf>,
    raw: bool,
    limits: Limits,
) -> Result<ExitCode> {
    let policy = if no_cache {
        Policy::Afresh
    } else {
        Policy::Reuse
    };
    let mut host = Host::with(
        Repo::find()?,
        policy,
        &chosen.selection,
        write || upload,
        hosted,
    )?;
    if write {
        let mut files = host.repo.listed_in(host.manifest.crates())?;
        files.retain(|file| {
            host.manifest.crates().any(|folder| {
                let Some(part) = file
                    .strip_prefix(folder)
                    .and_then(|it| it.strip_prefix('/'))
                else {
                    return false;
                };
                is_rattle_part(part)
                    || part.starts_with("mir/")
                    || part == rattle_lower::stand_ins::AXIOMS
                    || host
                        .manifest
                        .oracle(folder)
                        .and_then(|oracle| oracle.answers.as_deref())
                        == Some(part)
            })
        });
        ensure!(
            !files.is_empty(),
            "{} has no files to prove, so its Git attributes cannot be checked",
            "configured crate roots"
        );
        let attributes: Vec<_> = host
            .repo
            .crates
            .iter()
            .map(|pattern| match pattern {
                CratePattern::Exact(path) => format!("{path}/**"),
                CratePattern::Glob {
                    parent,
                    prefix,
                    suffix,
                } => {
                    if prefix.is_empty() && suffix.is_empty() {
                        if parent.is_empty() {
                            "**".to_owned()
                        } else {
                            format!("{parent}/**")
                        }
                    } else if parent.is_empty() {
                        format!("{prefix}*{suffix}/**")
                    } else {
                        format!("{parent}/{prefix}*{suffix}/**")
                    }
                }
            })
            .collect();
        let attributes = attributes
            .iter()
            .map(|it| format!("{it} -text"))
            .collect::<Vec<_>>()
            .join("\n");
        let paths: Vec<_> = files.iter().map(String::as_str).collect();
        let said = repo::output(
            std::process::Command::new("git")
                .args(["check-attr", "text", "--"])
                .args(&paths)
                .current_dir(&host.repo.root),
        )?;
        ensure!(
            said.lines().count() == files.len()
                && said.lines().all(|line| line.ends_with(": unset")),
            "Git has no `-text` attribute for the configured Rattle inputs. Add these lines to .gitattributes before `snek prove --write` so MIR hashes cannot change with Windows line endings:\n{attributes}"
        );
    }
    let has_out = out.is_some();
    host.out = out;
    let level = match o3 {
        true => Some(Level::O3),
        false => executable.then_some(Level::Default),
    };
    let mode = match (tests, unproved, image) {
        (_, _, Some(image)) => {
            let image =
                fs::read(&image).with_context(|| format!("can't read {}", image.display()))?;
            Mode::Joined {
                image: host.store.add_bytes(&image)?,
                axioms: (!unproved).then_some(axiom),
            }
        }
        (true, ..) => Mode::Tests,
        (_, true, _) => Mode::Unproved,
        _ if foreign => Mode::Foreign,
        _ => Mode::Prove { executable: level },
    };
    let answers = match (write, check) {
        (true, _) if bootstrap_cases => Answers::Bootstrap,
        (true, _) => Answers::Write,
        (_, true) => Answers::Check,
        _ => Answers::Skip,
    };
    let is_plain = !chosen.json && !raw && !has_out;
    let is_of_all = chosen.crates.is_empty()
        && answers == Answers::Check
        && mode == (Mode::Prove { executable: None });
    let tree = (is_of_all && is_plain && !hosted)
        .then(|| Tree::of(&host).ok())
        .flatten();
    let checked = host.store.cache_root().join(checked::FOLDER);
    if let Some(tree) = &tree
        && !no_cache
        && !recheck
        && let Some(said) = tree.said(&checked, &host.store, SystemTime::now())
        && host.has_kept()
    {
        if let Some(runner) = &host.runner {
            runner.confirm(&host.toolchain)?;
        }
        println!(
            "nothing changed since this host checked all of this, which said the following; --recheck does it again, and --out DIR also exports MIR"
        );
        print!("{said}");
        return Ok(ExitCode::SUCCESS);
    }
    let chains = if stale || (affected && chosen.crates.is_empty()) {
        let programs = affected::stale_programs(&host.repo, &host.manifest)?;
        if programs.is_empty() {
            let mut said = "the MIR that Git has of each program that we translate is of these sources, so this proved nothing".to_owned();
            if upload {
                said += " and uploaded nothing. If an earlier upload didn't finish, run `snek upload`, or `snek upload --check` to see whether the store lacks any";
            }
            if chosen.json || raw {
                eprintln!("{said}");
                return finish((Outcome::new(), BTreeMap::new()), chosen.json, raw);
            }
            println!("{said}");
            return Ok(ExitCode::SUCCESS);
        }
        let (names, folders): (Vec<_>, Vec<_>) = programs.into_iter().unzip();
        eprintln!(
            "these lack the MIR of these sources, or have files of no one proof, so they are proved: {}",
            names.join(" ")
        );
        let chains = folders.iter().map(|it| host.chain(it));
        chains.collect::<Result<_>>()?
    } else if chosen.crates.is_empty() {
        ensure!(
            mode == (Mode::Prove { executable: None }),
            "say which crate"
        );
        host.all()?
    } else if affected {
        let folders = affected::folders(&host.repo, &host.manifest, &chosen.crates)?;
        let chains = folders.iter().map(|it| host.chain(it));
        chains.collect::<Result<_>>()?
    } else {
        let folders = match mode {
            Mode::Prove { executable: None } => Folders::Each,
            Mode::Tests => Folders::Tests,
            _ => Folders::Chain,
        };
        let chains = host.crates().chains(&chosen.crates, folders)?;
        ensure!(
            answers == Answers::Skip || chains.iter().all(|it| it.program.is_some()),
            "--write and --check need programs that we translate, and one of these has no {} in its snek.toml",
            repo::TRANSLATED
        );
        chains
    };
    if write {
        let programs = chains.iter().filter_map(|it| it.program.as_deref());
        let conflicted = host.repo.conflicted_cases(programs)?;
        let files = conflicted.iter();
        let files = files.map(|it| format!("{}/{}", host.repo.path(it), cases::PATH));
        ensure!(
            conflicted.is_empty(),
            "Git has these in conflict, and no proof can choose between the inputs of two sides: {}. Put those of both into each, and `git add` it",
            files.collect::<Vec<_>>().join(" ")
        );
        // A run proves native programs before hosted ones, and must not write the MIR of one before it refuses the cases of another.
        for folder in chains.iter().filter_map(|it| it.program.as_deref()) {
            if !bootstrap_cases {
                let wanted = repo::wanted(&host.manifest, folder)?;
                host.repo.whole_cases(folder, &wanted)?;
            }
        }
    }
    let ran = host.run(
        &chains,
        &mode,
        policy,
        answers,
        O3Options { notes, no_fallback },
    );
    tidy(&host.store, limits);
    let mut ran = ran?;
    ran.0.runner_warning = chosen.selection.unverified();
    let dependencies = std::mem::take(&mut ran.0.dependencies);
    let said = ran.0.text(&ran.1);
    let done = finish(ran, chosen.json, raw)?;
    if let Some(tree) = tree
        && done == ExitCode::SUCCESS
        && Tree::of(&host).ok().as_ref() == Some(&tree)
    {
        tree.passed(&checked, &host.store, said, dependencies)?;
    }
    if upload && done == ExitCode::SUCCESS {
        let programs: Vec<_> = chains.into_iter().filter_map(|it| it.program).collect();
        release(&host, &programs)?;
    }
    Ok(done)
}
