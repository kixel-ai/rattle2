#!/usr/bin/env python3
"""planted.py [NAME...]

Has the translator make each mistake of planted.txt, one at a time, and checks that the crates' tests see it. `mir2rs` has no
other proof that those tests would find a mistake in it.

One `mir2rs` has all of the mistakes, and MIR2RS_PLANTED picks one at run time. A crate whose Rust a mistake doesn't change
isn't tested with it. What was seen before with the same Rust and tests isn't tried again, as gate.py has it."""

import re
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import run
from gate import TARGETS, Passes
from run import CPUS, LANES, Failure, Translator, Workspace, sha

TABLE = Path(__file__).with_suffix(".txt")
VARIABLE = "MIR2RS_PLANTED"
FEATURE = "mir2rs/planted"
# Its own tests are built once, and make the mistakes at run time.
ITSELF = "mir2rs"


@dataclass(frozen=True)
class Row:
    name: str
    mistake: str
    crates: tuple
    test: str
    filters: tuple
    target: str
    message: str


def rows():
    found = []
    for line in TABLE.read_text().splitlines():
        if line.startswith("#"):
            continue
        name, mistake, crates, test, target, message = line.split(" | ")
        test, *filters = test.split()
        found.append(Row(name, mistake, tuple(crates.split()), test, tuple(filters), target, message))
    if len({it.name for it in found}) != len(found):
        raise Failure("two mistakes have the same name")
    return found


def says(output, message):
    """Whether a failure says this. A test that passed says nothing, or its name would do."""
    return message in re.sub(r"(?m)^test .* \.\.\. ok$", "", output)


def judge(row, outcomes):
    """What is wrong with a row, from the status and output of each crate's test, or nothing."""
    if all(status == 0 for status, _ in outcomes):
        return "no test saw it"
    failed = "\n".join(output for status, output in outcomes if status != 0)
    if run.is_out_of_room(failed):
        return f"the tests couldn't run:\n{failed[-4000:]}"
    if not says(failed, row.message):
        return f"the tests failed for another reason than '{row.message}':\n{failed[-4000:]}"
    return None


def generated(workspace, crate):
    """This crate and those below it, as far as `mir2rs` writes them."""
    return [it for it in workspace.closure(crate)[0] if workspace.is_generated(it)]


def try_group(workspace, folder, mistake, kind, group):
    """Builds the crates of these rows with their mistake, and gives what is wrong with each row. `group` has the crates
    that the mistake changes."""
    target = TARGETS[kind]
    environment = {VARIABLE: mistake} if mistake else {}
    crates = sorted({crate for _, changed in group for crate in changed})
    select = [word for test in sorted({row.test for row, _ in group}) for word in ("--test", test)]
    into = folder / f"{mistake or ITSELF}-{kind}"
    # Cargo takes the feature only for a crate that itself needs `mir2rs`.
    names = sorted({*crates, *(it for crate in crates for it in generated(workspace, crate))})
    built = run.build(workspace, target, into, names, select, ("--features", FEATURE), environment, keeps_going=True)

    def outcome(pair):
        row, crate = pair
        if program := built.tests.get(crate, {}).get(row.test):
            # With more threads, chance decides which of two crashes is the one that is reported.
            environment = {VARIABLE: row.mistake, "RUST_TEST_THREADS": "1"}
            return run.run_test(workspace, target, crate, program, row.filters, environment)
        # rustc refuses some of them. Only its own errors in the crate say that, and not a build that couldn't run.
        if crate in built.errors:
            return 101, built.errors[crate]
        return None

    for crate in crates:
        workspace.check_read(crate, built)
    pairs = [(row, crate) for row, changed in group for crate in changed]
    with ThreadPoolExecutor(LANES) as pool:
        outcomes = dict(zip(pairs, pool.map(outcome, pairs)))
    shutil.rmtree(into, ignore_errors=True)
    problems = {}
    for row, changed in group:
        found = [outcomes[row, crate] for crate in changed]
        problems[row] = f"its crates couldn't be built:\n{built.printed[-4000:]}" if None in found else judge(row, found)
    return problems


def main(names):
    table = rows()
    if unknown := set(names) - {it.name for it in table}:
        raise Failure(f"no mistake is called {sorted(unknown)}")
    table = [it for it in table if not names or it.name in names]
    folder = run.scratch()
    workspace, passes = Workspace(), Passes()
    program = Path(__file__).read_text()

    right, translator = Translator(workspace, folder), Translator(workspace, folder, ["planted"])
    crates = sorted({crate for row in table for crate in row.crates} - {ITSELF})
    written = {it: generated(workspace, it) for it in crates}
    pairs = sorted({(it, row.mistake) for row in table for crate in row.crates if crate != ITSELF for it in written[crate]})
    below = sorted({it for own in written.values() for it in own})
    with ThreadPoolExecutor(CPUS) as pool:
        shipped = dict(zip(below, pool.map(lambda it: right.digest(it, "speed"), below)))
        without = dict(zip(below, pool.map(lambda it: translator.digest(it, "speed"), below)))
        planted = dict(zip(pairs, pool.map(lambda it: translator.digest(it[0], "speed", it[1]), pairs)))
    if shipped != without:
        raise Failure("the `mir2rs` with mistakes to pick writes other Rust than ours before it makes one")

    problems, keys, groups, before = {}, {}, {}, []
    for row in table:
        if row.crates == (ITSELF,):
            changed = row.crates
            key = passes.key(workspace, ITSELF, {}, program, repr(row), *passes.of_target(row.target))
        else:
            # A crate over generated ones is changed when any of theirs is.
            wrong = {crate: shipped | {it: planted[it, row.mistake] for it in written[crate]} for crate in row.crates}
            changed = tuple(it for it in row.crates if wrong[it] != shipped)
            if not changed:
                problems[row] = "it changes the Rust of none of its crates, so it tests nothing"
                continue
            parts = [passes.key(workspace, it, wrong[it], program, *passes.of_target(row.target)) for it in changed]
            key = sha(repr(row), *parts)
        if passes.has(key):
            before.append(row)
            continue
        keys[row] = key
        mistake = "" if changed == (ITSELF,) else row.mistake
        groups.setdefault((mistake, row.target), []).append((row, changed))

    # The jobserver bounds what these compile at once, and this how much of the disk they take.
    with ThreadPoolExecutor(LANES) as pool:
        for found in pool.map(lambda it: try_group(workspace, folder, *it[0], it[1]), groups.items()):
            problems |= found
    is_unchanged = workspace.is_unchanged()
    for row in table:
        if row in before:
            print(f"{row.name}: seen before, as '{row.message}'")
        elif problem := problems[row]:
            print(f"{row.name}: {problem}")
        else:
            print(f"{row.name}: seen, as '{row.message}'")
            if is_unchanged:
                passes.record(keys[row], f"planted {row.name}")
    passes.forget()
    failed = [it.name for it in table if problems.get(it)]
    print(f"{len(table) - len(failed)} of {len(table)} mistakes are seen, {len(before)} of them before")
    if failed:
        print(f"not seen: {' '.join(failed)}")
    return not failed


if __name__ == "__main__":
    try:
        sys.exit(0 if main(sys.argv[1:]) else 1)
    except Failure as error:
        sys.exit(f"planted.py: {error}")
