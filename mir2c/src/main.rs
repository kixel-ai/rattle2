//! `mir2c NAME... < program.mir > program.c`: writes the named functions, and those that they call, as C.

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let exports: Vec<String> = std::env::args().skip(1).collect();
    let mut text = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut text) {
        eprintln!("error: can't read the MIR: {error}");
        return ExitCode::FAILURE;
    }
    match mir2c::translate(&text, &exports) {
        Ok(c) => {
            print!("{c}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
