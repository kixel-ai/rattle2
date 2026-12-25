#!/usr/bin/env python3
"""planted.py [NAME...]

Has `mir2js` make each mistake below, one at a time, and checks that this test sees it in what the TypeScript gives.

One build of each test has all of the mistakes, and MIR2RS_PLANTED picks one at run time. `plant!` has those in the translator,
and src/planted.rs those in the runtime."""

import json
import os
import re
import resource
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
# Of programs.rs, which name the function that gave something else.
OPERATORS = "programs::each_operator_on_each_type"
MEMORY = "programs::memory_and_control"
CARRIES = "programs::results_of_two_parts"
UNALIGNED = "programs::unaligned_integers"
LANES = "programs::lanes_of_vectors"
WITHIN = "programs::operators_within_ranges"
RANGES = "programs::ranges_of_wide_integers"
# Of refuse.rs, which say what should have been refused.
REFUSED = "refuse::constructs_without_a_rule"
# Of library.rs, which name the check of packages.ts that failed, or say what they wanted.
PACKAGES = "library::between_packages"
ELSEWHERE = "library::a_function_with_a_caller_elsewhere"
ANOTHER = "library::another_library_is_refused"
ANYTHING = "library::a_vec_of_anything"
# Of crates.rs, which says for which call the first answer was another one.
MAPS = "crates::interpreted::collections"
# Seconds of CPU time for each program that a test starts, of which a right one takes about one. An endless loop ends there, and
# isn't what any mistake here is to be seen by.
MOST = 20
# Each mistake, the test that sees it, and what that says of it.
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
    # An address in a block that is taken for null, and the later of two runs of bytes for the first.
    "js-null": (MEMORY, "placed"),
    "js-order-of-bytes": (MEMORY, "ordered_bytes"),
    # Whether two pointers to other types are the same, which nothing here knows.
    "js-any-address": (REFUSED, "Ok(()), not a comparison of pointers to two types"),
    # Two functions as one that call others.
    "js-fold": (MEMORY, "alike"),
    # A lane too few, and a mask with the last lane first.
    "js-lane": (LANES, "lane_add_wrapping_u8"),
    "js-order-of-lanes": (LANES, "mask_eq_u8"),
    # A map whose node splits its children one early, and so its keys one late, one that gives a node's entries from the end, two
    # values under one key, a key on the wrong side of its neighbor, and entries that move over each other as one goes between.
    "js-split": (MAPS, "Numbers::fill"),
    "js-order": (MAPS, "Numbers::forth"),
    "js-shared-key": (MAPS, "Numbers::find"),
    "js-place": (MAPS, "Numbers::forth"),
    "js-shift": (MAPS, "Numbers::forth"),
    # An `Arc` that counts an owner too few, and one that finds itself the only owner of a shared value.
    "js-count": (MAPS, "owners"),
    "js-exchange": (MAPS, "owners"),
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
    # Any number beside a length in memory for another length.
    "js-length-of-a-field": (RANGES, "beside"),
    # A function of the library that is only right for what the library itself calls it with, and one that makes memory of another
    # type than this caller's.
    "js-own-callers": (ELSEWHERE, '"call":"most"'),
    "js-other-memory": (PACKAGES, "a Vec goes from one package into the other"),
    # Two programs, or two packages, that aren't of the same library.
    "js-join": (ANOTHER, "the two aren't one program"),
    "js-same-hash": (ANOTHER, "a package loads with another library"),
    # A `Vec` that no package has the functions of, and two crates' structs that have one name, in the type of a `Vec` and in the
    # names of its functions.
    "js-any-vec": (ANYTHING, "Property 'Vec_One_push' does not exist"),
    "js-same-type": (ANYTHING, "error TS2578: Unused '@ts-expect-error' directive"),
    "js-same-name": (ANYTHING, "two exports have the name Vec_One_append"),
    # A function that changes a `Vec` through a reference that may not.
    "js-any-reference": (PACKAGES, "error TS2578: Unused '@ts-expect-error' directive"),
    # The length and the capacity of a `Vec` the other way around.
    "js-shell-order": (PACKAGES, "a Vec goes from one package into the other"),
    # A value that its last owner still has, and one that JavaScript shares where it asked for a copy.
    "js-taken-twice": (PACKAGES, "a value that a function took"),
    "js-view-for-copy": (PACKAGES, "arrays"),
    # Values of JavaScript's that Rattle has none for.
    "js-any-text": (PACKAGES, "text"),
    "js-nan": (PACKAGES, "no float is a NaN"),
    "js-any-bigint": (PACKAGES, "wide integers"),
}


def build(files):
    """The program of each of these files of tests."""
    command = ["cargo", "test", "-p", "mir2js", "--features", "planted", "--no-run", "--message-format=json"]
    command += [it for file in files for it in ("--test", file)]
    lines = subprocess.run(command, cwd=REPO, check=True, stdout=subprocess.PIPE, text=True).stdout.splitlines()
    found = [json.loads(it) for it in lines if it.startswith("{")]
    programs = {it["target"]["name"]: it["executable"] for it in found if it.get("executable")}
    if set(programs) != set(files):
        sys.exit(f"planted.py: Cargo made the programs {sorted(programs)}")
    return programs


def run(programs, test, mistake):
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(REPO / "mir2js")}
    environment.pop("MIR2RS_PLANTED", None)
    if mistake:
        environment["MIR2RS_PLANTED"] = mistake
    limit = lambda: resource.setrlimit(resource.RLIMIT_CPU, (MOST, MOST))
    file, name = test.split("::", 1)
    command = [programs[file], "--exact", name]
    done = subprocess.run(command, cwd=REPO / "mir2js", env=environment, capture_output=True, text=True, preexec_fn=limit)
    output = done.stdout + done.stderr
    if "running 1 test" not in output:
        sys.exit(f"planted.py: there is no test {test}")
    return done.returncode, output


def is_seen(test, output, what):
    if test.startswith("programs::"):
        # compare.mjs starts a line with the name of each function that gave something else.
        return re.search(rf"(?m)^{what}\S* .*: ", output) and " are wrong" in output
    if test == PACKAGES and not what.startswith("error TS"):
        return "these are wrong:\n" in output and re.search(rf"(?m)^{re.escape(what)}: ", output)
    return what in output


def problem(programs, mistake):
    test, what = MISTAKES[mistake]
    status, output = run(programs, test, mistake)
    if status == 0:
        return "no test saw it"
    if not is_seen(test, output, what):
        return f"the test failed for another reason than `{what}`:\n{output[-3000:]}"
    return None


def main(names):
    if unknown := set(names) - set(MISTAKES):
        sys.exit(f"planted.py: no mistake is called {sorted(unknown)}")
    picked = names or list(MISTAKES)
    tests = sorted({MISTAKES[it][0] for it in picked})
    programs = build(sorted({it.split("::")[0] for it in tests}))
    with ThreadPoolExecutor(4) as pool:
        for test, (status, output) in zip(tests, pool.map(lambda it: run(programs, it, None), tests)):
            if status != 0:
                sys.exit(f"planted.py: {test} fails without a mistake:\n{output[-3000:]}")
        problems = list(pool.map(lambda it: problem(programs, it), picked))
    for name, it in zip(picked, problems):
        print(f"{name}: {it or 'seen by ' + MISTAKES[name][0]}")
    print(f"{problems.count(None)} of {len(picked)} mistakes are seen")
    return problems.count(None) == len(picked)


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1:]) else 1)
