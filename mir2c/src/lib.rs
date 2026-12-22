//! Translates the MIR that `rattle/mirtext` prints to C.
//!
//! Only tests check this. It refuses what it has no rule for, and names it.

mod emit;
mod parse;
mod syntax;
mod types;

/// Translates the functions with these names, and all that they call.
pub fn translate(mir: &str, exports: &[String]) -> Result<String, String> {
    emit::emit(&parse::parse(mir)?, exports)
}
