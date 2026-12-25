//! Where each statement of MIR is written, which MIR itself doesn't say.
//!
//! `rattle/lines` has Rattle's compiler write a mark before each statement. Here each mark becomes that of the statements after it, if
//! the rest of the function is exactly what was proven.

use crate::parse;
use crate::syntax::{Operand, Rvalue, Statement, Ty};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

type Result<T> = std::result::Result<T, String>;

/// The number of each statement, in the order in which MIR has them. [`marks`] has one for each in the same order.
pub fn numbers(body: &[Statement]) -> HashMap<*const Statement, usize> {
    let mut found = HashMap::new();
    walk(body, &mut |it| {
        let number = found.len();
        found.insert(std::ptr::from_ref(it), number);
    });
    found
}

/// Visits each statement, in the order in which MIR has them.
pub fn walk(body: &[Statement], visit: &mut impl FnMut(&Statement)) {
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

/// What `rattle/lines` has the compiler assign before each statement that somebody wrote: 2^63, where that is, and how long.
const MARKS: Range<u128> = 1 << 63..(1 << 63) + (1 << 60);

/// For each function, the mark that each of its statements comes after. `marked` is the MIR of a compiler that adds marks,
/// and `proven` is what we translate. A function isn't there if the two differ in more than that, or if one of its own numbers could
/// be a mark.
pub fn marks(marked: &str, proven: &str) -> Result<BTreeMap<String, Vec<Option<u64>>>> {
    let program = parse::parse(marked)?;
    let proven = texts(proven)?;
    let mut found = BTreeMap::new();
    for (path, (text, _)) in texts(marked)? {
        if proven.get(&path) == Some(&(text, false))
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
        if let Statement::Assign(_, Rvalue::Operand(Operand::Constant(bits, Ty::Usize))) = statement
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

/// The text of each function, without its marks and what its attributes ask of an optimizer, and whether it has any mark.
fn texts(text: &str) -> Result<BTreeMap<String, (String, bool)>> {
    let is_mark = |line: &str| {
        let bits = line
            .split_once(" = ")
            .and_then(|it| it.1.strip_suffix(":usize"));
        bits.and_then(|it| it.parse().ok())
            .is_some_and(|it| MARKS.contains(&it))
    };
    let mut found = BTreeMap::new();
    let mut open: Option<(String, (String, bool))> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("fn ") {
            open = Some((parse::name(rest)?, (String::new(), false)));
        }
        let Some((_, (own, has_mark))) = &mut open else {
            continue;
        };
        if is_mark(line) {
            *has_mark = true;
        } else if !line.starts_with("    hint ") {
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
