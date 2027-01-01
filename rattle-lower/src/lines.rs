//! Where the functions of a program are written: the file, the names of the parameters, and the line of each statement.
//!
//! No proof covers any of it. What isn't known isn't there, and a reader says so in place of a guess.

use rattle_ir::proof::{hash_of, is_hash, read};
use rattle_ir::syntax::Program;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// The file in a program's folder with the hash of its lines, after those of what they are of. `just lines` writes it, and `just fetch`
/// gets the lines for hosts that can't run Rattle.
pub const LINES: &str = "lines.sha256";

/// What a program and the names in it were made of. Another proof or an edit of a comment changes them.
const MADE_OF: [&str; 2] = [rattle_ir::proof::PACKAGE, "sources.sha256"];

/// Where one function is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// Its path in this repository, or below Rattle's own folder for `library/`.
    pub file: String,
    /// The line with its name, if it has one.
    pub line: Option<usize>,
    /// The parameters. There is none at all if they aren't known.
    pub parameters: Vec<Parameter>,
    /// The line of each statement, as [`rattle_ir::marks::numbers`] counts them.
    pub statements: Vec<Option<usize>>,
}

/// What a parameter is called.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parameter {
    /// `_` for a pattern.
    pub name: String,
    /// Whether it is a `mut`, so that the function may change it.
    pub is_mutable: bool,
}

/// Where each function is written, by the path that MIR has for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines(pub BTreeMap<String, Written>);

impl Lines {
    /// Joins the mark of each statement with what `rattle/lines` wrote: for each function its id and name, its file, the line of its
    /// name or a `-`, its parameters, and then each mark and its line. `folders` has what to call each folder that it names.
    pub fn joined(
        marks: BTreeMap<String, Vec<Option<u64>>>,
        written: &str,
        folders: &[(String, String)],
    ) -> Result<Lines> {
        let refused = |it: &str| format!("this isn't what rattle/lines writes: {it}");
        // By both names that a function can have in MIR, whose text tells two with one name apart by the id of all but one.
        let mut functions: BTreeMap<String, Vec<Marked>> = BTreeMap::new();
        let mut rest = written.lines().peekable();
        while let Some(head) = rest.next() {
            let parts = head.strip_prefix("fn ").and_then(|it| it.split_once(' '));
            let (id, name) = parts.ok_or_else(|| refused(head))?;
            let mut next = || rest.next().ok_or_else(|| refused(head));
            let (file, line, names) = (next()?, next()?, next()?);
            let mut own = Marked {
                file,
                line: match line {
                    "-" => None,
                    _ => Some(line.parse().map_err(|_| refused(line))?),
                },
                parameters: parameters(names.split(' ').skip(1)).ok_or_else(|| refused(names))?,
                marks: BTreeMap::new(),
            };
            if names.split(' ').next() != Some("names") {
                return Err(refused(names));
            }
            while let Some(line) = rest.next_if(|it| !it.starts_with("fn ")) {
                let mark = line.split_once(' ');
                let mark =
                    mark.and_then(|(mark, line)| Some((mark.parse().ok()?, line.parse().ok()?)));
                let (mark, line) = mark.ok_or_else(|| refused(line))?;
                own.marks.insert(mark, line);
            }
            for name in [name.to_owned(), format!("{name}#{id}")] {
                functions.entry(name).or_default().push(own.clone());
            }
        }
        let mut lines = Lines::default();
        for (function, marks) in marks {
            let Some([own]) = functions.get(&function).map(Vec::as_slice) else {
                continue;
            };
            let file = folders.iter().find_map(|(folder, shown)| {
                Some(format!(
                    "{shown}/{}",
                    own.file.strip_prefix(folder.as_str())?
                ))
            });
            let line = |mark: Option<u64>| own.marks.get(&mark?).copied();
            let written = Written {
                file: file.ok_or_else(|| format!("no crate has {}", own.file))?,
                line: own.line,
                parameters: own.parameters.clone(),
                statements: marks.into_iter().map(line).collect(),
            };
            lines.0.insert(function, written);
        }
        Ok(lines)
    }

    /// The text that [`Lines::parse`] reads.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for (path, it) in &self.0 {
            let _ = writeln!(text, "fn {path}\n{}", it.file);
            let names = it.parameters.iter().map(|it| {
                let before = if it.is_mutable { " mut" } else { "" };
                format!("{before} {}", it.name)
            });
            let _ = writeln!(text, "{}{}", shown(it.line), names.collect::<String>());
            let mut runs: Vec<(Option<usize>, usize)> = Vec::new();
            for line in &it.statements {
                match runs.last_mut() {
                    Some((last, count)) if last == line => *count += 1,
                    _ => runs.push((*line, 1)),
                }
            }
            let runs = runs.iter().map(|(line, count)| match count {
                1 => shown(*line),
                _ => format!("{}*{count}", shown(*line)),
            });
            text += &runs.collect::<Vec<_>>().join(" ");
            text.push('\n');
        }
        text
    }

    /// Reads the lines of the program in this folder from the store on this host. They are refused if they are of another proof or of
    /// other sources than the MIR there.
    pub fn read(folder: &Path, program: &Program) -> Result<Lines> {
        Lines::read_from(&rattle_ir::proof::store()?, folder, program)
    }

    /// The same from another store.
    pub fn read_from(store: &Path, folder: &Path, program: &Program) -> Result<Lines> {
        let hash = committed(folder)?;
        let path = store.join(format!("{hash}.lines"));
        let help = "`snek fetch` gets them";
        let text = std::fs::read_to_string(&path).map_err(|_| {
            let folder = folder.display();
            format!("this host lacks the lines {hash} of {folder}; {help}")
        })?;
        if hash_of(text.as_bytes()) != hash {
            return Err(format!("{} is damaged; {help}", path.display()));
        }
        Lines::parse(&text, program).map_err(|it| format!("{}: {it}", path.display()))
    }

    fn parse(text: &str, program: &Program) -> Result<Lines> {
        let line = |it: &str| match it {
            "-" => Some(None),
            _ => it.parse().ok().map(Some),
        };
        let run = |it: &str| {
            let (own, count) = it.split_once('*').unwrap_or((it, "1"));
            Some(std::iter::repeat_n(line(own)?, count.parse().ok()?))
        };
        let mut lines = Lines::default();
        let mut rest = text.lines();
        while let Some(head) = rest.next() {
            let mut one = || {
                let path = head.strip_prefix("fn ")?;
                if lines.0.contains_key(path) {
                    return None;
                }
                let body = program.functions.get(path)?.body.as_ref().ok()?;
                let mut remaining = 0usize;
                rattle_ir::marks::walk(body, &mut |_| remaining += 1);
                let file = rest.next()?.to_owned();
                let mut words = rest.next()?.split(' ');
                let mut written = Written {
                    file,
                    line: line(words.next()?)?,
                    parameters: parameters(words)?,
                    statements: Vec::new(),
                };
                for it in rest.next()?.split_whitespace() {
                    let run = run(it)?;
                    if run.len() == 0 {
                        return None;
                    }
                    remaining = remaining.checked_sub(run.len())?;
                    written.statements.extend(run);
                }
                (remaining == 0).then(|| (path.to_owned(), written))
            };
            let (path, written) = one().ok_or_else(|| format!("no lines of a function: {head}"))?;
            lines.0.insert(path, written);
        }
        Ok(lines)
    }
}

/// What `rattle/lines` wrote of a function.
#[derive(Clone)]
struct Marked<'t> {
    file: &'t str,
    line: Option<usize>,
    parameters: Vec<Parameter>,
    marks: BTreeMap<u64, usize>,
}

/// The parameters that these words name. A `mut` says something of the word after it.
fn parameters<'t>(words: impl Iterator<Item = &'t str>) -> Option<Vec<Parameter>> {
    let mut all = Vec::new();
    let mut is_mutable = false;
    for it in words {
        if it == "mut" && !is_mutable {
            is_mutable = true;
            continue;
        }
        all.push(Parameter {
            name: it.into(),
            is_mutable,
        });
        is_mutable = false;
    }
    (!is_mutable).then_some(all)
}

fn shown(line: Option<usize>) -> String {
    line.map_or("-".to_owned(), |it| it.to_string())
}

/// What [`LINES`] says of lines with this hash, for the proof in this folder.
pub fn hash_file(folder: &Path, hash: &str) -> Result<String> {
    Ok(format!("{}{hash}  lines.txt\n", made_of(folder)?))
}

/// The hash that [`LINES`] has. This fails if it is of another proof or of other sources than the MIR there.
pub fn committed(folder: &Path) -> Result<String> {
    let path = folder.join(LINES);
    let help = format!(
        "on x86-64 Linux, ARM64 Linux or ARM64 macOS, `just lines {}` writes it",
        folder.file_name().unwrap_or_default().to_string_lossy()
    );
    let text = read(&path).map_err(|it| format!("{it}; {help}"))?;
    let hash = text.lines().last().and_then(|it| it.split_once("  "));
    let hash = hash.map_or("", |it| it.0);
    if is_hash(hash) && text == hash_file(folder, hash)? {
        return Ok(hash.to_owned());
    }
    Err(format!(
        "{} is of another proof or other sources; {help}",
        path.display()
    ))
}

/// The hashes that the folder has of what the lines are of.
fn made_of(folder: &Path) -> Result<String> {
    let hashes = read(&folder.join(rattle_ir::proof::HASH))?;
    let mut text = String::new();
    for name in MADE_OF {
        let mut all = hashes.lines();
        let own = all.find(|it| it.split_once("  ").is_some_and(|it| it.1 == name));
        let own = own.ok_or_else(|| format!("{} has no hash of {name}", folder.display()))?;
        let _ = writeln!(text, "{own}");
    }
    Ok(text)
}
