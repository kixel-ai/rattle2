//! Which statement of MIR each line of the Rust is from, and where that is written.

use crate::parse;
use crate::syntax::{Operand, Rvalue, Statement};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::ops::Range;

#[cfg(test)]
mod test;

type Result<T> = std::result::Result<T, String>;

/// For each line of the Rust, whose it is.
#[derive(Debug, Default, PartialEq)]
pub struct Map {
    functions: Vec<Function>,
}

#[derive(Debug, PartialEq)]
struct Function {
    /// As MIR has it.
    path: String,
    /// The number of its first line, from 1.
    first: usize,
    /// Which of its statements each line is from, counted in the order in which MIR has them.
    statements: Vec<Option<usize>>,
}

impl Map {
    pub(crate) fn add(&mut self, path: &str, first: usize, statements: &[Option<usize>]) {
        let new = Function {
            path: path.to_owned(),
            first,
            statements: statements.to_vec(),
        };
        // Those that differ only in their generic arguments are at the same place.
        if !self.functions.contains(&new) {
            self.functions.push(new);
        }
    }

    /// The same, if that many lines come before it.
    pub(crate) fn after(mut self, lines: usize) -> Self {
        for it in &mut self.functions {
            it.first += lines;
        }
        self
    }

    /// The functions that this line is of, which are several if they were folded, and the statement in each.
    pub fn at(&self, line: usize) -> Vec<(&str, Option<usize>)> {
        let functions = self.functions.iter().filter_map(|it| {
            let statement = it.statements.get(line.checked_sub(it.first)?)?;
            Some((it.path.as_str(), *statement))
        });
        functions.collect()
    }

    /// Two lines for each function: where it starts and its path, and then the statement of each line.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for it in &self.functions {
            let _ = writeln!(text, "{} {}", it.first, it.path);
            let statements = it.statements.iter();
            let statements = statements.map(|it| it.map_or("-".to_owned(), |it| it.to_string()));
            text += &statements.collect::<Vec<_>>().join(" ");
            text.push('\n');
        }
        text
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        let mut functions = Vec::new();
        while let Some(head) = lines.next() {
            let refused = || format!("this isn't what `mir2rs` writes for a function: {head}");
            let (first, path) = head.split_once(' ').ok_or_else(refused)?;
            let statements = lines.next().ok_or_else(refused)?.split_whitespace();
            let statements = statements.map(|it| match it {
                "-" => Ok(None),
                _ => it.parse().map(Some).map_err(|_| refused()),
            });
            functions.push(Function {
                path: path.to_owned(),
                first: first.parse().map_err(|_| refused())?,
                statements: statements.collect::<Result<_>>()?,
            });
        }
        Ok(Map { functions })
    }
}

/// The number of each statement, in the order in which MIR has them.
pub(crate) fn numbers(body: &[Statement]) -> HashMap<*const Statement, usize> {
    let mut found = HashMap::new();
    walk(body, &mut |it| {
        let number = found.len();
        found.insert(std::ptr::from_ref(it), number);
    });
    found
}

fn walk(body: &[Statement], visit: &mut impl FnMut(&Statement)) {
    for statement in body {
        visit(statement);
        for inner in bodies(statement) {
            walk(inner, visit);
        }
    }
}

/// Those inside of it.
fn bodies(statement: &Statement) -> Vec<&[Statement]> {
    match statement {
        Statement::Storage(_, _, body) | Statement::Block(body) | Statement::Loop(body) => {
            vec![body]
        }
        Statement::WithWitness(opened) => vec![&opened.body],
        Statement::Cond(_, on_true, on_false) => vec![on_true, on_false],
        Statement::Switch(_, arms, otherwise) => {
            let arms = arms.iter().map(|it| it.1.as_slice());
            arms.chain([otherwise.as_slice()]).collect()
        }
        Statement::Assign(..)
        | Statement::Store(..)
        | Statement::Bulk(..)
        | Statement::Vector(..)
        | Statement::Call(..)
        | Statement::ReadConstant(..)
        | Statement::Exit(_)
        | Statement::Return(_)
        | Statement::Abort
        | Statement::Unreachable => Vec::new(),
    }
}

/// What `rattle/lines` has the compiler assign before each statement that somebody wrote: 2^63, and where that is.
const MARKS: Range<u128> = 1 << 63..(1 << 63) + (1 << 32);

/// For each function, the mark that each of its statements comes after. `marked` is the MIR of a compiler that adds marks,
/// and `proven` is what we translate. A function isn't there if the two differ in more than that.
pub fn marks(marked: &str, proven: &str) -> Result<BTreeMap<String, Vec<Option<u64>>>> {
    let program = parse::parse(marked)?;
    let proven = texts(proven)?;
    let mut found = BTreeMap::new();
    for (path, text) in texts(marked)? {
        if proven.get(&path) == Some(&text)
            && let Some(function) = program.functions.get(&path)
            && let Ok(body) = &function.body
        {
            let mut marks = Vec::new();
            add_marks(body, None, &mut marks);
            found.insert(path, marks);
        }
    }
    Ok(found)
}

fn add_marks(body: &[Statement], mut mark: Option<u64>, marks: &mut Vec<Option<u64>>) {
    for statement in body {
        if let Statement::Assign(_, Rvalue::Operand(Operand::Constant(bits, _))) = statement
            && MARKS.contains(bits)
        {
            mark = u64::try_from(*bits).ok();
            continue;
        }
        marks.push(mark);
        for inner in bodies(statement) {
            add_marks(inner, mark, marks);
        }
    }
}

/// The paths of the functions in a program's MIR.
pub fn functions(text: &str) -> Result<Vec<String>> {
    Ok(texts(text)?.into_keys().collect())
}

/// The text of each function, without its marks and what its attributes ask of an optimizer.
fn texts(text: &str) -> Result<BTreeMap<String, String>> {
    let is_mark = |line: &str| {
        let bits = line
            .split_once(" = ")
            .and_then(|it| it.1.strip_suffix(":usize"));
        bits.and_then(|it| it.parse().ok())
            .is_some_and(|it| MARKS.contains(&it))
    };
    let mut found = BTreeMap::new();
    let mut open: Option<(String, String)> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("fn ") {
            open = Some((parse::name(rest)?, String::new()));
        }
        let Some((_, own)) = &mut open else { continue };
        if !line.starts_with("    hint ") && !is_mark(line) {
            *own += line;
            own.push('\n');
        }
        if line == "}"
            && let Some((path, own)) = open.take()
            && found.insert(path, own).is_some()
        {
            return Err("a function is there twice".to_owned());
        }
    }
    Ok(found)
}
