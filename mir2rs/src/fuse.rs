//! Finds the steps of vectors that some targets do in one instruction, where LLVM doesn't see it: a clamp to a byte with the
//! cast after it, and the mean of two bytes, rounded up, in lanes of 16 bits.
//!
//! In MIR, each step is a call of a function of `core::simd`. What such a function does is read from its body, and never from
//! its name. Only the last step is replaced, by one that starts from where the others did. They stay, and LLVM drops those
//! that nothing else reads.

use crate::syntax::*;
use crate::types::{Id, Type};
use rattle_lower::mono::{CallTarget, FuncKind, MonoFunc, MonoProgram, Scope, TypeTable};
use std::collections::HashMap;

/// What one step does in each lane.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    /// Nothing, also where it puts one number in every lane.
    Same,
    /// On two integers of this type.
    Binary(Binary, Id),
    /// From one integer type to another.
    Cast(Cast, Id, Id),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Argument {
    Local(usize),
    // A term number in the callee may mean something else in its caller.
    Constant(u128, Id),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    action: Action,
    arguments: Vec<Argument>,
}

/// An operation that `simd.rs` has a function for, and the locals that it takes.
#[derive(Debug, PartialEq)]
pub enum Fused {
    PackU8(usize),
    AvgU8(usize, usize),
}

/// The steps that gave locals the values they still have, from others that also do. It is only for statements that run one
/// after the other.
#[derive(Default)]
pub struct Steps(HashMap<usize, Step>);

impl Steps {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The local has a new value, from this step if it is a known one.
    pub fn assign(&mut self, local: usize, step: Option<Step>) {
        let own = Argument::Local(local);
        let step = step.map(|it| self.resolved(it));
        self.0
            .retain(|&it, step| it != local && !step.arguments.contains(&own));
        if let Some(step) = step
            && !step.arguments.contains(&own)
        {
            self.0.insert(local, step);
        }
    }

    /// Whether this step puts one scalar value in every lane.
    pub fn splat(step: &Step) -> Option<Argument> {
        if !matches!(step.action, Action::Same) {
            return None;
        }
        step.arguments.first().copied()
    }

    /// The wrapping shift represented by this step and its resolved operands, if any.
    pub fn shift(step: &Step) -> Option<(Binary, [Argument; 2])> {
        match step.action {
            Action::Binary(op @ (Binary::Shl(Mode::Wrapping) | Binary::Shr(Mode::Wrapping)), _) => {
                let [a, b] = step.arguments.as_slice() else {
                    return None;
                };
                Some((op, [*a, *b]))
            }
            _ => None,
        }
    }

    /// The step on what its arguments are copies of.
    fn resolved(&self, mut step: Step) -> Step {
        for argument in &mut step.arguments {
            if let Argument::Local(local) = argument
                && let Some(Step {
                    action: Action::Same,
                    arguments,
                }) = self.0.get(local)
            {
                *argument = arguments[0];
            }
        }
        step
    }

    /// The arguments of the step that gave this one, if it was that operator on this type.
    fn binary(&self, of: Argument, op: Binary, ty: Id) -> Option<[Argument; 2]> {
        let Argument::Local(local) = of else {
            return None;
        };
        let step = self.0.get(&local)?;
        match step.arguments[..] {
            [a, b] if step.action == Action::Binary(op, ty) => Some([a, b]),
            _ => None,
        }
    }

    /// The other argument of such a step, if one is this number.
    fn with(&self, of: Argument, op: Binary, ty: Id, number: u128) -> Option<Argument> {
        match self.binary(of, op, ty)? {
            [it, Argument::Constant(own, _)] | [Argument::Constant(own, _), it]
                if own == number =>
            {
                Some(it)
            }
            _ => None,
        }
    }

    /// What this step and those before it are together.
    pub fn fused(&self, types: &TypeTable, step: &Step) -> Option<Fused> {
        let [byte, short, word] = [types.known.u8, types.known.i16, types.known.u16];
        let step = self.resolved(step.clone());
        let (Action::Cast(kind, from, to), &[of]) = (step.action, &step.arguments[..]) else {
            return None;
        };
        if to != byte || !is_of_integers(kind) {
            return None;
        }
        if from == short {
            let bounded = |outer, first, inner, second| {
                self.with(self.with(of, outer, short, first)?, inner, short, second)
            };
            let source = bounded(Binary::Min, 255, Binary::Max, 0)
                .or_else(|| bounded(Binary::Max, 0, Binary::Min, 255))
                .or((kind == Cast::Saturating).then_some(of))?;
            return match source {
                Argument::Local(it) => Some(Fused::PackU8(it)),
                Argument::Constant(..) => None,
            };
        }
        if from != word {
            return None;
        }
        // The amount has to be on the right.
        let [sum, Argument::Constant(1, _)] = self.binary(of, Binary::Shr(Mode::Wrapping), word)?
        else {
            return None;
        };
        let add = Binary::Add(Mode::Wrapping);
        let [left, right] = self.binary(sum, add, word)?;
        let terms = match (self.binary(left, add, word), self.binary(right, add, word)) {
            (Some([a, b]), None) => [a, b, right],
            (None, Some([a, b])) => [left, a, b],
            _ => return None,
        };
        let one = terms
            .iter()
            .position(|it| matches!(it, Argument::Constant(1, _)))?;
        let widened = |argument| {
            let Argument::Local(local) = argument else {
                return None;
            };
            let step = self.0.get(&local)?;
            match (step.action, &step.arguments[..]) {
                (Action::Cast(kind, from, to), &[Argument::Local(it)])
                    if (from, to) == (byte, word) && is_of_integers(kind) =>
                {
                    Some(it)
                }
                _ => None,
            }
        };
        Some(Fused::AvgU8(
            widened(terms[(one + 1) % 3])?,
            widened(terms[(one + 2) % 3])?,
        ))
    }
}

/// Whether it keeps each number that the other type has.
fn is_of_integers(kind: Cast) -> bool {
    matches!(kind, Cast::Exact | Cast::Truncating | Cast::Saturating)
}

/// Finds what a statement does in each lane.
pub struct Reader<'t, 'p> {
    pub program: &'t MonoProgram<'p>,
}

/// A function that calls one that calls another, and so on, is more than one step.
const DEPTH: usize = 4;

impl Reader<'_, '_> {
    /// The step that a statement is, if it is one, among these locals.
    pub fn step(&self, statement: &Statement, locals: &[Id], scope: &Scope) -> Option<Step> {
        self.step_within(statement, locals, scope, DEPTH)
    }

    fn step_within(
        &self,
        statement: &Statement,
        locals: &[Id],
        scope: &Scope,
        depth: usize,
    ) -> Option<Step> {
        let argument = |operand| self.argument(operand, scope);
        match statement {
            Statement::Assign(_, Rvalue::Operand(operand))
            | Statement::Vector(_, Vector::EachLane(Rvalue::Operand(operand))) => Some(Step {
                action: Action::Same,
                arguments: vec![argument(operand)?],
            }),
            Statement::Vector(_, Vector::EachLane(Rvalue::Binary(op, ty, a, b))) => {
                let ty = self.program.types.resolve(*ty, &scope.environment).ok()?;
                Some(Step {
                    action: Action::Binary(*op, ty),
                    arguments: vec![argument(a)?, argument(b)?],
                })
            }
            Statement::Vector(_, Vector::EachLane(Rvalue::Cast(kind, from, to, operand))) => {
                let from = self.program.types.resolve(*from, &scope.environment).ok()?;
                let to = self.program.types.resolve(*to, &scope.environment).ok()?;
                Some(Step {
                    action: Action::Cast(*kind, from, to),
                    arguments: vec![argument(operand)?],
                })
            }
            Statement::Call(local, callee, operands) => {
                // Few calls give a vector, and this is for no others.
                let result = *locals.get(*local)?;
                if depth == 0 || !matches!(self.program.types.get(result), Type::Simd(..)) {
                    return None;
                }
                let CallTarget::Direct(id) = scope.call(callee).ok()? else {
                    return None;
                };
                let mut step = self.only_step(&self.program[id], result, depth - 1)?;
                for it in &mut step.arguments {
                    if let Argument::Local(parameter) = *it {
                        *it = argument(operands.get(parameter)?)?;
                    }
                }
                Some(step)
            }
            _ => None,
        }
    }

    /// What a function does, if that is one step on its parameters and nothing else.
    fn only_step(&self, own: &MonoFunc, result: Id, depth: usize) -> Option<Step> {
        if own.kind != FuncKind::Body || own.signature.as_ref().ok()?.result != result {
            return None;
        }
        let function = own.source;
        let Ok([statements @ .., Statement::Return(returned)]) = function.body.as_deref() else {
            return None;
        };
        // Some copies, and one step.
        if statements.len() > 4 {
            return None;
        }
        let locals = own
            .scope
            .locals
            .iter()
            .cloned()
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let mut steps = Steps::default();
        for statement in statements {
            let step = self.step_within(statement, &locals, &own.scope, depth)?;
            let (Statement::Assign(local, _)
            | Statement::Vector(local, _)
            | Statement::Call(local, ..)) = statement
            else {
                return None;
            };
            // A parameter then always has the value that the caller gave.
            if *local < function.parameters {
                return None;
            }
            steps.assign(*local, Some(step));
        }
        let returned = self.argument(returned, &own.scope)?;
        let whole = match returned {
            Argument::Local(local) => steps.0.remove(&local),
            Argument::Constant(..) => None,
        };
        let whole = whole.unwrap_or(Step {
            action: Action::Same,
            arguments: vec![returned],
        });
        // Another local has what another step gave.
        let is_known = |it: &Argument| match it {
            Argument::Local(local) => *local < function.parameters,
            Argument::Constant(..) => true,
        };
        whole.arguments.iter().all(is_known).then_some(whole)
    }

    fn argument(&self, operand: &Operand, scope: &Scope) -> Option<Argument> {
        Some(match *operand {
            Operand::Copy(local) => Argument::Local(local),
            Operand::Constant(bits, ty) => Argument::Constant(
                bits,
                self.program.types.resolve(ty, &scope.environment).ok()?,
            ),
        })
    }
}
