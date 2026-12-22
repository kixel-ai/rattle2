//! The part of MIR that has a translation. `logic/semantics/language/src/Syntax.antt` in Rattle has all of it.

use std::collections::HashMap;

/// A type as one item writes it, where `Term` is a parameter or a term of that item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ty {
    Unit,
    Bool,
    Usize,
    Pointer,
    /// An unsigned integer of this many bits.
    Int(u32),
    Term(usize),
}

#[derive(Debug)]
pub enum Term {
    Type(Ty),
    Named(String, Vec<usize>),
    /// An element and a length, which is a constant or the number of a term.
    Array(Ty, Length),
    Const(u64),
}

#[derive(Clone, Copy, Debug)]
pub enum Length {
    Known(u64),
    Term(usize),
}

#[derive(Debug, Default)]
pub struct Generics {
    pub parameters: usize,
    pub terms: Vec<Term>,
}

/// A struct. An enum has more variants, and is refused.
#[derive(Debug)]
pub struct Struct {
    pub generics: Generics,
    pub fields: Vec<Ty>,
    /// The fields' numbers in the order that they lie in memory.
    pub order: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
pub enum Operand {
    Copy(usize),
    Constant(u64, Ty),
}

#[derive(Debug)]
pub enum Projection {
    Field(usize),
    /// The place of the same type that is this many further on.
    Further(Operand),
    Element(Operand),
}

#[derive(Debug)]
pub struct Place {
    pub pointer: Operand,
    pub ty: Ty,
    pub projections: Vec<Projection>,
}

/// Arithmetic that is `strict` faults on overflow, which Rattle's proof rules out, so it can wrap here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug)]
pub enum Rvalue {
    Operand(Operand),
    Binary(BinaryOp, Ty, Operand, Operand),
    Cast(Ty, Ty, Operand),
    Construct(Ty, Vec<Operand>),
    /// An array of this type with the same value in each element.
    Repeat(Ty, Operand),
    Extract(Operand, usize),
    Load(Place),
    AddressOf(Place),
}

#[derive(Debug)]
pub enum Statement {
    Assign(usize, Rvalue),
    Store(Place, Operand),
    Call(usize, String, Vec<usize>, Vec<Operand>),
    /// Sets a local to the address of memory for a value of this type, which lasts as long as the body.
    Storage(usize, Ty, Vec<Statement>),
    Cond(Operand, Vec<Statement>, Vec<Statement>),
    Switch(Operand, Vec<(Vec<u64>, Vec<Statement>)>, Vec<Statement>),
    Block(Vec<Statement>),
    Loop(Vec<Statement>),
    /// Jumps to the end of an enclosing block or the top of an enclosing loop. The innermost is 0.
    Exit(usize),
    Return(Operand),
}

#[derive(Debug)]
pub struct Function {
    pub generics: Generics,
    /// The parameters, and then the variables.
    pub locals: Vec<Ty>,
    pub parameters: usize,
    pub result: Ty,
    pub body: Vec<Statement>,
}

#[derive(Debug, Default)]
pub struct Program {
    pub functions: HashMap<String, Function>,
    pub structs: HashMap<String, Struct>,
}
