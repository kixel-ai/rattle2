//! What Rattle's own tools make of a program in its language: its MIR, and the answers of its interpreter.

use crate::backend::{Inputs, RUNS, Result, execute, hex};
use crate::check::{Failure, Wrong};
use crate::rt::ENTRY;
use rattle_ir::syntax::Program;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The crates of the standard library, each after those that it uses.
const LIBRARY: [&str; 7] = ["core", "os", "access", "heap", "global", "alloc", "std"];
const INTERPRETER: &str = "Rattle's interpreter";

pub struct Rattle {
    /// The pinned compiler and the library that it made.
    library: PathBuf,
    /// The tools of this repository that `rattle/corpus/stage.sh fuzz` puts there.
    tools: PathBuf,
}

impl Rattle {
    pub fn find() -> Result<Rattle> {
        let library = std::env::var_os("STDLIB").ok_or(
            "STDLIB isn't set. `just fuzz-mir --tier2` takes it from `rattle/snek.sh pins`",
        )?;
        let it = Rattle {
            library: library.into(),
            tools: ".tmp/proofs".into(),
        };
        let mut all = vec![it.library.join("rattle")];
        all.extend(["join", "mirtext", "interpret"].map(|name| it.tools.join(name)));
        match all.iter().find(|it| !it.is_file()) {
            Some(it) => Err(format!(
                "{it:?} is missing. `just fuzz-mir --tier2` makes it"
            )),
            None => Ok(it),
        }
    }

    /// Compiles a program, and has the interpreter run it on these inputs.
    pub fn run(
        &self,
        folder: &Path,
        text: &str,
        inputs: &Inputs,
    ) -> std::result::Result<(Program, Vec<String>), Failure> {
        let refused = |it| Failure::new(Wrong::Frontend, it);
        // A library leaves the allocator to the program that it is in, and all of them need one.
        let text = format!("{text}fn main() {{}}\n");
        let whole = self.compile(folder, &text).map_err(refused)?;
        let slice = folder.join("slice");
        let mut cut = Command::new(self.tools.join("mirtext"));
        output(cut.arg("slice").arg(&whole).arg(ENTRY).arg(&slice)).map_err(refused)?;
        let answers = self.interpret(folder, &slice, inputs)?;
        let mut print = Command::new(self.tools.join("mirtext"));
        let json = output(print.arg("program").arg(whole).arg(ENTRY)).map_err(refused)?;
        let program = rattle_ir::pkg::program(&json).map_err(|it| refused(it.to_string()))?;
        Ok((program, answers))
    }

    /// The MIR of a crate with that of the library.
    fn compile(&self, folder: &Path, text: &str) -> Result<PathBuf> {
        let source = mir2llvm::tools::save(folder.join("fuzz.rt"), text)?;
        let (mir, whole) = (folder.join("fuzz.mir"), folder.join("whole"));
        let crates = self.library.join("crates");
        let mut rattle = Command::new(self.library.join("rattle"));
        rattle.arg("mir").arg("--output").arg(&mir);
        rattle.args(["--crate-name", "fuzz"]);
        for name in ["core", "std"] {
            rattle
                .arg("--interface")
                .arg(crates.join(format!("{name}.rti")));
            let codegen = crates.join(format!("{name}.rtc"));
            rattle.arg("--codegen-interface").arg(codegen);
        }
        output(rattle.arg(source))?;
        let mut join = Command::new(self.tools.join("join"));
        join.arg(&whole).arg("fuzz");
        join.args(LIBRARY.map(|it| crates.join(format!("{it}.rtb"))));
        output(join.arg(mir))?;
        Ok(whole)
    }

    fn interpret(
        &self,
        folder: &Path,
        slice: &Path,
        inputs: &Inputs,
    ) -> std::result::Result<Vec<String>, Failure> {
        let wrong = |it| Failure::new(Wrong::Stopped(INTERPRETER), it);
        let Inputs::Bytes(all) = inputs else {
            return Err(wrong("it only runs functions of bytes".into()));
        };
        let lines: String = all.iter().map(|it| hex(it) + "\n").collect();
        let cases = mir2llvm::tools::save(folder.join("cases"), &lines).map_err(wrong)?;
        let mut interpret = Command::new(self.tools.join("interpret"));
        interpret.arg(slice).args([ENTRY, "0"]);
        let ran = execute(&mut interpret, folder, Some(&cases), RUNS).map_err(wrong)?;
        match ran.stopped {
            None if ran.answers.len() == all.len() => Ok(ran.answers),
            why => {
                let at = ran.answers.len();
                let why = why.unwrap_or_else(|| "it gave too few answers".into());
                Err(Failure {
                    input: (at < all.len()).then_some(at),
                    ..wrong(why)
                })
            }
        }
    }
}

/// What a tool prints. None of them runs a generated program.
fn output(command: &mut Command) -> Result<Vec<u8>> {
    mir2llvm::tools::run_within(command, 6 * RUNS).map(String::into_bytes)
}
