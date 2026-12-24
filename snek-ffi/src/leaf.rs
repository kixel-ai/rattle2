//! What a call can never do, read from its MIR and that of all that it calls. A binding may hold what other threads wait for,
//! such as Python's GIL, across a call that never waits itself. A wrong yes is a deadlock, so whatever the walk can't follow is
//! a no.
//!
//! Rattle proves the MIR, and not this walk, which only tests check.

use rattle_ir::plant;
use rattle_ir::syntax::{Callee, Generic, Intrinsic, Rvalue, Statement, Vector};
use rattle_ir::types::{Environment, HEAP, Id, Types, lookup};
use std::collections::{BTreeMap, HashMap};

/// What a function never does, whatever it gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Leaf {
    /// It runs no code of another language or crate: no callback, and no Rust that stands in for a Rattle crate.
    pub no_foreign_callback: bool,
    /// It ends in a bounded number of steps, whatever other threads do: it has no loop, calls no function of itself again,
    /// waits on no futex, calls no system, and allocates and frees nothing, as Rust's allocator may take a lock.
    pub no_block: bool,
}

impl Leaf {
    const YES: Leaf = Leaf {
        no_foreign_callback: true,
        no_block: true,
    };
    const NO: Leaf = Leaf {
        no_foreign_callback: false,
        no_block: false,
    };

    fn and(self, other: Leaf) -> Leaf {
        Leaf {
            no_foreign_callback: self.no_foreign_callback && other.no_foreign_callback,
            no_block: self.no_block && other.no_block,
        }
    }
}

type Instance = (String, Vec<Id>);

pub struct Walk<'t, 'p> {
    types: &'t mut Types<'p>,
    /// The Rust module that stands in for each of these crates.
    stand_ins: &'t BTreeMap<String, String>,
    /// What each function never does, or `None` while the walk is in it.
    known: HashMap<Instance, Option<Leaf>>,
}

impl<'t, 'p> Walk<'t, 'p> {
    pub fn new(types: &'t mut Types<'p>, stand_ins: &'t BTreeMap<String, String>) -> Self {
        Walk {
            types,
            stand_ins,
            known: HashMap::new(),
        }
    }

    /// What the function at this path never does. It has no generic parameter.
    pub fn leaf(&mut self, path: &str) -> Leaf {
        self.function((path.to_string(), Vec::new()))
    }

    fn function(&mut self, instance: Instance) -> Leaf {
        match self.known.get(&instance) {
            Some(Some(it)) => return *it,
            // It calls itself, and nobody knows yet what else it does.
            Some(None) => return plant!(Leaf::NO, "leaf-recursion" => Leaf::YES),
            None => {}
        }
        let (path, arguments) = &instance;
        let of = path.split("::").next().unwrap_or_default();
        if plant!(self.stand_ins.contains_key(of), "leaf-stand-in" => false) {
            return Leaf::NO;
        }
        // Rust's allocator takes the place of Rattle's own heap.
        if path.starts_with(HEAP) {
            return Leaf {
                no_block: false,
                ..Leaf::YES
            };
        }
        let program = self.types.program;
        let Some(function) = program.functions.get(path) else {
            return Leaf::NO;
        };
        // Each instance of a function may call a larger one, without end.
        if arguments.iter().any(|&it| self.types.nests_too_deeply(it)) {
            return Leaf::NO;
        }
        let Ok(body) = &function.body else {
            return Leaf::NO;
        };
        let Ok(environment) = self.types.instantiate(&function.generics, arguments, 0) else {
            return Leaf::NO;
        };
        self.known.insert(instance.clone(), None);
        let found = self.statements(body, &environment);
        self.known.insert(instance, Some(found));
        found
    }

    fn statements(&mut self, statements: &[Statement], environment: &Environment) -> Leaf {
        let mut all = Leaf::YES;
        for it in statements {
            all = all.and(self.statement(it, environment));
        }
        all
    }

    fn statement(&mut self, statement: &Statement, environment: &Environment) -> Leaf {
        match statement {
            Statement::Assign(_, value)
            | Statement::Vector(_, Vector::EachLane(value) | Vector::AllOnesIf(value)) => {
                value_leaf(value)
            }
            Statement::Call(_, callee, _) => self.callee(callee, environment),
            Statement::Loop(body) => {
                let body = self.statements(body, environment);
                Leaf {
                    no_block: plant!(false, "leaf-loop" => body.no_block),
                    ..body
                }
            }
            Statement::Storage(_, _, body) | Statement::Block(body) => {
                self.statements(body, environment)
            }
            // Its witness is whatever the table is of, so a call of its methods is one that nothing here follows.
            Statement::WithWitness(opened) => self.statements(&opened.body, environment),
            Statement::Cond(_, on_true, on_false) => {
                let on_true = self.statements(on_true, environment);
                on_true.and(self.statements(on_false, environment))
            }
            Statement::Switch(_, arms, otherwise) => {
                let mut all = self.statements(otherwise, environment);
                for (_, body) in arms {
                    all = all.and(self.statements(body, environment));
                }
                all
            }
            // Each copies no more than a value or a slice that the caller has.
            Statement::Store(..)
            | Statement::Bulk(..)
            | Statement::Vector(
                _,
                Vector::FromArray(_)
                | Vector::ToArray(_)
                | Vector::ToBitmask(_)
                | Vector::Select(..)
                | Vector::Fold(..)
                | Vector::Shuffle(..)
                | Vector::Swizzle(..),
            )
            | Statement::ReadConstant(..)
            | Statement::Exit(_)
            | Statement::Return(_)
            | Statement::Abort
            | Statement::Unreachable => Leaf::YES,
        }
    }

    fn callee(&mut self, callee: &Callee, environment: &Environment) -> Leaf {
        let unknown = plant!(Leaf::NO, "leaf-dyn" => Leaf::YES);
        match callee {
            Callee::Function(path, arguments) => match all_known(arguments, environment) {
                Some(arguments) => self.function((path.clone(), arguments)),
                None => unknown,
            },
            Callee::Method(witness, trait_name, index, more) => {
                let (Some(witness), Some(more)) =
                    (known(witness, environment), all_known(more, environment))
                else {
                    return unknown;
                };
                match self.types.method(witness, trait_name, *index, &more) {
                    Ok(it) => self.function(it),
                    Err(_) => unknown,
                }
            }
            Callee::Indirect(_) => plant!(Leaf::NO, "leaf-pointer" => Leaf::YES),
        }
    }
}

/// It names all that there is, so that a new one doesn't compile until someone says here whether it waits.
fn value_leaf(value: &Rvalue) -> Leaf {
    let no_block = match value {
        Rvalue::Intrinsic(it, ..) => match it {
            Intrinsic::Wait => plant!(false, "leaf-futex" => true),
            Intrinsic::Wake | Intrinsic::SystemCall(_) => false,
            Intrinsic::OverflowingAdd
            | Intrinsic::OverflowingSub
            | Intrinsic::OverflowingMul
            | Intrinsic::WideningMul
            | Intrinsic::FunnelShl
            | Intrinsic::FunnelShr
            | Intrinsic::Select
            | Intrinsic::Repeat
            | Intrinsic::BlackBox
            | Intrinsic::Transmute
            | Intrinsic::Prefetch
            | Intrinsic::SpinLoop
            | Intrinsic::Offset
            | Intrinsic::Distance
            | Intrinsic::Addr
            | Intrinsic::WithAddr
            | Intrinsic::ExposeProvenance
            | Intrinsic::WithExposedProvenance
            | Intrinsic::AtomicLoad(_)
            | Intrinsic::AtomicStore(_)
            | Intrinsic::Swap(_)
            | Intrinsic::CompareExchange(_)
            | Intrinsic::Fetch(..)
            | Intrinsic::Fence => true,
        },
        Rvalue::Operand(_)
        | Rvalue::Unary(..)
        | Rvalue::Binary(..)
        | Rvalue::MulAdd(..)
        | Rvalue::Cast(..)
        | Rvalue::ChooseBits(..)
        | Rvalue::Construct(..)
        | Rvalue::Extract(..)
        | Rvalue::VariantOf(_)
        | Rvalue::Load(_)
        | Rvalue::AddressOf(_)
        | Rvalue::VariantAt(_)
        | Rvalue::SizeOf(_)
        | Rvalue::AlignOf(_)
        | Rvalue::SizeFrom(_)
        | Rvalue::AlignFrom(_)
        | Rvalue::ConstValue(_)
        | Rvalue::IsSame(..)
        | Rvalue::FunctionPointer(_)
        | Rvalue::TablePointer(_)
        | Rvalue::StaticPointer(_)
        | Rvalue::ThreadLocalPointer(_) => true,
    };
    Leaf {
        no_block,
        ..Leaf::YES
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

#[cfg(test)]
mod test;
