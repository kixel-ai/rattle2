//! Checks that the LLVM of `mir2llvm` refines the MIR that it came from, function by function: whatever MIR defines, LLVM does the
//! same, returns the same and writes the same to memory, and each fact that the text tells LLVM's optimizer holds.
//!
//! [`walk`](subject::walk) goes through both at once, with one symbolic state. What isn't the same term already becomes a goal, and
//! [`settle`](verdict::settle) has Z3 and Bitwuzla decide each. A construct that has no rule here is refused by its name.
//!
//! - [`llvm`] reads the text, and takes only what `mir2llvm` writes. [`layout`] follows Rattle's rules again, and [`form`] says from
//!   them how a call passes a value. Neither uses code that `mir2llvm` does.
//! - [`term`] has numbers that nobody knows yet, [`rope`] the bytes of a value, and [`smt`] writes them for the solvers.
//! - [`source`] is what MIR's expressions mean, [`target`] what LLVM's instructions do, and [`mod@walk`] the state that both share.
//! - [`lockstep`] pairs MIR's statements with LLVM's blocks, and [`module`] the functions, statics and tables.
//!
//! # What it takes for granted
//!
//! - What `rattle_ir` reads: the parser, how generics resolve, and which tables fit a `dyn`. The rules of `Layout/Rules.antt`, of MIR and
//!   of LLVM's language, as they are read here. LLVM's verifier, which checks types and that a register is set before its use.
//! - That an `alloca` is apart from all memory that MIR has. Where MIR gives a local an address, LLVM's own is that one.
//! - That a function which goes on forever, or runs out of stack, does so in both. An induction over the rounds of each loop shows only
//!   that whatever comes of one is the same.
//! - That an operator on floats gives the same bits in both, also which NaN: in [`smt`] they are functions that nothing is known of. So
//!   integers, memory and control flow are exact, and of floats it shows only that both sides do the same operators on the same operands,
//!   and nothing of what IEEE 754 says they give.
//! - That the runtime allocates, waits and writes as `mir2llvm` declares it.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod form;
pub mod layout;
pub mod llvm;
pub mod lockstep;
pub mod module;
pub mod rope;
pub mod smt;
pub mod source;
pub mod subject;
pub mod target;
pub mod term;
pub mod verdict;
pub mod walk;
