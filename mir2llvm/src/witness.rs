//! What says that a program's proof stands, which has to be there before LLVM is told a fact of it.

use rattle_ir::pkg::VerifiedPackage;
use rattle_ir::syntax::Program;

/// A program that nothing says a proof of. It has a translation, but one without [`Facts`](crate::Facts).
#[derive(Clone, Copy, Debug)]
pub struct UnprovedProgram<'p>(&'p Program);

impl<'p> UnprovedProgram<'p> {
    pub fn new(program: &'p Program) -> Self {
        Self(program)
    }

    /// Takes the word of a test or a measurement, whose answers something else checks. Clippy refuses it in `snek`: a fact that
    /// doesn't hold is undefined behaviour.
    pub fn assume_proven_for_testing(self) -> ProvenProgram<'p> {
        ProvenProgram(self.0)
    }
}

/// The MIR of a program that Rattle proved. Only what compared it with its proof makes one.
#[derive(Clone, Copy, Debug)]
pub struct ProvenProgram<'p>(&'p Program);

impl<'p> From<&'p VerifiedPackage> for ProvenProgram<'p> {
    fn from(it: &'p VerifiedPackage) -> Self {
        Self(&it.package().program)
    }
}

/// Says that the joined MIR of a build is the one that a verdict is about.
#[derive(Clone, Copy, Debug)]
pub struct JoinedProof(());

impl JoinedProof {
    /// Compares the two, byte for byte.
    pub fn compare(joined: &[u8], verdict: &[u8]) -> Result<Self, String> {
        match joined == verdict {
            true => Ok(Self(())),
            false => Err("the joined MIR isn't the one that was proven".into()),
        }
    }

    /// The program of the package that was made of the same joined MIR.
    pub fn of(self, program: &Program) -> ProvenProgram<'_> {
        ProvenProgram(program)
    }
}

/// What to translate, by whether something says that its proof stands.
#[derive(Clone, Copy, Debug)]
pub enum Input<'p> {
    Unproved(UnprovedProgram<'p>),
    Proven(ProvenProgram<'p>),
}

impl<'p> Input<'p> {
    pub(crate) fn program(self) -> &'p Program {
        match self {
            Input::Unproved(it) => it.0,
            Input::Proven(it) => it.0,
        }
    }
}

impl<'p> From<&'p Program> for Input<'p> {
    fn from(it: &'p Program) -> Self {
        Input::Unproved(UnprovedProgram(it))
    }
}

impl<'p> From<ProvenProgram<'p>> for Input<'p> {
    fn from(it: ProvenProgram<'p>) -> Self {
        Input::Proven(it)
    }
}
