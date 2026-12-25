//! The recorded inputs of a program's functions, which `mir/cases.txt` has: a line for each, such as `lite_cases 0102 7`, with the
//! function, its input as hexadecimal and what it answers. Tests in Miri run only those with `miri` at the end.
//!
//! `just record` picks the inputs. An answer of the program's original has `oracle` after it, and nothing here writes another
//! in its place. What has none is what Rattle's interpreter gives, which `just mir` writes.

use crate::answers::Wanted;
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

#[cfg(test)]
mod test;

/// The file in a program's `mir` folder.
pub const FILE: &str = "cases.txt";
/// The same, as the `answers` of an `[oracle]` in the program's own `snek.toml` name it.
pub const PATH: &str = "mir/cases.txt";
/// What follows an answer that the original gave.
const ORACLE: &str = "oracle";
/// What ends the line of a case that Miri runs too, which hasn't the time for all.
const MIRI: &str = "miri";

/// One line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// The last part of the function's path. A name that the interpreter runs nothing for is one that only tests know.
    pub function: String,
    /// In hexadecimal.
    pub input: String,
    /// None until `just mir` asked the interpreter.
    pub answer: Option<String>,
    /// Whether that is the original's.
    pub is_oracle: bool,
    /// Whether Miri runs it too.
    pub is_miri: bool,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.function, self.input)?;
        if let Some(answer) = &self.answer {
            write!(f, " {answer}")?;
        }
        if self.is_oracle {
            write!(f, " {ORACLE}")?;
        }
        if self.is_miri {
            write!(f, " {MIRI}")?;
        }
        Ok(())
    }
}

/// Why a file isn't one of these.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// This line has other parts.
    Line(String),
    /// This function has this input twice.
    Twice(String, String),
    /// These are answers of the interpreter for a name that it runs nothing for.
    Unknown(String),
    /// The interpreter answered this many inputs of this function, which has more or fewer.
    Count(String, usize),
    /// The original answers otherwise than the interpreter, which gives this for the case.
    Differs(Case, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Line(it) => write!(f, "`{it}` is no `FUNCTION INPUT ANSWER`"),
            Error::Twice(function, input) => write!(f, "{function} has `{input}` twice"),
            Error::Unknown(it) => write!(f, "the interpreter runs no `{it}`"),
            Error::Count(it, count) => {
                write!(
                    f,
                    "the interpreter gave {count} answers for {it}, not one each"
                )
            }
            Error::Differs(it, answer) => write!(
                f,
                "`{it}` is what the original answers, and Rattle's interpreter gives {answer}"
            ),
        }
    }
}

impl core::error::Error for Error {}

/// Reads a file, whose lines are in order.
pub fn read(text: &str) -> Result<Vec<Case>, Error> {
    let mut seen = BTreeSet::new();
    let mut cases = Vec::new();
    for line in text.lines() {
        let wrong = || Error::Line(line.to_owned());
        let mut parts: Vec<&str> = line.split(' ').collect();
        let is_miri = parts.pop_if(|it| *it == MIRI).is_some();
        let (function, input, answer, is_oracle) = match *parts.as_slice() {
            [function, input] => (function, input, None, false),
            [function, input, answer] => (function, input, Some(answer), false),
            [function, input, answer, ORACLE] => (function, input, Some(answer), true),
            _ => return Err(wrong()),
        };
        let is_digit = |it: u8| it.is_ascii_digit() || (b'a'..=b'f').contains(&it);
        let is_hex = input.len().is_multiple_of(2) && input.bytes().all(is_digit);
        if function.is_empty() || !is_hex || answer.is_some_and(str::is_empty) {
            return Err(wrong());
        }
        if !seen.insert((function, input)) {
            return Err(Error::Twice(function.to_owned(), input.to_owned()));
        }
        cases.push(Case {
            function: function.to_owned(),
            input: input.to_owned(),
            answer: answer.map(ToOwned::to_owned),
            is_oracle,
            is_miri,
        });
    }
    Ok(cases)
}

/// The same lines again.
pub fn write(cases: &[Case]) -> String {
    cases.iter().map(|it| format!("{it}\n")).collect()
}

/// The inputs of one function, each on a line, as the interpreter reads them.
pub fn inputs(cases: &[Case], function: &str) -> String {
    let own = cases.iter().filter(|it| it.function == function);
    own.map(|it| format!("{}\n", it.input)).collect()
}

/// The functions that the interpreter runs on inputs, by the name that a case has for each.
pub fn functions(wanted: &Wanted) -> impl Iterator<Item = &str> {
    wanted
        .interpreted
        .iter()
        .map(|it| crate::answers::short(it))
}

/// Puts in what the interpreter answered, by function, a line for each of `inputs`. It refuses all of it if one isn't what the
/// original answered.
pub fn answer(cases: &mut [Case], answers: &BTreeMap<String, String>) -> Result<(), Error> {
    for (function, text) in answers {
        let count = text.lines().count();
        let own = cases.iter_mut().filter(|it| it.function == *function);
        let own: Vec<_> = own.collect();
        if own.len() != count {
            return Err(Error::Count(function.clone(), count));
        }
        for (case, answer) in own.into_iter().zip(text.lines()) {
            if !case.is_oracle {
                case.answer = Some(answer.to_owned());
            } else if case.answer.as_deref() != Some(answer) {
                return Err(Error::Differs(case.clone(), answer.to_owned()));
            }
        }
    }
    // Only a test compares these, and only with the original.
    let alone = |it: &&Case| !it.is_oracle && !answers.contains_key(&it.function);
    match cases.iter().find(alone) {
        Some(it) => Err(Error::Unknown(it.function.clone())),
        None => Ok(()),
    }
}
