//! What Rattle prints about a crate that `rattle/prove.sh` can't prove.

use std::path::{Path, PathBuf};

/// A place in the crate, with the numbers of its line and column from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// From the crate's src/.
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// `error: MESSAGE`, with all that is below it.
#[derive(Debug, PartialEq, Eq)]
pub struct Problem {
    pub message: String,
    pub place: Place,
    /// Where the value is that it is about.
    pub value: Option<Place>,
    /// The goals that are open, each with its line and what it says.
    pub goals: Vec<(String, usize, String)>,
}

/// The name that Rattle has for the crate in this folder, which is the crate's or its src/.
pub fn crate_of(folder: &Path) -> Result<String, String> {
    let path = folder
        .canonicalize()
        .map_err(|error| format!("{}: {error}", folder.display()))?;
    let of = if path.join("src").is_dir() {
        Some(path.as_path())
    } else {
        path.parent()
    };
    let name = of.and_then(|it| it.file_name()?.to_str());
    name.map(str::to_owned)
        .ok_or_else(|| format!("{} has no name for a crate", folder.display()))
}

/// `/crates/NAME/src/FILE:LINE:COLUMN`, as the sandbox has it.
fn place(text: &str, name: &str) -> Option<Place> {
    let mut words = text.trim().rsplitn(3, ':');
    let (column, line, path) = (
        words.next()?.parse().ok()?,
        words.next()?.parse().ok()?,
        words.next()?,
    );
    let file = path
        .strip_prefix("/crates/")?
        .strip_prefix(name)?
        .strip_prefix("/src/")?;
    Some(Place {
        file: file.into(),
        line,
        column,
    })
}

/// The problems in the crate of this name. One in another place, such as the standard library, isn't among them. Two steps may print the same one.
pub fn problems(log: &str, name: &str) -> Vec<Problem> {
    let (mut problems, mut message): (Vec<Problem>, Option<&str>) = (Vec::new(), None);
    // Whether the lines are still about the last problem.
    let mut is_open = false;
    for line in log.lines() {
        if let Some(text) = line.strip_prefix("error: ") {
            (message, is_open) = (Some(text), false);
        } else if let Some(text) = line.trim_start().strip_prefix("--> ") {
            if let Some(message) = message.take()
                && let Some(place) = place(text, name)
            {
                problems.push(Problem {
                    message: message.to_owned(),
                    place,
                    value: None,
                    goals: Vec::new(),
                });
                is_open = true;
            }
        } else if let Some(problem) = problems.last_mut().filter(|_| is_open) {
            if let Some(text) = line.strip_prefix("note: the value is at ") {
                problem.value = place(text, name);
            } else if let Some((goal_name, rest)) = line
                .strip_prefix("    goal ")
                .and_then(|it| it.split_once(", line "))
                && let Some((line, goal)) = rest.split_once(" : ")
                && let Ok(line) = line.parse()
            {
                problem
                    .goals
                    .push((goal_name.to_owned(), line, goal.to_owned()));
            }
        }
    }
    let mut unique: Vec<Problem> = Vec::new();
    for problem in problems {
        if !unique.contains(&problem) {
            unique.push(problem);
        }
    }
    unique
}

/// A place's position in its file.
pub fn position(text: &str, place: &Place) -> Option<usize> {
    let start = text
        .split_inclusive('\n')
        .take(place.line.checked_sub(1)?)
        .map(str::len)
        .sum::<usize>();
    let column = place.column.checked_sub(1)?;
    text[start..]
        .char_indices()
        .nth(column)
        .map(|it| start + it.0)
}

/// Whether a log's file is this one. The folder that a step has is a crate's, or its src/.
pub fn is_file(place: &Place, folder: &Path, path: &Path) -> bool {
    [folder.join("src"), folder.to_owned()]
        .iter()
        .any(|it| it.join(&place.file) == path)
}

#[cfg(test)]
mod test;
