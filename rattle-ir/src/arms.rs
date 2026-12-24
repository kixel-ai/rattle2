//! Which arms of a `with_witness` can be reached. A `dyn` of several traits is named after their number and shape, so the
//! tables of its trait can have parts of other traits than the body asks for. The table there is never one of those.

use std::collections::HashSet;

use crate::syntax::{Callee, Generic, ImplConstant, Rvalue, Statement, Vector};
use crate::types::{Environment, Id, Result, Type, Types, lookup};

/// A function with its generic arguments.
pub type Instance = (String, Vec<Id>);

/// Whether the body, and all that it calls, uses each witness as one of its own trait. Rattle checked that for every
/// type, so only a table that is never there can break it. What we can't tell here is `true`, and then the translation
/// of the arm refuses it if it is wrong.
/// `known` keeps the functions for which it is.
pub fn fits(
    types: &mut Types,
    known: &mut HashSet<Instance>,
    body: &[Statement],
    environment: &Environment,
) -> bool {
    let mut walk = Walk {
        types,
        calls: Vec::new(),
    };
    if !walk.statements(body, environment) {
        return false;
    }
    let mut seen = HashSet::new();
    while let Some(call) = walk.calls.pop() {
        let (path, arguments) = &call;
        // Without a witness, it has no other traits than its own code names.
        if !arguments.iter().any(|&it| walk.is_witness(it))
            || arguments.iter().any(|&it| walk.types.nests_too_deeply(it))
            || known.contains(&call)
            || seen.contains(&call)
        {
            continue;
        }
        if let Some(function) = walk.types.program.functions.get(path)
            && let Ok(body) = &function.body
            && let Ok(environment) = walk.types.instantiate(&function.generics, arguments, 0)
            && !walk.statements(body, &environment)
        {
            return false;
        }
        seen.insert(call);
    }
    known.extend(seen);
    true
}

struct Walk<'t, 'p> {
    types: &'t mut Types<'p>,
    calls: Vec<Instance>,
}

impl Walk<'_, '_> {
    fn is_witness(&self, id: Id) -> bool {
        matches!(self.types.get(id), Type::Witness(..))
    }

    /// The terms of a `with_witness` in here aren't in the environment, so nothing is said of them.
    fn statements(&mut self, statements: &[Statement], environment: &Environment) -> bool {
        statements.iter().all(|statement| match statement {
            Statement::Assign(_, value)
            | Statement::Vector(_, Vector::EachLane(value) | Vector::AllOnesIf(value)) => {
                match value {
                    Rvalue::FunctionPointer(callee) => self.callee(callee, environment),
                    _ => true,
                }
            }
            Statement::Call(_, callee, _) => self.callee(callee, environment),
            Statement::ReadConstant(_, witness, trait_name, index) => {
                let Some(witness) = known(witness, environment) else {
                    return true;
                };
                self.constant(witness, trait_name, *index).unwrap_or(true)
            }
            Statement::Storage(_, _, body) | Statement::Block(body) | Statement::Loop(body) => {
                self.statements(body, environment)
            }
            Statement::WithWitness(opened) => self.statements(&opened.body, environment),
            Statement::Cond(_, on_true, on_false) => {
                self.statements(on_true, environment) && self.statements(on_false, environment)
            }
            Statement::Switch(_, arms, otherwise) => {
                arms.iter()
                    .all(|(_, body)| self.statements(body, environment))
                    && self.statements(otherwise, environment)
            }
            Statement::Store(..)
            | Statement::Bulk(..)
            | Statement::Vector(..)
            | Statement::Exit(_)
            | Statement::Return(_)
            | Statement::Abort
            | Statement::Unreachable => true,
        })
    }

    fn callee(&mut self, callee: &Callee, environment: &Environment) -> bool {
        match callee {
            Callee::Function(path, arguments) => {
                if let Some(arguments) = all_known(arguments, environment) {
                    self.calls.push((path.clone(), arguments));
                }
            }
            Callee::Method(witness, trait_name, index, more) => {
                let Some(witness) = known(witness, environment) else {
                    return true;
                };
                match self.types.trait_of(witness) {
                    Ok(own) if own != trait_name => return plant!(false, "other-trait" => true),
                    _ => {}
                }
                if let Some(more) = all_known(more, environment)
                    && let Ok(call) = self.types.method(witness, trait_name, *index, &more)
                {
                    self.calls.push(call);
                }
            }
            Callee::Indirect(_) => {}
        }
        true
    }

    /// An impl's constant can be one of another witness.
    fn constant(&mut self, witness: Id, trait_name: &str, index: usize) -> Result<bool> {
        if self.types.trait_of(witness)? != trait_name {
            return Ok(false);
        }
        let Type::Witness(name, arguments) = self.types.get(witness).clone() else {
            return Ok(true);
        };
        match self.types.program.impls[&name].constants.get(index) {
            Some(ImplConstant::Forwarded(parameter, trait_name, index)) => {
                match arguments.get(*parameter) {
                    Some(&witness) => self.constant(witness, trait_name, *index),
                    None => Ok(true),
                }
            }
            _ => Ok(true),
        }
    }
}

fn known(generic: &Generic, environment: &Environment) -> Option<Id> {
    match generic {
        Generic::Known(term) => lookup(environment, *term).ok(),
        Generic::Table(_) | Generic::TablePart(..) => None,
    }
}

fn all_known(generics: &[Generic], environment: &Environment) -> Option<Vec<Id>> {
    generics.iter().map(|it| known(it, environment)).collect()
}
