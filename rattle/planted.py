"""What the `bugs.py` of a program with recorded answers shares. It plants bugs in copies of the program's crates, and checks that

- Rattle refuses each of `bugs` for its own reason, and nothing else. Each is in a function of its own, so one proof of a
  crate shows all of its bugs.
- Rattle's interpreter gives other answers than moq's own crates on what `moq.txt` recorded, or stops. That also sees a
  mistake that the contracts say nothing about, which Rattle proves: those in `unseen`."""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent


class Program:
    """A program in the last of `crates`.

    `bugs` has for each crate a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove,
    and the goal), and whose recorded inputs show it, if any do. `unseen` has a crate, a file, what to replace, by what, and
    whose inputs show it."""

    def __init__(self, crates, bugs, unseen):
        self.crates, self.bugs, self.unseen = crates, bugs, unseen
        self.folder = RATTLE / crates[-1]

    def prove(self, crate, bugs):
        """What Rattle prints of a crate with these bugs, or none if it proves it."""
        with tempfile.TemporaryDirectory() as root:
            copy = plant(crate, bugs, root)
            below = [RATTLE / it for it in self.crates[: self.crates.index(crate)]]
            proved = subprocess.run([RATTLE / "prove.sh", *below, copy], capture_output=True, text=True)
            return None if proved.returncode == 0 else proved.stdout + proved.stderr

    def refusals(self, crate):
        """Checks what Rattle refuses of a crate with all of its bugs."""
        printed = self.prove(crate, [it[:3] for it in self.bugs[crate]])
        if printed is None:
            return [f"{crate} was proved with its bugs"]
        refused, failures = set(), []
        for part in re.split(r"^error: ", printed, flags=re.M):
            if name := re.match(r"`(\S+)` has goals", part):
                refused |= {f"{name[1]}-{goal}" for goal in re.findall(r"^ +goal (\S+?),", part, re.M)}
            # An answer by hand that no longer holds, or whose goal is gone. The bugs don't change the lines of `proofs`.
            elif place := re.search(r"^ +--> /crates/\w+/(proofs/\S+):(\d+):", part, re.M):
                lines = (RATTLE / crate / place[1]).read_text().splitlines()[: int(place[2])]
                refused.add([it.split()[1] for it in lines if it.startswith("pub ")][-1])
        for _, _, _, function, goal, _ in self.bugs[crate]:
            if f"{function}-{goal}" in refused:
                print(f"{crate}: {function} is refused, for {goal}")
            else:
                failures.append(f"{function} wasn't refused for {goal}, but there is {refused}:\n{printed}")
            refused = {it for it in refused if not it.startswith(function + "-")}
        return failures + [f"{it} of {crate} has no bug, but was refused" for it in refused]

    def interpret(self, crate, bugs, target):
        """How a program ends in Rattle's interpreter that gives 0 if the crates, with these bugs, have the recorded answers."""
        recorded = [line.split() for line in (self.folder / "moq.txt").read_text().splitlines()]
        cases = [f"(&[{", ".join(map(str, bytes.fromhex(hex)))}], {answer})" for name, hex, answer in recorded if name == target]
        assert cases
        with tempfile.TemporaryDirectory() as root:
            copies = {it: plant(it, bugs if it == crate else [], root) for it in self.crates}
            main = copies[self.crates[-1]] / "src/main.rt"
            text = main.read_text()
            start = text.index("fn main() -> u8 {")
            main.write_text(f"""{text[:start]}
const CASES: [(&[u8], u64); {len(cases)}] = [{", ".join(cases)}];

fn main() -> u8 {{
    for (bytes, answer) in CASES.iter() {{
        if {target}_cases(bytes) != *answer {{
            return 1;
        }}
    }}
    0
}}
""")
            folders = [word for name, copy in copies.items() for word in ("--ro-bind", copy, f"/crates/{name}")]
            library = subprocess.run(["bash", "-euc", 'source "$0"; echo "$STDLIB"', RATTLE / "pin.sh"], capture_output=True, text=True, check=True)
            sandbox = [RATTLE / "sandbox.sh", "--offline", "--ro-bind", library.stdout.strip(), "/stdlib", *folders]
            ran = subprocess.run([*sandbox, "python3", "-I", "/ours/interpret.py", *self.crates], capture_output=True, text=True)
            return ran.stdout.strip() or ran.stderr

    def proofs(self):
        """What is wrong with what Rattle proves, which it does one at a time."""
        failures = [it for crate in self.bugs for it in self.refusals(crate)]
        for crate, file, old, new, _ in self.unseen:
            if printed := self.prove(crate, [(file, old, new)]):
                failures.append(f"{file} of {crate} was refused, so it belongs in `bugs`:\n{printed}")
            else:
                print(f"{crate}: {file} is proved with a bug that its contracts say nothing about")
        return failures

    def answers(self, crate, bugs, target):
        """What is wrong with what the interpreter gives."""
        ended = self.interpret(crate, bugs, target)
        what = f"{crate}/{bugs[0][0]}: {(bugs[0][2] or "without " + bugs[0][1].strip()).strip().splitlines()[0]}" if bugs else "no bug"
        if re.match(r"returned 0$" if not bugs else r"returned 1$|faulted: |ran out of steps", ended):
            print(f"{target}, with {what}: {ended.splitlines()[0]}")
            return []
        return [f"the interpreter gives on {target}, with {what}: {ended}"]

    def check(self):
        seen = [(crate, [it[:3]], it[5]) for crate, bugs in self.bugs.items() for it in bugs if it[5]]
        seen += [(crate, [tuple(bug)], target) for crate, *bug, target in self.unseen]
        runs = [(None, [], target) for target in sorted({it[2] for it in seen})] + seen
        with ThreadPoolExecutor(8) as pool:
            jobs = [pool.submit(self.proofs), *(pool.submit(self.answers, *it) for it in runs)]
        if failures := [failure for it in jobs for failure in it.result()]:
            sys.exit("\n".join(failures))


def plant(crate, bugs, root):
    """A copy of the crate with these bugs."""
    copy = Path(root) / crate
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (RATTLE / crate / part).exists():
            copytree(RATTLE / crate / part, copy / part)
    for file, old, new in bugs:
        source = copy / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    return copy
