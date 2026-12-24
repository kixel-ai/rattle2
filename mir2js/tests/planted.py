#!/usr/bin/env python3
"""planted.py [NAME...]

Has `mir2js` make each mistake below, one at a time, and checks that this test sees it in what the TypeScript gives.

One build has all of the mistakes, and MIR2RS_PLANTED picks one at run time. `plant!` has those in the translator, and
src/planted.rs those in the runtime."""

import json
import os
import re
import resource
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
OPERATORS = "each_operator_on_each_type"
MEMORY = "memory_and_control"
CARRIES = "results_of_two_parts"
UNALIGNED = "unaligned_integers"
WITHIN = "operators_within_ranges"
RANGES = "ranges_of_wide_integers"
# Seconds of CPU time for each program that a test starts, of which a right one takes about one. An endless loop ends there, and
# isn't what any mistake here is to be seen by.
MOST = 20
# Each mistake, the test of programs.rs that sees it, and one function that it gives a wrong result for.
MISTAKES = {
    # `<=` for `<`.
    "js-less": (OPERATORS, "lt_i8"),
    # A result that is off by one, or that wraps where it should stop.
    "js-strict": (OPERATORS, "add_strict_u8"),
    "js-saturating": (OPERATORS, "add_saturating_u8"),
    # A difference the other way around.
    "js-float": (OPERATORS, "sub_any_nan_maybe_nan_f32"),
    # A carry between limbs that is lost, and one into a sum.
    "js-carry": (OPERATORS, "add_wrapping_u64"),
    "js-carry-128": (OPERATORS, "add_wrapping_u128"),
    "js-carry-in": (CARRIES, "add_carry_u8"),
    # A jump that ends one level short, at a block. One to a loop would go on forever, and say nothing.
    "js-exit-depth": (MEMORY, "left"),
    # A field one slot too low.
    "js-field-slot": (MEMORY, "swept"),
    # A slice that forgets its offset.
    "js-slice-offset": (MEMORY, "moved"),
    # An array that is shared where MIR copies it.
    "js-shared-array": (MEMORY, "copied"),
    "js-enum-tag": (MEMORY, "chosen"),
    "js-copy-size": (MEMORY, "swept"),
    # A copy over itself in the wrong direction.
    "js-overlap": (MEMORY, "moved"),
    "js-endian": (UNALIGNED, "load_u16"),
    "js-store-word": (UNALIGNED, "store_u64"),
    # A plain number that is one too large to be one.
    "js-past-safe": (WITHIN, "add_strict_u64"),
    # Numbers that are taken for plain ones and aren't: the length of a slice whose elements take no room, a sum of any two,
    # one that grows in a loop, what a second caller gives, and what the other side of a test leaves.
    "js-length-of-nothing": (RANGES, "units"),
    "js-sum-of-any": (RANGES, "both"),
    "js-one-round": (RANGES, "tripled"),
    "js-first-caller": (RANGES, "called"),
    "js-other-branch": (RANGES, "capped"),
}


def build():
    command = ["cargo", "test", "-p", "mir2js", "--features", "planted", "--test", "programs", "--no-run", "--message-format=json"]
    lines = subprocess.run(command, cwd=REPO, check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()
    found = [json.loads(it).get("executable") for it in lines if it.startswith("{")]
    [program] = [it for it in found if it]
    return program


def run(program, test, mistake):
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(REPO / "mir2js")}
    environment.pop("MIR2RS_PLANTED", None)
    if mistake:
        environment["MIR2RS_PLANTED"] = mistake
    limit = lambda: resource.setrlimit(resource.RLIMIT_CPU, (MOST, MOST))
    command = [program, "--exact", test]
    done = subprocess.run(command, cwd=REPO / "mir2js", env=environment, capture_output=True, text=True, preexec_fn=limit)
    output = done.stdout + done.stderr
    if "running 1 test" not in output:
        sys.exit(f"planted.py: there is no test {test}")
    return done.returncode, output


def problem(program, mistake):
    test, function = MISTAKES[mistake]
    status, output = run(program, test, mistake)
    if status == 0:
        return "no test saw it"
    # compare.mjs starts a line with the name of each function that gave something else.
    if not re.search(rf"(?m)^{function}\S* .*: ", output) or " are wrong" not in output:
        return f"the test failed for another reason than `{function}`:\n{output[-3000:]}"
    return None


def main(names):
    if unknown := set(names) - set(MISTAKES):
        sys.exit(f"planted.py: no mistake is called {sorted(unknown)}")
    program = build()
    with ThreadPoolExecutor(4) as pool:
        tests = sorted({test for test, _ in MISTAKES.values()})
        for test, (status, output) in zip(tests, pool.map(lambda it: run(program, it, None), tests)):
            if status != 0:
                sys.exit(f"planted.py: {test} fails without a mistake:\n{output[-3000:]}")
        picked = names or list(MISTAKES)
        problems = list(pool.map(lambda it: problem(program, it), picked))
    for name, it in zip(picked, problems):
        print(f"{name}: {it or 'seen by ' + MISTAKES[name][0]}")
    print(f"{problems.count(None)} of {len(picked)} mistakes are seen")
    return problems.count(None) == len(picked)


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1:]) else 1)
