//! The files of a crate. A step reads and changes all of them before it writes any.

use crate::Outcome;
use crate::edit::{self, Edit};
use crate::view::{Source, SyntaxProblem, line};
use std::path::{Path, PathBuf};

/// All files below a folder, in order.
pub fn below(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let problem = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(problem)? {
        entries.push(entry.map_err(problem)?);
    }
    entries.sort_by_key(std::fs::DirEntry::file_name);
    let mut files = Vec::new();
    for entry in entries {
        let kind = entry.file_type().map_err(problem)?;
        if kind.is_dir() {
            files.extend(below(&entry.path())?);
        } else if kind.is_file() {
            files.push(entry.path());
        } else {
            return Err(format!(
                "{} is neither a file nor a folder",
                entry.path().display()
            ));
        }
    }
    Ok(files)
}

pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn at(path: &Path, text: &str, problem: &SyntaxProblem) -> String {
    let position = problem.position.min(text.len());
    format!(
        "{}:{}: {}",
        path.display(),
        line(text, position),
        problem.message
    )
}

/// Makes the edits that `step` finds in each .rt file. It also gives what it leaves.
pub fn change(
    folder: &Path,
    mut step: impl FnMut(&Path, &Source) -> Result<(Vec<Edit>, Vec<String>), String>,
) -> Result<Outcome, String> {
    let (mut outcome, mut changed) = (Outcome::default(), Vec::new());
    for path in below(folder)?
        .into_iter()
        .filter(|it| it.extension().is_some_and(|it| it == "rt"))
    {
        let text = read(&path)?;
        let source = Source::parse(&text).map_err(|it| at(&path, &text, &it))?;
        let (edits, left) = step(&path, &source)?;
        outcome.left.extend(left);
        if edits.is_empty() {
            continue;
        }
        outcome.changes += edits.len();
        let new = edit::apply(&text, edits).map_err(|it| format!("{}: {it}", path.display()))?;
        // A step may write only what still reads as Rust.
        Source::parse(&new)
            .map_err(|it| format!("a mistake of ours, in {}", at(&path, &new, &it)))?;
        changed.push((path, new));
    }
    for (path, new) in changed {
        write(&path, &new)?;
    }
    Ok(outcome)
}
