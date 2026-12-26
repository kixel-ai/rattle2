//! Writes TypeScript of functions in a crate's MIR and in more MIR that calls it: `joined CRATE_FOLDER MIR OUT PATH...`. Lines
//! of the latter that start with `//` are comments.

use rattle_ir::{parse, proof};
use rattle_typed::instead;
use std::path::Path;

fn main() -> Result<(), String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [folder, more, out, paths @ ..] = &all[..] else {
        return Err("it takes a crate's folder, a file of MIR, a folder and paths".into());
    };
    let mut program = proof::package(Path::new(folder))?.program;
    let text = proof::read(Path::new(more))?;
    let lines: Vec<&str> = text.lines().filter(|it| !it.starts_with("//")).collect();
    program.join(parse::parse(&lines.join("\n"))?)?;
    instead::put(&mut program)?;
    let paths: Vec<&str> = paths.iter().map(|it| &**it).collect();
    for (name, text) in mir2js::translate(&program, &paths, false)? {
        let path = Path::new(out).join(name);
        let failed = |error| format!("can't write {}: {error}", path.display());
        if let Some(it) = path.parent() {
            std::fs::create_dir_all(it).map_err(failed)?;
        }
        std::fs::write(&path, text).map_err(failed)?;
    }
    Ok(())
}
