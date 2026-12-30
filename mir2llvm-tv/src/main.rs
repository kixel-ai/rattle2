//! Checks what `mir2llvm` writes for the crates of `coverage.toml`, with representative native and wasm32 configurations. The file has to list each function that
//! isn't validated:
//! `nix develop .#tv --command cargo run -p mir2llvm-tv -- [--check-coverage] [--fast | --all-targets] [--report FILE] [--dump-smt FOLDER] [CRATE]...`
//!
//! `--check-coverage` requires that the file has every crate with a binding. Alone it validates nothing. `--fast` leaves out the three
//! largest crates, and `--all-targets` has every target, feature and unit configuration.
//!
//! `--report` writes a line for each function that is fine, and one for each thing that is wrong with another: what it is, the crate,
//! the target, LLVM's name, MIR's path, why, where, and its file in the folder of `--dump-smt`, with tabs between them. `--dump-smt` writes each
//! goal that isn't proved to a file of its own for `z3` or `bitwuzla`.

use mir2llvm_tv::coverage::{Run, SECONDS, TARGETS, complete};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

const COVERAGE: &str = "mir2llvm-tv/coverage.toml";
/// What `--fast` leaves out.
const LARGE: [&str; 3] = [
    "rattle/moq_model",
    "rattle/moq_route",
    "rattle/kuic_connection",
];

fn run() -> Result<bool, String> {
    let root = std::env::current_dir().map_err(|it| it.to_string())?;
    let root = root.ancestors().find(|it| it.join(COVERAGE).exists());
    let root = root.ok_or_else(|| format!("no folder above this has {COVERAGE}"))?;
    let (mut report, mut folder, mut wanted) = (None, None, BTreeSet::new());
    let (mut is_fast, mut all_targets, mut is_complete) = (false, false, false);
    let mut arguments = std::env::args().skip(1);
    while let Some(it) = arguments.next() {
        match it.as_str() {
            "--all-targets" => all_targets = true,
            "--fast" => is_fast = true,
            "--check-coverage" => is_complete = true,
            "--report" => {
                report = Some(PathBuf::from(
                    arguments.next().ok_or("--report needs a file")?,
                ));
            }
            "--dump-smt" => {
                let it = arguments.next().ok_or("--dump-smt needs a folder")?;
                folder = Some(PathBuf::from(it));
            }
            _ if it.starts_with("--") => return Err(format!("there is no option {it}")),
            _ => _ = wanted.insert(it),
        }
    }
    if is_fast && (all_targets || !wanted.is_empty()) {
        return Err("--fast is a selection of its own".into());
    }
    let file = root.join(COVERAGE);
    let package = |path: &str| rattle_ir::proof::package(&root.join(path));
    if is_complete {
        let is_fine = complete::check(root, &file, package)?;
        let has_more = is_fast || all_targets || !wanted.is_empty();
        if !has_more && (report.is_some() || folder.is_some()) {
            return Err("--check-coverage alone has no goals to report".into());
        }
        if !has_more || !is_fine {
            return Ok(is_fine);
        }
    }
    let run = Run {
        root,
        targets: if all_targets { &[] } else { &TARGETS },
        coverage: Some(&file),
        report: report.as_deref(),
        dump_smt: folder.as_deref(),
        seconds: SECONDS,
        walk_jobs: std::thread::available_parallelism().map_or(1, usize::from),
        solver_jobs: None,
    };
    let mut entries = run.select(&wanted)?;
    if is_fast {
        entries.retain(|entry| !LARGE.contains(&entry.path.as_str()));
    }
    run.check(&entries, package)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}
