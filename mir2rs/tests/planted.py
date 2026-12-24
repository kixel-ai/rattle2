#!/usr/bin/env python3
"""planted.py [NAME...]

Has the translator make each mistake of planted.txt, one at a time, and checks that the crates' tests see it. `mir2rs` has no
other proof that those tests would find a mistake in it.

One `mir2rs` has all of the mistakes, and MIR2RS_PLANTED picks one at run time. A crate whose Rust a mistake doesn't change
isn't tested with it. What was seen before with the same Rust and tests isn't tried again, as `snek test` has it. `snek` also
builds and runs the tests, and this judges what they say."""

import json
import re
import subprocess
import sys
from dataclasses import asdict, dataclass
from pathlib import Path

TABLE = Path(__file__).with_suffix(".txt")
SNEK = Path(__file__).resolve().parents[2] / "rattle/snek.sh"


class Failure(Exception):
    """Something that isn't the answer of a test, such as a build that couldn't run."""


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
    if not says(failed, row.message):
        return f"the tests failed for another reason than '{row.message}':\n{failed[-4000:]}"
    return None


def tried(table):
    """What `snek` says of these rows: which it saw before, and how the tests of the others ended."""
    asked = json.dumps({"script": Path(__file__).read_text(), "rows": [asdict(it) for it in table]})
    done = subprocess.run([SNEK, "test", "--mistakes"], input=asked, stdout=subprocess.PIPE, text=True)
    if done.returncode != 0:
        raise Failure("`snek test --mistakes` couldn't try them")
    answer = json.loads(done.stdout)
    if answer["rows"].keys() != {it.name for it in table}:
        raise Failure("`snek test --mistakes` answers for other mistakes")
    return answer["rows"], answer["is_unchanged"]


def problem_of(row, answer):
    """What is wrong with a row that wasn't seen before, or nothing."""
    if answer == "unchanged":
        return "it changes the Rust of none of its crates, so it tests nothing"
    if "unbuilt" in answer:
        return f"its crates couldn't be built:\n{answer['unbuilt'][-4000:]}"
    if "unrun" in answer:
        return f"the tests couldn't run:\n{answer['unrun'][-4000:]}"
    return judge(row, answer["tried"]["outcomes"])


def main(names):
    table = rows()
    if unknown := set(names) - {it.name for it in table}:
        raise Failure(f"no mistake is called {sorted(unknown)}")
    table = [it for it in table if not names or it.name in names]
    answers, is_unchanged = tried(table)
    before, foreign, failed = 0, 0, []
    for row in table:
        answer = answers[row.name]
        if "foreign" in answer:
            foreign += 1
            print(f"{row.name}: not tried here, as {answer['foreign']}")
        elif answer == "before":
            before += 1
            print(f"{row.name}: seen before, as '{row.message}'")
        elif problem := problem_of(row, answer):
            failed.append(row.name)
            print(f"{row.name}: {problem}")
        else:
            print(f"{row.name}: seen, as '{row.message}'")
            if is_unchanged and (path := answer["tried"]["pass"]):
                # Its name is the key, so whoever writes it writes the same.
                Path(path).parent.mkdir(parents=True, exist_ok=True)
                Path(path).write_text(f"planted {row.name}\n")
    print(f"{len(table) - len(failed) - foreign} of {len(table)} mistakes are seen, {before} of them before")
    if failed:
        print(f"not seen: {' '.join(failed)}")
    return not failed


if __name__ == "__main__":
    try:
        sys.exit(0 if main(sys.argv[1:]) else 1)
    except Failure as error:
        sys.exit(f"planted.py: {error}")
