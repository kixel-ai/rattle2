//! Where each statement of MIR is written, which MIR itself doesn't say.
//!
//! `rattle/lines` has Rattle's compiler write a mark before each statement. Here each mark becomes that of the statements after it, if
//! the rest of the function is exactly what was proven.

use crate::pkg::wire::{self, Item};
use crate::pkg::{self, items};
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

/// For each function, the mark that each of its statements comes after. `marked` is the MIR of a compiler that adds marks, as
/// `mirtext program` writes it, and `proven` is the package that we translate. A function isn't there if the two differ in more
/// than that and the hints for an optimizer, or if one of its own numbers could be a mark.
pub fn marks(marked: &[u8], proven: &[u8]) -> Result<BTreeMap<String, Vec<Option<u64>>>> {
    let program = pkg::program(marked)?;
    let proven = items(proven)?;
    let proven: HashMap<_, _> = proven.into_iter().filter_map(function).collect();
    let mut found = BTreeMap::new();
    for (name, own) in items(marked)?.into_iter().filter_map(function) {
        if proven.get(name) == Some(&(own.0, false))
            && let Some(function) = program.functions.get(name)
            && let Ok(body) = &function.body
        {
            let mut marks = Vec::new();
            add_marks(body, None, &mut marks);
            found.insert(name.to_owned(), marks);
        }
    }
    Ok(found)
}

/// A function by its name, without its marks and hints, and whether it has any mark.
fn function(item: Item<'_>) -> Option<(&str, (wire::Function<'_>, bool))> {
    let Item::Function(mut own) = item else {
        return None;
    };
    own.hint.clear();
    let has_mark = unmark(&mut own.body);
    Some((own.name, (own, has_mark)))
}

/// Takes the marks out of a body, and says whether there was any.
fn unmark(body: &mut Vec<wire::Statement>) -> bool {
    let count = body.len();
    body.retain(|it| {
        !matches!(it, wire::Statement::Assign(_, wire::Rvalue::Operand(wire::Operand::Constant("usize", bits)))
            if MARKS.contains(&bits.0))
    });
    let mut found = body.len() < count;
    for it in body {
        match it {
            wire::Statement::WithStorage(_, _, it)
            | wire::Statement::Block(it)
            | wire::Statement::Loop(it) => found |= unmark(it),
            wire::Statement::WithWitness(it) => found |= unmark(&mut it.body),
            wire::Statement::Cond(_, on_true, on_false) => {
                found |= unmark(on_true) | unmark(on_false);
            }
            wire::Statement::Switch(_, arms, otherwise) => {
                for (_, it) in arms {
                    found |= unmark(it);
                }
                found |= unmark(otherwise);
            }
            _ => {}
        }
    }
    found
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

/// The paths of the functions in a package.
pub fn functions(json: &[u8]) -> Result<Vec<String>> {
    let names = items(json)?.into_iter().filter_map(function);
    Ok(names.map(|it| it.0.to_owned()).collect())
}
