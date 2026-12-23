#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `hls`, and checks that Rattle refuses each for its own reason. `players` passes
without a bug, and has to hang with moq-hls's own one."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
OURS = RATTLE / "hls"

# In moq-hls, a rendition has a `kio::Producer<Feed>`. Dropping one locks the feed.
RELOCK = [
    (
        "rendition.rt",
        """#[derive(Drop)]
struct Handle {
    fanout: Arc<Fanout>,
}
""",
        """struct Handle {
    fanout: Arc<Fanout>,
}

impl Drop for Handle {
    fn drop(&mut self)
        total_if { 5 < this-call.lock_limit }
    {
        let feed = self.fanout.feed.lock();
        feed.unlock();
    }
}
""",
    ),
]
# Every contract on the way owns up to it.
OWNED_UP = [
    (
        "rendition.rt",
        """    fn drop(&mut self)
        total_if { 4 < this-call.lock_limit }
    {
        self.target""",
        """    fn drop(&mut self)
        total_if { 5 < this-call.lock_limit }
    {
        self.target""",
    ),
    ("export.rt", "total_if { 4 < this-call.lock_limit };\n}\n\n/// Numbers", "total_if { 5 < this-call.lock_limit };\n}\n\n/// Numbers"),
    ("export.rt", "total_if { 4 < this-call.lock_limit };\n}\n\nimpl Cursor", "total_if { 5 < this-call.lock_limit };\n}\n\nimpl Cursor"),
]

# name: each file, what to replace and by what; what Rattle has to say when it refuses it; and whether `players` hangs.
BUGS = {
    # ANT-2026-YR9JSMBK: `register` lets go of the last `Arc<Rendition>` under the feed's lock, and that locks it again.
    "drop_relocks_feed": (
        RELOCK + OWNED_UP,
        ["`fanout-impl-Fanout-register` has goals", "goal drop-ends"],
        True,
    ),
    # The same code, but `Rendition` doesn't say that its drop takes that lock.
    "hidden_relock": (RELOCK, ["`rendition-impl-Drop-for-Rendition-drop` has goals", "goal drop-value-handle-ends"], False),
    # ANT-2026-N6WFDVH9: reads the feed under the watcher's lock, while `cut` takes them the other way around.
    "feed_under_watcher": (
        [
            (
                "rendition.rt",
                "            watcher.idle = Some(self.handle.fanout.most as u64);\n",
                """            let feed = self.handle.fanout.feed.lock();
            watcher.idle = Some(self.handle.fanout.most as u64);
            feed.unlock();
""",
            )
        ],
        ["`rendition-impl-Rendition-release` has goals", "goal lock-feed-ends"],
        False,
    ),
    # Reads twice at once, which hangs if a writer comes in between.
    "read_twice": (
        [
            (
                "rendition.rt",
                "        *self.metadata.read()\n",
                "        let first = self.metadata.read();\n        let second = self.metadata.read();\n"
                "        Metadata { bandwidth: first.bandwidth, label: second.label }\n",
            )
        ],
        ["`rendition-impl-Rendition-metadata` has goals", "goal read-second-ends"],
        False,
    ),
    # What moq-hls does for each target. `upgrade` tries again and again, so Rattle doesn't say that it ends.
    "upgrade_under_feed": (
        [
            (
                "fanout.rt",
                "            target.cut();\n",
                "            if let Some(target) = Arc::downgrade(target).upgrade() {\n"
                "                target.cut();\n            }\n",
            )
        ],
        ["`fanout-impl-Fanout-cut` has goals", "goal upgrade-ends"],
        False,
    ),
    # Links each window to the one it replaced, as moq-hls does. Contracts can't see through that, so not the drop's either.
    "linked_lineage": (
        [
            (
                "fanout.rt",
                "    pub window: Mutex<Window, Leveled>,\n",
                "    pub window: Mutex<Window, Leveled>,\n    before: Mutex<Option<Arc<Live>>, Leveled>,\n",
            ),
            (
                "fanout.rt",
                "is_closed: false, failed: None }) }",
                "is_closed: false, failed: None }), before: Mutex::with_level(None) }",
            ),
        ],
        ["this type recurs in a way that hides its fields from contracts and invariants", "pub struct Live"],
        False,
    ),
}


def plant(folder, edits):
    """Copies the crate into this folder, with these edits."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(OURS / part, folder / part)
    for file, old, new in edits:
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def main():
    failures = []
    with tempfile.TemporaryDirectory() as root:
        for name, (edits, reasons, hangs) in {"none": ([], [], False), **BUGS}.items():
            # The folder gives the crate its name.
            crate = Path(root) / name / "hls"
            plant(crate, edits)
            if edits:
                proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", crate], capture_output=True, text=True)
                printed = proved.stdout + proved.stderr
                if proved.returncode == 0:
                    failures.append(f"{name} was proved")
                elif not all(it in printed for it in reasons):
                    failures.append(f"{name} was refused for another reason:\n{printed}")
                else:
                    print(f"{name}: refused, with", *reasons, sep="\n    ")
            if hangs or not edits:
                # Without proofs, so that it can run. It takes a fraction of a second if it doesn't hang.
                subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--unproved", crate, OURS / "players"], check=True)
                run = ["timeout", "4", "/proofs/players-unproved"]
                status = subprocess.run([RATTLE / "sandbox.sh", "--offline", "--proofs", *run]).returncode
                print(f"{name}: players", {0: "ends", 124: "hangs"}.get(status, f"exits with {status}"))
                if status != (124 if hangs else 0):
                    failures.append(f"players should have {'hung' if hangs else 'ended'} with {name}")
    if failures:
        sys.exit("\n".join(failures))


main()
