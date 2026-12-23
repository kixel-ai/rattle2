#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `fanout`. Rattle has to refuse each for its own reason, but for those that its
contracts can't see. The bugs that a run can show also have to break `race`, which passes without one."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "fanout"
HISTORY = RATTLE / "history"

# name: file, what to replace, by what, what Rattle has to say when it refuses it (nothing if it can't see it), and
# whether `race` has to notice.
BUGS = {
    # Changes an entry that readers may be looking at.
    "write_after_publish": (
        "writer.rt",
        "&entry);\n        self.kept",
        "&entry);\n        entry.stamp.time = self.time;\n        self.kept",
        ["entry.stamp.time = self.time"],
        False,
    ),
    # Goes round and puts the 33rd entry in the first slot.
    "wrap_around": (
        "writer.rt",
        """        if segment_is_full {
            self.grow();
        }
""",
        "",
        ["`writer-impl-Writer-publish` has goals"],
        True,
    ),
    # Lets positions start over after 2^64.
    "wrap_position": (
        "writer.rt",
        "group == u64::MAX || self.next > u64::MAX - 34",
        "group == u64::MAX",
        ["`writer-impl-Writer-refuse` has goals"],
        False,
    ),
    # Keeps one more than it may.
    "evict_late": (
        "writer.rt",
        "self.kept.len() == self.capacity",
        "self.kept.len() > self.capacity",
        ["`writer-impl-Writer-make_room` has goals"],
        False,
    ),
    # Evicts the newest entry instead of the oldest.
    "evict_newest": (
        "writer.rt",
        """self.capacity {
            self.kept.pop_front();""",
        """self.capacity {
            self.kept.pop_back();""",
        ["`writer-impl-Writer-make_room` has goals"],
        False,
    ),
    # Evicts whatever isn't too old.
    "evict_fresh": (
        "writer.rt",
        "now.saturating_sub(oldest.stamp.time) <= self.max_age",
        "now.saturating_sub(oldest.stamp.time) > self.max_age",
        ["proofs/Writing.antt", "the goal does not follow"],
        False,
    ),
    # Takes entries from a publisher that was replaced.
    "stale_route": (
        "writer.rt",
        "if route != self.route {",
        "if route > self.route {",
        ["`writer-impl-Writer-refuse` has goals"],
        True,
    ),
    # Goes back to a group that was published before.
    "repeated_group": (
        "writer.rt",
        "group < self.group",
        "group + 1 < self.group",
        ["`writer-impl-Writer-refuse` has goals"],
        False,
    ),
    # Hands the log over without telling the two publishers apart.
    "same_route": (
        "writer.rt",
        "        self.route += 1;\n",
        "",
        ["`writer-impl-Writer-switch` has goals"],
        True,
    ),
    # Lets the groups start over without a new route.
    "forgets_group": (
        "writer.rt",
        "        self.group = stamp.group + 1;\n",
        "        self.group = 0;\n",
        ["proofs/Writing.antt", "AllBelow"],
        False,
    ),
    # Doesn't say that an entry was evicted before it came to it.
    "silent_miss": (
        "reader.rt",
        """                    Slot::Evicted => {
                        self.cursor += 1;
                        self.missed += 1;""",
        """                    Slot::Evicted => {
                        self.cursor += 1;""",
        ["`reader-impl-Reader-next` has goals"],
        True,
    ),
    # Doesn't say so either of the segments that it skipped.
    "silent_lag": (
        "reader.rt",
        "            self.missed += base - self.cursor;\n",
        "",
        ["`reader-impl-Reader-advance` has goals"],
        True,
    ),
    # Trusts a slot to have the entry of its position in this log.
    "trusts_slot": (
        "reader.rt",
        "entry.stamp.seq == self.cursor && Arc::ptr_eq(&entry.name, &self.name)",
        "entry.stamp.seq == self.cursor",
        ["`reader-impl-Reader-next` has goals"],
        False,
    ),
    # Hands out an entry that is too old.
    "reads_expired": (
        "reader.rt",
        "now.saturating_sub(entry.stamp.time) <= self.max_age",
        "entry.stamp.time <= now",
        ["`reader-impl-Reader-next` has goals"],
        False,
    ),
    # Passes over a slot that the writer has yet to fill. Contracts see nothing in a slot.
    "skips_unfilled": (
        "reader.rt",
        """            if !self.home.is_closed() {
                return Next::Empty;""",
        """            if !self.home.is_closed() {
                if at < 32 {
                    self.cursor += 1;
                    self.missed += 1;
                }
                return Next::Empty;""",
        [],
        True,
    ),
    # Evicts what readers have yet to take when it closes. Contracts see nothing in a `Weak`.
    "drops_tail": (
        "writer.rt",
        "        self.home.keep(kept);\n",
        "        drop(kept);\n",
        [],
        True,
    ),
    # Lets go of the segments that readers still need after the close.
    "retires_tail": (
        "writer.rt",
        "        if !self.is_closed {\n            self.retire();\n        }\n",
        "        self.retire();\n",
        [],
        True,
    ),
    # Doesn't look again for what was published between its look and the close. Contracts see nothing in an atomic.
    "closes_early": (
        "reader.rt",
        "            if was_closed {\n",
        "            if self.home.is_closed() {\n",
        [],
        False,
    ),
}

# Far more than `race` takes, which is less than one. A bug may have it wait forever.
SECONDS = 10
RUNS = ["none", *(name for name, bug in BUGS.items() if bug[4])]


def plant(folder, bug):
    """Copies the crate into this folder, with the bug if there is one."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(OURS / part, folder / part)
    if bug:
        file, old, new = bug[:3]
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def main():
    """Plants all bugs, or only those with these names."""
    names = sys.argv[1:] or ["none", *BUGS]
    failures = []
    with tempfile.TemporaryDirectory() as root:
        for name, bug in [(it, BUGS.get(it)) for it in names]:
            # The folder gives the crate its name.
            crate = Path(root) / name / "fanout"
            plant(crate, bug)
            if bug:
                proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", HISTORY, crate], capture_output=True, text=True)
                printed = proved.stdout + proved.stderr
                if not bug[3]:
                    print(f"{name}: Rattle can't see it, and exits with {proved.returncode}")
                    if proved.returncode != 0:
                        failures.append(f"{name} was refused after all, so say so:\n{printed}")
                elif proved.returncode == 0:
                    failures.append(f"{name} was proved")
                elif not all(it in printed for it in bug[3]):
                    failures.append(f"{name} was refused for another reason:\n{printed}")
                else:
                    print(f"{name}: refused, with", *bug[3], sep="\n    ")
            if name in RUNS:
                # Without proofs, so that it can run.
                subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--unproved", HISTORY, crate, OURS / "race"], check=True)
                command = [RATTLE / "sandbox.sh", "--offline", "--proofs", "/proofs/race-unproved"]
                try:
                    status = subprocess.run(command, timeout=SECONDS).returncode
                except subprocess.TimeoutExpired:
                    status = "nothing, as it never ends"
                print(f"{name}: race exits with {status}")
                if (status == 0) != (name == "none"):
                    failures.append(f"race should have {'passed' if name == 'none' else 'failed'} with {name}")
    if failures:
        sys.exit("\n".join(failures))


main()
