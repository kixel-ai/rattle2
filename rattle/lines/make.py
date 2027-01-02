"""make.py

Runs in the sandbox, and compiles /ours/lines into /proofs/lines with Rattle's compiler, whose `lower` it changes: before
each statement, that writes a constant to a local that no statement expects anything of. The constant is where the
statement starts in its file, plus 2^63, and its length times 2^32 if it can be what ends a block. So the marks take part in all that the compiler does later, and nothing has to
guess which MIR is whose.
"""

import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/ours")
import steps

# In the walk over a body, once for each statement. Those in a scope whose locals are plain have their own.
BEFORE = "            walk.go_to(function.end_of(point));\n            if has_flags {\n                flags::clear_lent_flags"
MARK = """            let span = function.site(point).span();
            let length = match statement {
                Statement::Drop(..) | Statement::Unpack(..) | Statement::Exit(_) | Statement::Return(_) => {
                    (span.len() as u64).min((1 << 28) - 1)
                }
                _ => 0,
            };
            let mark = (1 << 63) + (length << 32) + span.start() as u64;
            self.set(self.temporaries.count, Rvalue::Operand(Operand::Constant(mir::Ty::Usize, mark)));
"""


def marked(folder):
    """A copy of `lower` with the marks."""
    shutil.copytree("compiler/lower", folder)
    file = folder / "src/emitter.rt"
    text = file.read_text()
    if text.count(BEFORE) != 1:
        sys.exit("error: this Rattle's compiler/lower isn't the one that this changes")
    file.chmod(0o644)
    file.write_text(text.replace(BEFORE, MARK + BEFORE))
    return folder / "src/lib.rt"


def main():
    # Theirs too, since edits to `steps.py` would print the MIR of all programs again.
    script = """
        source bootstrap/steps.sh
        for crate in $(crates compiler/cli) $(crates library/std); do
            echo "$(name "$crate") $(root "$crate")" $(for dep in $(dependencies "$crate"); do name "$dep"; done)
        done"""
    listed = subprocess.run(["bash", "-euo", "pipefail", "-c", script], check=True, capture_output=True, text=True)
    roots = {"compiler_source": str(steps.STDLIB / "compiler_source.rt"), "table_listings": str(steps.STDLIB / "listings.rt"), "lower": str(marked(Path("/tmp/lower")))}
    crates = {}
    for line in listed.stdout.splitlines():
        crate, *rest = line.split()
        if crate in roots:
            rest = [roots[crate], *(it for it in rest if not it.endswith(".rt"))]
        crates[crate] = ",".join(rest)
    uses = "core,std,base,cli,codegen,driver,encoding,engine,files,limits,mir,mir_library,object,pool,resolve,syntax"
    crates["lines"] = f"/ours/lines/src/main.rt,{uses}"
    library = ",".join(steps.standard_library(Path("library")))
    words = [f"{name}={rest}" for name, rest in crates.items()]
    steps.rattle("build", steps.PROOFS / "lines", "--unproved", "-O3", "--crate-name", "lines", "--library-crates", library, *words)


if __name__ == "__main__":
    main()
