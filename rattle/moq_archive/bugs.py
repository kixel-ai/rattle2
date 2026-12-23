#!/usr/bin/env python3
"""Plants bugs in a copy of `moq_archive`, and checks that Rattle refuses each for its own reason.

Rattle proves a function from the contracts of those that it calls, and not from their code. So bugs in different functions are
planted together, and each has to break a goal of its own function."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "moq_archive"
BELOW = ["kio", "paths", "kixel_net", "moq_coding", "rangemap"]

# name: the function, a file, what to replace, by what, and what Rattle has to say of it when it refuses it.
BUGS = {
    # ---- Two meanings for one key
    "a_dot_stands_for_itself": (
        "key-is_plain",
        "src/key.rt",
        "        || byte == b'-'\n",
        "        || byte == b'-'\n        || byte == b'.'\n",
        ["goal returns,"],
    ),
    "an_escape_for_a_letter": (
        "key-decode_segment",
        "src/key.rt",
        "if again.as_slice() == text { Some(name) }",
        "if again.len() <= text.len() { Some(name) }",
        ["goal returns-clause-sound,"],
    ),
    "an_id_of_any_length": (
        "key-parse_id",
        "src/key.rt",
        "if field.len() != 19 {",
        "if field.len() < 19 {",
        ["goal digits-init,"],
    ),
    "a_frame_for_a_group": (
        "key-parse_name",
        "src/key.rt",
        "Name::Object(Start::new(group, frame)?)",
        "Name::Object(Start::new(frame, group)?)",
        ["expected type `known.in_ok-frame.field-0 ≤ id_max`, but this has type `known.in_ok-group.field-0 ≤ id_max`"],
    ),
    # ---- Loads and lists without a bound
    "a_count_is_believed": (
        "table-count",
        "src/table.rt",
        "if count > (rest.len() / least) as u64 {",
        "if count > ID_MAX {",
        ["goal cast-result,"],
    ),
    "more_objects_than_entries": (
        "loader-impl-Loader-ask",
        "src/loader.rt",
        "if self.slots.len() >= self.entries {",
        "if self.slots.len() > self.entries {",
        ["few = grind (more, known.if-len-entries.is", "`length known.borrow-push.new` = `1`"],
    ),
    "a_read_past_the_budget": (
        "loader-impl-Loader-next",
        "src/loader.rt",
        "if slot.size > self.budget - self.used {",
        "if slot.size > self.budget {",
        ["goal overflow_add-used,"],
    ),
    "a_read_too_many": (
        "loader-impl-Loader-next",
        "src/loader.rt",
        "if self.loading <= self.turns as u64",
        "if self.loading <= self.turns as u64 + 1",
        [
            "expected type `known.args.self.old.loading ≤ known.args.self.old.turns`, but this has type `known.args.self.old.loading ≤ known.args.self.old.turns + 1`"
        ],
    ),
    "larger_than_it_was_listed": (
        "loader-impl-Loader-loaded",
        "src/loader.rt",
        "        if size > slot.size {\n",
        "        if size > self.budget {\n",
        ["goal overflow_add-used,"],
    ),
    "an_index_past_its_limit": (
        "index-impl-Index-add",
        "src/index.rt",
        "if self.objects.len() >= self.limit {",
        "if self.objects.len() > self.limit {",
        ["the goal fails, at `length known.borrow-push.new` = 1, `known.args.self.old.limit` = 0"],
    ),
    "an_object_past_the_ceiling": (
        "cut-cuts",
        "src/cut.rt",
        "filling.size > policy.ceiling - frame.size",
        "filling.size > policy.ceiling",
        ["goal returns,"],
    ),
    "a_third_object": (
        "cut-impl-Cutter-push",
        "src/cut.rt",
        "        if self.owed.is_some() {\n            return Err(Held::Wait);\n        }\n",
        "",
        ["goal returns-clause-writes,"],
    ),
    "frames_of_nothing_are_free": (
        "cut-impl-Arrival-new",
        "src/cut.rt",
        "size: payload.saturating_add(ROW)",
        "size: payload",
        ["goal invariant_of-", "goal returns-clause-charged,"],
    ),
    # ---- Writes out of order
    "the_broadcast_ends_before_its_track": (
        "writes-impl-Archive-write_broadcast_end",
        "src/writes.rt",
        "self.durable.stage.rank() != 3",
        "self.durable.stage.rank() < 2",
        ["goal returns-clause-order,"],
    ),
    "an_end_before_its_media": (
        "writes-impl-Archive-write_end",
        "src/writes.rt",
        "rank > 2 || end < self.durable.reached",
        "rank > 2",
        ["goal invariant_of-self,", "goal returns-clause-order,"],
    ),
    "media_after_the_end": (
        "writes-impl-Archive-write_media",
        "src/writes.rt",
        "rank > 2 || reached < self.durable.reached",
        "rank > 3 || reached < self.durable.reached",
        ["goal returns-clause-order,"],
    ),
    "a_listing_goes_back": (
        "writes-impl-Archive-list",
        "src/writes.rt",
        "if rank < self.listed.stage.rank()\n            || rank",
        "if rank",
        ["specs.UpTo self.old.listed seen"],
    ),
    "an_end_below_hidden_media": (
        "writes-impl-Archive-restart",
        "src/writes.rt",
        "if self.listed.reached != self.durable.reached {",
        "if self.listed.reached > self.durable.reached {",
        ["goal invariant_of-self,"],
    ),
    "an_end_before_the_broadcasts": (
        "writes-impl-Archive-refresh",
        "src/writes.rt",
        "if self.listed.stage.rank() == 4 {",
        "if self.listed.stage.rank() >= 3 {",
        ["goal invariant_of-self,"],
    ),
    # ---- Holes and listings
    "a_hole_says_what_nobody_said": (
        "index-impl-Skips-hole",
        "src/index.rt",
        "is_silent(lower) || is_silent(upper)",
        "is_silent(lower)",
        ["goal returns-clause-silent,"],
    ),
    "a_skip_reads_as_lost": (
        "index-impl-Skips-hole",
        "src/index.rt",
        "        take_runs(&mut lost, runs_of(upper));\n",
        "",
        ["goal returns-clause-honest,"],
    ),
    "a_new_object_reads_as_gone": (
        "index-impl-Index-reconcile",
        "src/index.rt",
        "                None => true,\n            };\n            if after",
        "                None => false,\n            };\n            if after",
        ["the goal fails, where it asks for `known.match-through.after ≡ leb (newer known.args.through)"],
    ),
    "a_stale_listing_brings_it_back": (
        "index-impl-Index-add",
        "src/index.rt",
        "if !known.is_before(&start) {",
        "if known.is(&start) {",
        ["goal returns-clause-new,"],
    ),
    "half_a_listing_shows_it_gone": (
        "index-impl-Index-prune",
        "src/index.rt",
        "if !exhausted || lists(listing, failed)",
        "if lists(listing, failed)",
        ["goal returns-clause-proof,"],
    ),
}
# The same bug in the specification too, so that a track called `.skips` has the folder of the skip records. `is_plain`
# keeps its contract then, but the lemma that no track's folder is `.skips` fails, at the byte of a dot.
COLLISION = [
    BUGS["a_dot_stands_for_itself"][1:4],
    ("specs/Keys.antt", "eqb b 45 ||", "eqb b 45 || eqb b 46 ||"),
]
COLLIDES = ["lemmas/Keys.antt", "the goal fails, where it asks for `⊥`, at `b` = `46`"]


def refused(root, name, edits):
    """What Rattle prints about the crate with these edits, or nothing if it proves it."""
    # The folder gives the crate its name.
    crate = Path(root) / name / "moq_archive"
    for part in ["src", "specs", "lemmas", "proofs"]:
        shutil.copytree(OURS / part, crate / part)
    # A library is enough: the program only adds what the tests run.
    (crate / "src/main.rt").unlink()
    for file, old, new in edits:
        text = (crate / file).read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        (crate / file).write_text(text.replace(old, new))
    command = [RATTLE / "snek.sh", "prove", "--raw", *(RATTLE / it for it in BELOW), crate]
    proved = subprocess.run(command, capture_output=True, text=True)
    return None if proved.returncode == 0 else proved.stdout + proved.stderr


def is_refused(printed, function, messages):
    """Whether one error says all of these. If it names a goal, it's this function's. If not, it shows a line of our proof."""
    whose = [f"`{function}` has goals"] if messages[0].startswith("goal ") else []
    return any(all(it in error for it in whose + messages) for error in printed.split("\nerror: "))


def main():
    failures = []
    batches = []
    for name, (function, *_) in BUGS.items():
        for batch in batches:
            if all(BUGS[it][0] != function for it in batch):
                batch.append(name)
                break
        else:
            batches.append([name])
    with tempfile.TemporaryDirectory() as root:
        if printed := refused(root, "none", []):
            failures.append(f"the crate without a bug was refused:\n{printed}")
        for at, batch in enumerate(batches):
            printed = refused(root, f"batch{at}", [BUGS[it][1:4] for it in batch]) or ""
            for name in batch:
                function, *_, messages = BUGS[name]
                if is_refused(printed, function, messages):
                    print(f"{name}: {function} is refused, with", *messages, sep="\n    ")
                else:
                    failures.append(f"{name} wasn't refused, or for another reason:\n{printed}")
        printed = refused(root, "collision", COLLISION) or ""
        if is_refused(printed, "", COLLIDES):
            print("a_track_called_skips: refused, with", *COLLIDES, sep="\n    ")
        else:
            failures.append(f"a_track_called_skips wasn't refused, or for another reason:\n{printed}")
    if failures:
        sys.exit("\n".join(failures))


main()
