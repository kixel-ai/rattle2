//! Finds the locals that need no memory: one statement gives each its value, and every use follows that statement in the same
//! list or inside a later one of it. LLVM's names work just so.

use rattle_ir::syntax::*;
use std::ops::Range;

struct Walk {
    range: Range<usize>,
    /// By local of the range: how many statements set it, whether that has happened on the way here, and whether a use came first.
    sets: Vec<usize>,
    is_set: Vec<bool>,
    is_early: Vec<bool>,
}

/// For each local of this range, whether it is one. The first `parameters` have a value from the start.
pub fn find(body: &[Statement], range: Range<usize>, parameters: usize) -> Vec<bool> {
    let count = range.len();
    let mut walk = Walk {
        range,
        sets: (0..count).map(|it| usize::from(it < parameters)).collect(),
        is_set: (0..count).map(|it| it < parameters).collect(),
        is_early: vec![false; count],
    };
    walk.list(body, &mut Vec::new());
    let both = walk.sets.iter().zip(&walk.is_early);
    both.map(|(&sets, &is_early)| sets == 1 && !is_early)
        .collect()
}

impl Walk {
    fn uses(&mut self, local: usize) {
        if self.range.contains(&local) {
            let index = local - self.range.start;
            self.is_early[index] |= !self.is_set[index];
        }
    }

    fn sets(&mut self, local: usize, own: &mut Vec<usize>) {
        if self.range.contains(&local) {
            let index = local - self.range.start;
            self.sets[index] += 1;
            self.is_set[index] = true;
            own.push(index);
        }
    }

    /// What a list sets isn't set after it, as another way may lead there.
    fn nested(&mut self, statements: &[Statement]) {
        let mut own = Vec::new();
        self.list(statements, &mut own);
        for index in own {
            self.is_set[index] = false;
        }
    }

    fn list(&mut self, statements: &[Statement], own: &mut Vec<usize>) {
        for statement in statements {
            operands(statement, &mut |it| self.uses(it));
            match statement {
                Statement::Assign(local, _)
                | Statement::Bulk(local, ..)
                | Statement::Vector(local, _)
                | Statement::Call(local, ..)
                | Statement::ReadConstant(local, ..) => self.sets(*local, own),
                Statement::Storage(local, _, body) => {
                    self.sets(*local, own);
                    // The only way past it is through it.
                    self.list(body, own);
                }
                Statement::WithWitness(opened) => self.nested(&opened.body),
                Statement::Cond(_, on_true, on_false) => {
                    self.nested(on_true);
                    self.nested(on_false);
                }
                Statement::Switch(_, arms, otherwise) => {
                    arms.iter().for_each(|(_, body)| self.nested(body));
                    self.nested(otherwise);
                }
                Statement::Block(body) | Statement::Loop(body) => self.nested(body),
                Statement::Store(..)
                | Statement::Exit(_)
                | Statement::Return(_)
                | Statement::Abort
                | Statement::Unreachable => {}
            }
        }
    }
}

/// Whether a statement itself uses this local.
pub fn has_operand(statement: &Statement, local: usize) -> bool {
    let mut has = false;
    operands(statement, &mut |it| has |= it == local);
    has
}

/// Gives each local that a statement itself uses, and none that only a statement inside it does.
fn operands(statement: &Statement, found: &mut dyn FnMut(usize)) {
    match statement {
        Statement::Assign(_, value) => of_value(value, found),
        Statement::Store(place, value) => {
            of_place(place, found);
            operand(value, found);
        }
        Statement::Bulk(_, _, operands) => operands.iter().for_each(|it| operand(it, found)),
        Statement::Vector(_, vector) => match vector {
            Vector::EachLane(value) | Vector::AllOnesIf(value) => of_value(value, found),
            Vector::FromArray(it) | Vector::ToArray(it) | Vector::ToBitmask(it) => {
                operand(it, found)
            }
            Vector::Select(_, a, b, c) => [a, b, c].iter().for_each(|it| operand(it, found)),
            Vector::Fold(_, a, b) | Vector::Shuffle(a, b, _) | Vector::Swizzle(a, b) => {
                operand(a, found);
                operand(b, found);
            }
            Vector::Sha256Rounds(state, words) => {
                operand(state, found);
                operand(words, found);
            }
            Vector::Sha256Schedule(words) => operand(words, found),
        },
        Statement::Call(_, callee, operands) => {
            of_callee(callee, found);
            operands.iter().for_each(|it| operand(it, found));
        }
        Statement::ReadConstant(_, witness, ..) => of_generic(witness, found),
        Statement::WithWitness(opened) => operand(&opened.table, found),
        Statement::Cond(it, ..) | Statement::Switch(it, ..) | Statement::Return(it) => {
            operand(it, found)
        }
        Statement::Storage(..)
        | Statement::Block(_)
        | Statement::Loop(_)
        | Statement::Exit(_)
        | Statement::Abort
        | Statement::Unreachable => {}
    }
}

fn operand(it: &Operand, found: &mut dyn FnMut(usize)) {
    if let Operand::Copy(local) = it {
        found(*local);
    }
}

fn of_place(place: &Place, found: &mut dyn FnMut(usize)) {
    operand(&place.pointer, found);
    for projection in &place.projections {
        if let Projection::Further(it) | Projection::Element(it) = projection {
            operand(it, found);
        }
    }
}

fn of_generic(generic: &Generic, found: &mut dyn FnMut(usize)) {
    if let Generic::Table(it) | Generic::TablePart(it, _) = generic {
        operand(it, found);
    }
}

fn of_callee(callee: &Callee, found: &mut dyn FnMut(usize)) {
    match callee {
        Callee::Function(_, more, _) => more.iter().for_each(|it| of_generic(it, found)),
        Callee::Method(witness, _, _, more, _) => {
            of_generic(witness, found);
            more.iter().for_each(|it| of_generic(it, found));
        }
        Callee::Indirect(it, _) => operand(it, found),
    }
}

fn of_value(value: &Rvalue, found: &mut dyn FnMut(usize)) {
    match value {
        Rvalue::Operand(it)
        | Rvalue::Unary(_, _, it)
        | Rvalue::Cast(_, _, _, it)
        | Rvalue::ChooseBits(_, it)
        | Rvalue::Extract(it, _, _)
        | Rvalue::VariantOf(it) => operand(it, found),
        Rvalue::Binary(_, _, a, b) => {
            operand(a, found);
            operand(b, found);
        }
        Rvalue::MulAdd(_, operands) => operands.iter().for_each(|it| operand(it, found)),
        Rvalue::Construct(_, _, operands) | Rvalue::Intrinsic(_, _, operands) => {
            operands.iter().for_each(|it| operand(it, found))
        }
        Rvalue::Load(place) | Rvalue::AddressOf(place) | Rvalue::VariantAt(place) => {
            of_place(place, found)
        }
        Rvalue::SizeFrom(it) | Rvalue::AlignFrom(it) => of_generic(it, found),
        Rvalue::IsSame(a, b) => {
            of_generic(a, found);
            of_generic(b, found);
        }
        Rvalue::FunctionPointer(callee) => of_callee(callee, found),
        Rvalue::SizeOf(_)
        | Rvalue::AlignOf(_)
        | Rvalue::ConstValue(_)
        | Rvalue::TablePointer(_)
        | Rvalue::StaticPointer(_)
        | Rvalue::ThreadLocalPointer(_) => {}
    }
}
