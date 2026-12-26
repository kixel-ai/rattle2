//! With `player`, restrict the benchmark copy of moq_wire to seven kinds.
//! With `package`, OUT is a directory with the optimized web binding for the selected exports.
//! Writes a crate's module: `translate CRATE_FOLDER OUT [pure] [opt] [names] [described] [with=MIR] [only=PATH]...`. `described`
//! also writes `OUT.json`, and functions for a test to make each value. `with` adds a file of MIR that calls the crate's,
//! and `only` then names functions of any of it.

use mir2wasmgc::{Options, Source, describe, generate, translate};
use rattle_ir::{parse, proof};
use rattle_typed::instead;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [folder, out, flags @ ..] = &all[..] else {
        return Err("it takes a crate's folder and a file".into());
    };
    let has = |name: &str| flags.iter().any(|it| it == name);
    let mut source = Source::read(Path::new(folder))?;
    if has("player") {
        if !has("package") {
            return Err("player is only for benchmark packages".into());
        }
        for name in ["decode", "write"] {
            let path = format!("moq_wire::messages::{name}");
            let function = source
                .package
                .program
                .functions
                .get_mut(&path)
                .ok_or_else(|| path.clone())?;
            let body = function.body.as_mut().map_err(|e| e.clone())?;
            if restrict(body) != 1 {
                return Err(format!("expected one message dispatch in {path}"));
            }
        }
    }
    let only: Vec<String> = flags
        .iter()
        .filter_map(|it| it.strip_prefix("only="))
        .map(str::to_string)
        .collect();
    let more = flags.iter().find_map(|it| it.strip_prefix("with="));
    let options = Options {
        is_pure: has("pure"),
        is_optimized: has("opt"),
        has_names: has("names"),
    };
    let write = |name: &str, bytes: Vec<u8>| {
        std::fs::write(name, bytes).map_err(|error| format!("can't write {name}: {error}"))
    };
    if let Some(more) = more {
        let mut program = source.package.program;
        let text = proof::read(Path::new(more))?;
        program.join(parse::parse(&text)?)?;
        instead::put(&mut program)?;
        let paths: Vec<&str> = only.iter().map(|it| &**it).collect();
        return write(out, translate(&program, &paths, options)?);
    }
    if !only.is_empty() {
        source.exports = only;
    }
    if has("package") {
        return mir2wasmgc::package(vec![source], Path::new(out));
    }
    if has("described") {
        let (module, json) = describe(&source, options)?;
        write(&format!("{out}.json"), json.into_bytes())?;
        return write(out, module);
    }
    write(out, generate(&source, options)?)
}

// Size experiment only. Keep the original types and trap for everything
// outside the player. Neither this edit of the MIR nor its output is proven.
fn restrict(body: &mut [rattle_ir::syntax::Statement]) -> usize {
    use rattle_ir::syntax::Statement::*;
    let mut count = 0;
    for statement in body {
        match statement {
            Switch(_, arms, other) => {
                // The Kind and Message tags in moq_wire/src/messages.rt.
                // bench.mjs checks the selection by name against recordings.
                if arms.len() == 30
                    && arms
                        .iter()
                        .enumerate()
                        .all(|(i, (keys, _))| keys.as_slice() == [i as u128])
                {
                    arms.retain(|(keys, _)| {
                        matches!(keys.as_slice(), [0 | 2 | 8 | 13 | 14 | 21 | 26])
                    });
                    *other = vec![Abort];
                    count += 1;
                } else {
                    for (_, arm) in arms {
                        count += restrict(arm);
                    }
                    count += restrict(other);
                }
            }
            Storage(_, _, it) | Block(it) | Loop(it) => count += restrict(it),
            Cond(_, yes, no) => count += restrict(yes) + restrict(no),
            _ => {}
        }
    }
    count
}
