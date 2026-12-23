//! Compares the port of `kongest` with the real one, at the commit that it was ported from.
//!
//! `calls` drives the real controllers over a simulated bottleneck and prints each call. `check` reads those lines back
//! with what `rattle/parity` got from the port, and runs them again on the real ones.

mod replay;
mod simulate;

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("calls") => {
            for call in simulate::calls() {
                println!("{call}");
            }
            ExitCode::SUCCESS
        }
        Some("check") => {
            let mut lines = String::new();
            std::io::stdin()
                .read_to_string(&mut lines)
                .expect("the answers aren't text");
            match check(&lines) {
                Ok(count) => {
                    eprintln!("the port gives the same answers to {count} calls");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: parity-kongest calls | check < ANSWERS");
            ExitCode::FAILURE
        }
    }
}

fn check(lines: &str) -> Result<usize, String> {
    let expected = simulate::calls();
    let mut replay = replay::Replay::new();
    let mut scenario = "";
    for (index, line) in lines.lines().enumerate() {
        let (call, port) = line
            .split_once(" = ")
            .ok_or_else(|| format!("no answer in `{line}`"))?;
        if expected.get(index).map(String::as_str) != Some(call) {
            return Err(format!(
                "line {} isn't the call we asked for: `{call}`",
                index + 1
            ));
        }
        if call.starts_with("new") {
            scenario = call;
        }
        let real = replay.call(call);
        if port != real {
            return Err(format!(
                "line {}, after `{scenario}`: `{call}`\n  moq:  {real}\n  port: {port}",
                index + 1
            ));
        }
    }
    let count = lines.lines().count();
    if count != expected.len() {
        return Err(format!("{count} answers to {} calls", expected.len()));
    }
    Ok(count)
}
