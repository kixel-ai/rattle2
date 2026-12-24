//! How fast a crate's functions are: the program that runs them, and what is made of its counts.
//!
//! Every function that Rattle's interpreter runs takes the bytes of one input and returns a number. So one program can run
//! any of them over the recorded inputs, whichever compiler built it.

use crate::Digest;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod test;

/// Counts the instructions of a program's functions, in the sandbox.
pub(crate) const COUNT: &str = include_str!("bench/count.sh");
/// Times those of one or more programs, in turns.
pub(crate) const TIME: &str = include_str!("bench/time.py");
/// What `driver` adds to a crate, after the function for each entry.
const REST: &str = include_str!("bench/driver.rt");
/// The program around the Rust that `snek rs` makes of `ENTRY`.
pub const MAIN: &str = include_str!("bench/main.rs.txt");
/// The function that `driver` adds: it takes which entry to run, how often, and the text of the inputs.
pub const ENTRY: &str = "snek_bench";
const OWN_MAIN: &str = "fn main() -> u8 {";
/// What the driver mixes the answers with, which is FNV's prime.
const PRIME: u64 = 0x100_0000_01b3;

/// Programs with the same entries, and what they run on.
#[derive(Debug, Clone)]
pub struct Programs {
    /// The crate that they are of.
    pub crate_name: String,
    /// The executables.
    pub programs: Vec<Digest>,
    /// The file of recorded inputs.
    pub cases: Digest,
    /// How many entries the first program has.
    pub entries: usize,
    /// Those that the second lacks.
    pub lacks: Vec<usize>,
}

/// Why there is nothing to measure.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Its root has this many mains of the form that all programs which we translate have.
    Mains(usize),
    /// This isn't a path in the crate.
    Outside(String),
    /// The compiler wrote an executable that this can't change.
    Executable(&'static str),
    /// A step printed this line instead of a count.
    Line(String),
    /// These answers aren't all numbers.
    Answer(String),
    /// No benchmark has a name like this.
    NoSuch(String),
    /// The first is there, and the second, which it should be compared with, isn't.
    Alone(String, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Mains(it) => {
                write!(f, "src/main.rt has {it} lines `{OWN_MAIN}` instead of one")
            }
            Error::Outside(it) => write!(f, "`{it}` is no function of the crate"),
            Error::Executable(it) => write!(f, "the executable {it}"),
            Error::Line(it) => write!(f, "`{it}` is no count"),
            Error::Answer(it) => write!(f, "`{it}` is no answer"),
            Error::NoSuch(it) => write!(f, "no benchmark is like `{it}`"),
            Error::Alone(it, other) => write!(f, "`{it}` has no `{other}` beside it"),
        }
    }
}

impl core::error::Error for Error {}

/// The root of a program, with a `main` that runs its entries over the inputs in a file instead of its own. An entry that it
/// lacks keeps its number, and does nothing.
pub fn driver(source: &str, crate_name: &str, entries: &[Option<String>]) -> Result<String, Error> {
    let mains = source.lines().filter(|it| *it == OWN_MAIN).count();
    if mains != 1 {
        return Err(Error::Mains(mains));
    }
    let mut text = String::new();
    for line in source.lines() {
        // It stays, since others may call it.
        text.push_str(if line == OWN_MAIN {
            "fn snek_own_main() -> u8 {"
        } else {
            line
        });
        text.push('\n');
    }
    let mut arms = String::new();
    for (index, entry) in entries.iter().enumerate() {
        let Some(entry) = entry else { continue };
        let path = entry
            .strip_prefix(crate_name)
            .filter(|it| it.starts_with("::"))
            .ok_or_else(|| Error::Outside(entry.clone()))?;
        // A function of its own for each, so that a compiler sees no other in its loop.
        text.push_str(&format!(
            "
fn snek_bench_{index}(count: u64, inputs: &[Vec<u8>]) -> u64 {{
    let mut total: u64 = 0;
    let mut i: u64 = 0;
    while i < count {{
        for it in inputs {{
            total = (total ^ crate{path}(it.as_slice())).wrapping_mul({PRIME});
        }}
        i += 1;
    }}
    total
}}
"
        ));
        arms.push_str(&format!(
            "        {index} => snek_bench_{index}(count, inputs),\n"
        ));
    }
    text.push_str(&REST.replace("        // ENTRIES\n", &arms));
    Ok(text)
}

/// What the driver prints after one pass, if each answer is what this file has at the end of its line.
pub fn total(answers: &str) -> Result<u64, Error> {
    let mut total = 0_u64;
    for line in answers.lines() {
        let answer = line.split_whitespace().next_back();
        let answer: Option<u64> = answer.and_then(|it| it.parse().ok());
        let answer = answer.ok_or_else(|| Error::Answer(line.to_owned()))?;
        total = (total ^ answer).wrapping_mul(PRIME);
    }
    Ok(total)
}

/// What some work costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost {
    /// Instructions, or nanoseconds that all its threads together had a CPU, for user and system. Only this ranks it.
    pub cost: u64,
    /// Nanoseconds by the clock, if it was timed. More threads shorten that, and save nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elapsed: Option<u64>,
}

/// What a program did in one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Measured {
    /// Which program.
    pub program: usize,
    /// Which entry.
    pub entry: usize,
    /// Of one pass over the inputs, without what the process costs before and after.
    pub cost: Cost,
    /// What `total` gives for the answers of one pass.
    pub total: u64,
}

/// Reads what the scripts print: the program, the entry, the passes, their cost, that of no pass, and the total of one. If
/// they were timed, what the clock says of the passes and of none is last.
pub fn measured(text: &str) -> Result<Vec<Measured>, Error> {
    let read = |line: &str| {
        let numbers: Option<Vec<u64>> = line.split(' ').map(|it| it.parse().ok()).collect();
        let numbers = numbers?;
        let (&[program, entry, passes, cost, idle, total], clock) = numbers.split_first_chunk()?;
        let of_one = |all: u64, idle| all.checked_sub(idle)?.checked_div(passes);
        let elapsed = match *clock {
            [] => None,
            [all, idle] => Some(of_one(all, idle)?),
            _ => return None,
        };
        Some(Measured {
            program: program.try_into().ok()?,
            entry: entry.try_into().ok()?,
            cost: Cost {
                cost: of_one(cost, idle)?,
                elapsed,
            },
            total,
        })
    };
    text.lines()
        .map(|line| read(line).ok_or_else(|| Error::Line(line.to_owned())))
        .collect()
}

/// The text that a `*` in this pattern stands for in the name, which is empty without one.
fn star<'a>(pattern: &str, name: &'a str) -> Option<&'a str> {
    match pattern.split_once('*') {
        Some((start, end)) => name.strip_prefix(start)?.strip_suffix(end),
        None => (name == pattern).then_some(""),
    }
}

/// Which of these benchmarks to compare with which, by the pairs of a `snek.toml`.
pub fn paired(names: &[String], pairs: &[[String; 2]]) -> Result<Vec<[String; 2]>, Error> {
    let mut found = Vec::new();
    for [port, original] in pairs {
        let before = found.len();
        for name in names {
            let Some(it) = star(port, name) else { continue };
            let other = original.replacen('*', it, 1);
            if !names.contains(&other) {
                return Err(Error::Alone(name.clone(), other));
            }
            found.push([name.clone(), other]);
        }
        if found.len() == before {
            return Err(Error::NoSuch(port.clone()));
        }
    }
    Ok(found)
}

const PAGE: u64 = 4096;
/// What starts before `_start`: it writes to each page of 9 MB below the stack's pointer, and puts that back.
const STUB: [u8; 34] = [
    0x48, 0x89, 0xe0, // mov rax, rsp
    0xb9, 0x00, 0x09, 0x00, 0x00, // mov ecx, 0x900
    0x48, 0x81, 0xec, 0x00, 0x10, 0x00, 0x00, // sub rsp, 4096
    0xc7, 0x04, 0x24, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rsp], 0
    0xff, 0xc9, // dec ecx
    0x75, 0xee, // jnz -18
    0x48, 0x89, 0xc4, // mov rsp, rax
    0xe9, // jmp rel32, to where the program began
    0xcc, 0xcc, 0xcc, 0xcc,
];
/// Where the address of that jump is.
const JUMP: usize = 30;

/// An executable of Rattle's that Valgrind can run.
///
/// Rattle's `_start` finds out where its stack ends with a system call that reads each page of it. Linux grows the stack for
/// that and Valgrind doesn't, so there the program believes that it has none. This one writes to those pages first. Linux
/// itself would stop it, as they are more than its usual 8 MB.
pub fn grown(executable: &[u8]) -> Result<Vec<u8>, Error> {
    const LOAD: u64 = 1;
    const NOTE: u64 = 4;
    const READ_AND_RUN: u32 = 5;
    let short = || Error::Executable("ends too early");
    if !executable.starts_with(b"\x7fELF\x02\x01") {
        return Err(Error::Executable("isn't a 64-bit ELF file"));
    }
    let read = |at: usize, size: usize| {
        let bytes = executable.get(at..at.checked_add(size)?)?;
        let digits = bytes.iter().rev();
        Some(digits.fold(0_u64, |all, it| (all << 8) | u64::from(*it)))
    };
    let start = read(24, 8).ok_or_else(short)?;
    let table = read(32, 8).ok_or_else(short)?;
    let (size, count) = (
        read(54, 2).ok_or_else(short)?,
        read(56, 2).ok_or_else(short)?,
    );
    let (mut top, mut spare) = (0, None);
    for index in 0..count {
        let segment = || {
            let at = usize::try_from(table.checked_add(index.checked_mul(size)?)?).ok()?;
            let place = |field: usize| read(at.checked_add(field)?, 8);
            // Its last field, without which the table ends too early.
            place(48)?;
            Some((at, read(at, 4)?, place(16)?.checked_add(place(40)?)?))
        };
        let (at, kind, end) = segment().ok_or_else(short)?;
        if kind == LOAD {
            top = end.max(top);
        }
        if kind == NOTE && spare.is_none() {
            spare = Some(at);
        }
    }
    // Nothing that the program does depends on a note.
    let spare = spare.ok_or(Error::Executable("has no note to take the place of"))?;
    let far = || Error::Executable("is too large");
    let mut grown = executable.to_vec();
    grown.resize(executable.len().next_multiple_of(PAGE as usize), 0);
    let offset = u64::try_from(grown.len()).map_err(|_| far())?;
    let address = top.checked_next_multiple_of(PAGE).ok_or_else(far)?;
    let after = address.checked_add(STUB.len() as u64).ok_or_else(far)?;
    let jump = i32::try_from(start.wrapping_sub(after).cast_signed()).map_err(|_| far())?;
    let mut stub = STUB;
    write(&mut stub, JUMP, &jump.to_le_bytes()).ok_or_else(short)?;
    grown.extend(stub);

    let length = (STUB.len() as u64).to_le_bytes();
    let (offset, address) = (offset.to_le_bytes(), address.to_le_bytes());
    let mut segment = Vec::new();
    segment.extend((LOAD as u32).to_le_bytes());
    segment.extend(READ_AND_RUN.to_le_bytes());
    // Its place in the file and in memory, its size in both, and how it is aligned.
    for it in [offset, address, address, length, length, PAGE.to_le_bytes()] {
        segment.extend(it);
    }
    write(&mut grown, spare, &segment).ok_or_else(short)?;
    write(&mut grown, 24, &address).ok_or_else(short)?;
    Ok(grown)
}

fn write(bytes: &mut [u8], at: usize, new: &[u8]) -> Option<()> {
    let old = bytes.get_mut(at..at.checked_add(new.len())?)?;
    old.copy_from_slice(new);
    Some(())
}
