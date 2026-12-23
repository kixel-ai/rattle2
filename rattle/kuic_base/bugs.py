#!/usr/bin/env python3
"""Plants bugs in copies of `kuic_base`, and checks that Rattle refuses each for its own reason, and nothing else.

The bugs of a round are each in a function of its own, so one proof shows all of them: a caller only sees contracts."""

import re
import subprocess
import sys
import tempfile
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "kuic_base"

# A file, what to replace, by what, and the goals that Rattle can't prove then.
ROUNDS = [
    [],
    [
        # The first number that has no varint.
        ("varint.rt", "if x < LIMIT { Ok", "if x <= LIMIT { Ok", ["varint-impl-VarInt-from_u64-"]),
        # Two bytes, for a number that needs four.
        ("varint.rt", "} else if x < 1 << 14 {\n            2", "} else if x <= 1 << 14 {\n            2",
         ["varint-impl-VarInt-size-"]),
        # The same, as it is written. The tag's bits then change.
        ("varint.rt", "} else if x < 1 << 14 {\n            out", "} else if x <= 1 << 14 {\n            out",
         ["varint-impl-Codec-for-VarInt-encode-"]),
        # Two bytes the wrong way around.
        ("varint.rt", "((high * 0x100 + a as u64) * 0x100 + b as u64) * 0x100 + c as u64\n        } else",
         "((high * 0x100 + a as u64) * 0x100 + c as u64) * 0x100 + b as u64\n        } else",
         ["varint-impl-Codec-for-VarInt-decode-"]),
        # Loses how far a range that it joins went.
        ("array_range_set.rt", "end.max(last_end))", "end)", ["array_range_set-insert-"]),
        # Says that it took numbers out, if a range only touches them.
        ("array_range_set.rt", "starting_before(&all[low..], end, false)", "starting_before(&all[low..], end, true)",
         ["array_range_set-remove-"]),
        # A range that ends after the last `u64`.
        ("array_range_set.rt", "        if x == u64::MAX {\n            return false;\n        }\n", "",
         ["array_range_set-impl-ArrayRangeSet-insert_one-"]),
        # Never ends.
        ("array_range_set.rt", "if end < at || with && end == at {\n            low = middle + 1;",
         "if end < at || with && end == at {\n            low = middle;", ["array_range_set-ending_before-"]),
        # Forgets ranges that are after the cut.
        ("store.rt", "ranges.truncate(ranges.len() - (end - start));", "ranges.truncate(start);",
         ["store-impl-Store-cut-"]),
        # Two ranges that touch.
        ("range_set.rt", "if start <= *last && *first <= end {", "if start < *last && *first <= end {",
         ["range_set-impl-RangeSet-insert-"]),
        # Says that a range is new which the set has.
        ("range_set.rt", "&& run.0 >= end - 1 {", "&& run.0 > end - 1 {", ["range_set-insert-"]),
        # Takes out the number after these too.
        ("range_set.rt", "    runs.remove(start, end - 1);", "    runs.remove(start, end);", ["range_set-remove-"]),
        # Loses all but the last number.
        ("range_set.rt", "Some(start..last + 1)", "Some(last..last + 1)", ["range_set-impl-RangeSet-pop_min-"]),
        # Has a range that only touches these numbers.
        ("range_set.rt", "Overlapping::Many { runs: runs.overlapping(start, end - 1) }",
         "Overlapping::Many { runs: runs.overlapping(start, end) }", ["range_set-impl-RangeSet-overlapping-"]),
    ],
    [
        # Leaves a range alone that ends where these numbers start, so two ranges touch.
        ("array_range_set.rt", "let low = ending_before(all, start, false);", "let low = ending_before(all, start, true);",
         ["array_range_set-insert-"]),
        # Loses the part before the cut, if there is one after it too.
        ("array_range_set.rt", "        high = place(ranges, at, high, (first, start));\n        at += 1;",
         "        high = place(ranges, at, high, (first, start));", ["array_range_set-remove-"]),
        # Only looks at the first of those that overlap.
        ("range_set.rt", "    if runs.overlapping(start, end - 1).next().is_none() {",
         "    if runs.get(start).is_none() {", ["range_set-remove-"]),
        # The part after a cut, for the one before it.
        ("range_set.rt", "two((first, start), (end, last))", "two((first, end), (end, last))",
         ["range_set-impl-RangeSet-remove-"]),
        # Reads the first byte of the longest form as that of a shorter one.
        ("varint.rt", "} else if first < 0xc0 {", "} else if first <= 0xc0 {", ["varint-impl-Codec-for-VarInt-decode-"]),
        # Writes the wrong tag.
        ("varint.rt", "0x8000_0000 + x as u32", "0x4000_0000 + x as u32", ["varint-impl-Codec-for-VarInt-encode-"]),
        # Takes bytes though there are too few.
        ("coding.rt", "        self.rest = rest;\n        Ok(*bytes)", "        Ok(*bytes)",
         ["coding-impl-Reader-a-array-"]),
    ],
]


def declaration(path, line):
    """The proof that is at this line."""
    for text in reversed((OURS / path).read_text().splitlines()[:line]):
        if found := re.match(r"pub (\S+) ", text):
            return found[1]
    return f"{path}:{line}"


def refused(bugs):
    """Which goals Rattle can't prove of the crate with these bugs, and what it prints."""
    with tempfile.TemporaryDirectory() as root:
        # The folder gives the crate its name. A library is enough: the program only adds what the tests run.
        crate = Path(root) / "kuic_base"
        for part in ["src", "specs", "lemmas", "proofs"]:
            copytree(OURS / part, crate / part)
        (crate / "src/main.rt").unlink()
        for file, old, new, _ in bugs:
            source = crate / "src" / file
            text = source.read_text()
            if text.count(old) != 1:
                sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
            source.write_text(text.replace(old, new))
        proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", RATTLE / "rangemap", crate], capture_output=True, text=True)
    printed = proved.stdout + proved.stderr
    goals = []
    for part in re.split(r"^error: ", printed, flags=re.M)[1:]:
        if name := re.match(r"`(\S+)` has goals", part):
            goals += [f"{name[1]}-{goal}" for goal in re.findall(r"^ +goal (\S+?),", part, re.M)]
        elif place := re.search(r"--> /crates/kuic_base/(proofs/\w+\.antt):(\d+)", part):
            goals.append(declaration(place[1], int(place[2])))
    if (proved.returncode != 0) != bool(goals):
        sys.exit(f"Rattle stopped for another reason:\n{printed}")
    return goals, printed


def main():
    failures = []
    for bugs in ROUNDS:
        goals, printed = refused(bugs)
        for file, old, new, expected in bugs:
            found = [goal for goal in goals if any(goal.startswith(it) for it in expected)]
            if found:
                print(f"{file}: {new.strip().partition(chr(10))[0] or 'nothing for ' + repr(old.strip().partition(chr(10))[0])}\n    refused, for {', '.join(found)}")
            else:
                failures.append(f"{file} was proved with {new}\n{printed}")
            goals = [goal for goal in goals if goal not in found]
        if goals:
            failures.append(f"these have no bug, but were refused: {goals}\n{printed}")
    if failures:
        sys.exit("\n".join(failures))


main()
