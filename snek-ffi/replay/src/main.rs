//! `ffi-replay CRATE FOLDER`: writes C to stdout that makes each call which Rattle's interpreter recorded of a crate, and
//! compares each answer. FOLDER is the crate's own in `rattle/`.
//!
//! It makes them three times: with the plain functions, with their `_ref` twins, and with both on a thread of Rust's where
//! there is a `_homed` one. It knows the C ABI, and never reads the glue.

mod c;

use snek_ffi::abi::Abi;
use std::path::PathBuf;
use std::process::ExitCode;

type Error = Box<dyn std::error::Error>;

fn write() -> Result<(), Error> {
    let mut words = std::env::args().skip(1);
    let folder = PathBuf::from(words.next().ok_or("ffi-replay FOLDER")?);
    let library = snek_ffi::read(&folder)?;
    let abi = Abi::new(&library.api, &library.name)?;
    let calls = std::fs::read_to_string(folder.join("mir/calls.txt"))?;
    let calls: Vec<serde_json::Value> = (calls.lines())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    print!("{}", c::program(&abi, &calls)?);
    Ok(())
}

fn main() -> ExitCode {
    match write() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
