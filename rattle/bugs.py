#!/usr/bin/env python3
"""bugs.py PROGRAM

Plants the bugs that `PROGRAM/bugs.py` lists in copies of the crates below it, and checks that

- Rattle refuses each of BUGS for its own reason, and nothing else. Each is in a function of its own, so one proof of a crate
  shows all of its bugs. It proves each of UNSEEN, of which no contract speaks.
- Rattle refuses each of ALONE too, with a text that it lists. They need no proof of their own to fail: most lose something
  linear, which is no goal but an error, so nothing after it is checked.
- Rattle's interpreter gives other answers than moq's own crates on what `moq.txt` recorded, or stops."""

import re
import runpy
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent
sys.path.insert(0, str(RATTLE))

import mutants  # noqa: E402

PROGRAM = sys.argv[1]
CRATES = subprocess.run([RATTLE / "snek.sh", "list", PROGRAM], capture_output=True, text=True, check=True).stdout.split()
LISTED = runpy.run_path(str(RATTLE / PROGRAM / "bugs.py"))
BUGS, UNSEEN, ALONE = LISTED["BUGS"], LISTED["UNSEEN"], LISTED.get("ALONE", [])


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


def prove(crate, bugs):
    """What Rattle prints of a crate with these bugs, or none if it proves it."""
    with mutants.scratch() as root:
        copy = plant(crate, bugs, root)
        below = [RATTLE / it for it in CRATES[: CRATES.index(crate)]]
        is_proved, printed = mutants.prove(root, *below, copy)
        return None if is_proved else printed


def refusals(crate):
    """Checks what Rattle refuses of a crate with all of its bugs."""
    printed = prove(crate, [it[:3] for it in BUGS[crate]])
    if printed is None:
        return [f"{crate} was proved with its bugs"]
    refused, failures, broken = {}, [], {}
    for part in re.split(r"^error: ", printed, flags=re.M):
        if name := re.match(r"`(\S+)` has goals", part):
            refused[name[1]] = re.findall(r"^ +goal (\S+?),", part, re.M)
        elif at := re.search(r"^ +--> /crates/\w+/(proofs/\w+\.antt):(\d+)", part, re.M):
            # The bugs don't change the lines of `proofs`, so this is the answer that no longer holds, or whose goal is gone.
            lines = (RATTLE / crate / at[1]).read_text().splitlines()[: int(at[2])]
            broken[next((it.split()[1] for it in reversed(lines) if it.lstrip().startswith("pub ")), at[1])] = at[1]
    goals = [bug[4] for bug in BUGS[crate]]
    for _, _, _, function, goal, _ in BUGS[crate]:
        # A goal that has a proof by hand isn't open. That proof doesn't check. If several bugs name a file, each has to
        # break an answer for its own function there.
        answers = [name for name, file in broken.items() if file == goal]
        breaks = answers if goals.count(goal) == 1 else [name for name in answers if name.startswith(f"{function}-")]
        if goal in refused.pop(function, []) or breaks or f"{function}-{goal}" in broken:
            print(f"{crate}: {function} is refused, for {goal}")
        else:
            failures.append(f"{function} wasn't refused for {goal}:\n{printed}")
    # `just prove` checks these without the bugs, so they fail for what they say of a function with one.
    expected = {it for bug in BUGS[crate] for it in (bug[4], f"{bug[3]}-{bug[4]}")}
    for it in sorted(it for it, file in broken.items() if expected.isdisjoint((it, file))):
        print(f"{crate}: {it} doesn't check either, with these bugs")
    return failures + [f"{function} of {crate} has no bug, but was refused for {goals}" for function, goals in refused.items()]


def recorded(target):
    """Inputs of a script, and what it has to give: what moq's own crates did, or if it is ours alone, the interpreter."""
    moq = RATTLE / PROGRAM / "moq.txt"
    lines = [line.split(" ") for line in moq.read_text().splitlines()] if moq.exists() else []
    if target in (columns := LISTED.get("COLUMNS", [])):
        return [(target, line[0], line[1 + columns.index(target)]) for line in lines]
    if any(name == target for name, _, _ in lines):
        return lines
    texts = [(RATTLE / PROGRAM / "mir" / name).read_text().splitlines() for name in ("cases.txt", f"{target}_cases.txt")]
    return [(target, hex, answer) for hex, answer in zip(*texts, strict=True)]


def interpret(crate, bugs, target):
    """How a program ends in Rattle's interpreter that gives 0 if the crates, with these bugs, have the recorded answers."""
    cases = [f"(&[{", ".join(map(str, bytes.fromhex(hex)))}], {answer})" for name, hex, answer in recorded(target) if name == target]
    cases = cases[: LISTED.get("CASES", {}).get(target)]
    assert cases
    with mutants.scratch() as root:
        copies = {it: plant(it, bugs if it == crate else [], root) for it in CRATES}
        main = copies[PROGRAM] / "src/main.rt"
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
        library = subprocess.run(["bash", "-euc", 'pins=$("$0" pins); eval "$pins"; echo "$STDLIB"', RATTLE / "snek.sh"], capture_output=True, text=True, check=True)
        sandbox = [RATTLE / "sandbox.sh", "--offline", "--ro-bind", library.stdout.strip(), "/stdlib", *folders]
        ran = subprocess.run([*sandbox, "python3", "-I", "/ours/interpret.py", *CRATES], capture_output=True, text=True)
        return ran.stdout.strip() or ran.stderr


def unseen(crate, file, old, new, _):
    """Checks that Rattle proves a crate with a bug of which no contract speaks."""
    if printed := prove(crate, [(file, old, new)]):
        return [f"{file} of {crate} was refused, so it belongs in BUGS:\n{printed}"]
    print(f"{crate}: {file} is proved with a bug that its contracts say nothing about")
    return []


def alone(crate, file, old, new, expected, _):
    """Checks what Rattle refuses of a crate with one bug."""
    printed = prove(crate, [(file, old, new)])
    if printed is None:
        return [f"{file} of {crate} was proved with {new or 'without ' + old}"]
    if expected not in printed:
        return [f"{file} of {crate} was refused, but not for {expected}:\n{printed}"]
    print(f"{crate}: {file} is refused, for {expected}")
    return []


def answers(crate, bugs, target):
    """What is wrong with what the interpreter gives."""
    ended = interpret(crate, bugs, target)
    what = f"{crate}/{bugs[0][0]}: {(bugs[0][2] or "without " + bugs[0][1].strip()).strip().splitlines()[0]}" if bugs else "no bug"
    if re.match(r"returned 0$" if not bugs else r"returned 1$|faulted: |aborted: |ran out of steps", ended):
        print(f"{target}, with {what}: {ended.splitlines()[0]}")
        return []
    return [f"the interpreter gives on {target}, with {what}: {ended}"]


def main():
    seen = [(crate, [it[:3]], it[5]) for crate, bugs in BUGS.items() for it in bugs if it[5]]
    seen += [(crate, [tuple(bug)], target) for crate, *bug, target in UNSEEN]
    seen += [(crate, [tuple(bug)], target) for crate, *bug, _, target in ALONE if target]
    runs = [(None, [], target) for target in sorted({it[2] for it in seen})] + seen
    changed = [*BUGS, *(it[0] for it in UNSEEN + ALONE)]
    mutants.prove_below([RATTLE / it for it in CRATES[: max(map(CRATES.index, changed))]])
    with ThreadPoolExecutor(mutants.JOBS) as prover, ThreadPoolExecutor(8) as pool:
        jobs = [prover.submit(refusals, crate) for crate in BUGS]
        jobs += [prover.submit(unseen, *it) for it in UNSEEN] + [prover.submit(alone, *it) for it in ALONE]
        jobs += [pool.submit(answers, *it) for it in runs]
    if failures := [failure for it in jobs for failure in it.result()]:
        sys.exit("\n".join(failures))


main()
