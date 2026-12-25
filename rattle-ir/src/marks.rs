//! Where each statement of MIR is written, which MIR itself doesn't say.
//!
//! `rattle/lines` has Rattle's compiler write a mark before each statement. Here each mark becomes that of the statements after it, if
//! the rest of the function is exactly what was proven.

use crate::syntax::{Operand, Program, Rvalue, Statement, Ty};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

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
pub(crate) fn bodies(statement: &Statement) -> Vec<&[Statement]> {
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

/// For each function, the mark that each of its statements comes after. `marked` is what a compiler that adds marks made of the
/// program, and `proven` is what we translate. A function isn't there if the two differ in more than that and the hints for an
/// optimizer, or if one of its own numbers could be a mark.
pub fn marks(mut marked: Program, proven: &Program) -> BTreeMap<String, Vec<Option<u64>>> {
    let mut found = BTreeMap::new();
    for (name, own) in &mut marked.functions {
        let (Some(proven), Ok(body)) = (proven.functions.get(name), &mut own.body) else {
            continue;
        };
        let mut marks = Vec::new();
        add_marks(body, None, &mut marks);
        unmark(body);
        own.hint = proven.hint;
        // One of its own that could be a mark is gone from only one of the two.
        if own == proven {
            found.insert(name.clone(), marks);
        }
    }
    found
}

fn is_mark(statement: &Statement) -> Option<u64> {
    match statement {
        Statement::Assign(_, Rvalue::Operand(Operand::Constant(bits, Ty::Usize)))
            if MARKS.contains(bits) =>
        {
            u64::try_from(*bits).ok()
        }
        _ => None,
    }
}

fn unmark(body: &mut Vec<Statement>) {
    body.retain(|it| is_mark(it).is_none());
    for statement in body {
        match statement {
            Statement::Storage(_, _, body) | Statement::Block(body) | Statement::Loop(body) => {
                unmark(body);
            }
            Statement::WithWitness(opened) => unmark(&mut opened.body),
            Statement::Cond(_, on_true, on_false) => {
                unmark(on_true);
                unmark(on_false);
            }
            Statement::Switch(_, arms, otherwise) => {
                arms.iter_mut().for_each(|it| unmark(&mut it.1));
                unmark(otherwise);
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
            | Statement::Unreachable => {}
        }
    }
}

fn add_marks(body: &[Statement], mut mark: Option<u64>, marks: &mut Vec<Option<u64>>) {
    for statement in body {
        if let Some(it) = is_mark(statement) {
            mark = Some(it);
            continue;
        }
        marks.push(mark);
        for inner in bodies(statement) {
            add_marks(inner, mark, marks);
        }
    }
}
