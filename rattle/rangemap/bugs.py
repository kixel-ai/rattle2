#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `rangemap`, and checks that Rattle refuses each for its own reason."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "rangemap"

# name: file, what to replace, by what, and what Rattle has to say when it refuses it.
BUGS = {
    # ---- Coalescing
    "joins_different_values": (
        "runs.rt",
        "run.1 != *value {\n        return first",
        "run.1 == *value {\n        return first",
        ["`runs-join_before` has goals", "goal returns-then-"],
    ),
    "leaves_the_run_before_key_1": (
        "runs.rt",
        "if first == 0 {",
        "if first <= 1 {",
        ["`runs-join_before` has goals", "-clause-joins,"],
    ),
    "leaves_the_run_at_the_last_key": (
        "runs.rt",
        "if last == u64::MAX {",
        "if last >= u64::MAX - 1 {",
        ["`runs-join_after` has goals", "-clause-joins,"],
    ),
    "joins_over_a_gap": (
        "runs.rt",
        "map.get(&(last + 1))",
        "map.get(&(last / 2 + last / 2 + 1))",
        ["`runs-join_after` has goals", "the goal fails, where it asks for `Has known.args.map.old (known.args.last + 1)"],
    ),
    # ---- Boundaries
    "loses_a_short_part_above": (
        "runs.rt",
        "if end > last {",
        "if end / 2 > last / 2 {",
        ["expected type `known.args.last < known.in-Some.field-0.0`, but this has type `known.args.last / 2"],
    ),
    "keeps_the_last_key": (
        "runs.rt",
        "map.insert(last + 1, (end,",
        "map.insert(last, (end,",
        ["let put : new ≡ altered (nat_cmp (last + 1))"],
    ),
    "keeps_the_first_key": (
        "runs.rt",
        "map.insert(start, (first - 1, value))",
        "map.insert(start, (first, value))",
        ["differ only where one has `known.args.first - 1` (expected) and the other has `known.args.first` (found)"],
    ),
    "cuts_one_run_only": (
        "runs.rt",
        "        if start == first {\n            return;",
        "        if start >= first {\n            return;",
        ["the goal fails, where it asks for `at known.args.map.new key ≡ cond (within"],
    ),
    "overflows_at_the_last_key": (
        "runs.rt",
        "    if last == u64::MAX {\n        return last;\n    }\n",
        "",
        ["`runs-join_after` has goals", "goal overflow_add-run,"],
    ),
    "get_misses_the_last_key": (
        "runs.rt",
        "if run.0 < key { None }",
        "if run.0 <= key { None }",
        ["the goal fails, where it asks for `within first run.0 known.args.key ≡ false`"],
    ),
    "overlapping_misses_the_run_before": (
        "runs.rt",
        "if run.0 >= first => *start",
        "if run.0 > first => *start",
        ["expected type `known.args.first ≤ way.in-Some.field-0.1.now.0`, but this has type `known.args.first <"],
    ),
    "half_open_end_is_closed": (
        "shape.rt",
        "first..last + 1",
        "first..last",
        ["`shape-impl-Shape-for-Range-u64-from_closed` has goals", "goal returns,"],
    ),
    "gap_takes_the_next_key": (
        "iter.rt",
        "R::from_closed(next, *first - 1)",
        "R::from_closed(next, *first)",
        ["`iter-impl-Iterator-for-Gaps-a-R-V-next` has goals", "goal returns-then-next-first,"],
    ),
    "gap_takes_the_key_before": (
        "iter.rt",
        "Some((run.0 + 1, last))",
        "Some((run.0, last))",
        ["`iter-impl-Iterator-for-Gaps-a-R-V-next` has goals", "goal runs-preserved,"],
    ),
    "misses_the_last_gap": (
        "iter.rt",
        "return Some(R::from_closed(next, last));",
        "return None;",
        ["`iter-impl-Iterator-for-Gaps-a-R-V-next` has goals", "goal returns-else-next,"],
    ),
    # ---- One-sided ranges
    "before_mut_gives_the_key_itself": (
        "one_sided.rt",
        "map.range_mut((Unbounded, Excluded(key))).next_back()",
        "map.range_mut((Unbounded, Included(key))).next_back()",
        ["differ only where one has `Less` (expected) and the other has `Greater` (found)"],
    ),
}


def refused(root, name):
    """What Rattle prints about the crate with this bug, or with none, or nothing if it proves it."""
    # The folder gives the crate its name.
    crate = Path(root) / name / "rangemap"
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(OURS / part, crate / part)
    # A library is enough: the program only adds what the tests run.
    (crate / "src/main.rt").unlink()
    if name in BUGS:
        file, old, new, _ = BUGS[name]
        source = crate / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", crate], capture_output=True, text=True)
    return None if proved.returncode == 0 else proved.stdout + proved.stderr


def main():
    failures = []
    with tempfile.TemporaryDirectory() as root:
        if printed := refused(root, "none"):
            failures.append(f"the crate without a bug was refused:\n{printed}")
        for name, bug in BUGS.items():
            printed = refused(root, name)
            if printed is None:
                failures.append(f"{name} was proved")
            elif not all(it in printed for it in bug[3]):
                failures.append(f"{name} was refused for another reason:\n{printed}")
            else:
                print(f"{name}: refused, with", *bug[3], sep="\n    ")
    if failures:
        sys.exit("\n".join(failures))


main()
