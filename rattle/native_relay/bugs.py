#!/usr/bin/env python3
"""Plants one bug at a time in a copy of `native_relay`, and checks that Rattle refuses each for its own reason."""

import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from mutants import check_all, prove  # noqa: E402

CRATES = subprocess.run([HERE.parent / "snek.sh", "list", HERE.name], capture_output=True, text=True, check=True).stdout.split()
*BELOW, SHARD, RELAY = [HERE.parent / it for it in CRATES]

LOOP = "relay.rt", "        alarm::quiet(self.files.timer.number());\n"
SHORT = "wire.rt", "        &[kind, ref rest @ ..] => Some((Kind::of(kind)?, rest)),\n        _ => None,\n"

# name: the crate, its file, what to replace and by what, and what Rattle has to say when it refuses it.
BUGS = {
    "opens_a_file": (
        RELAY,
        *LOOP,
        LOOP[1] + '        std::fs::read("/etc/hostname").ok();\n',
        ["`relay-impl-Relay-tick` has goals", "goal read-effects"],
    ),
    # It calls out, which `sendto` alone doesn't allow.
    "connects": (
        RELAY,
        *LOOP,
        LOOP[1] + "        TcpStream::connect(SocketAddr::from((Ipv4Addr::new(192, 0, 2, 1), 443))).ok();\n",
        ["`relay-impl-Relay-tick` has goals", "goal connect-effects"],
    ),
    "panics_on_a_short_message": (
        SHARD,
        *SHORT,
        "        _ => Some((Kind::of(record[0])?, &record[1..])),\n",
        ["`wire-open` has goals", "goal in_bounds-record"],
    ),
    "keeps_input_without_a_bound": (
        SHARD,
        "peer.rt",
        "        if bytes.len() > MAX_INPUT - self.bytes.len() {\n            return false;\n        }\n",
        "",
        ["`peer-impl-Input-extend` has goals", "goal invariant_of-self", "bounded : length bytes ≤ 65540"],
    ),
    "keeps_output_without_a_bound": (
        SHARD,
        "peer.rt",
        "        if record.len() > MAX_CONTROL - self.back.len() {\n            return false;\n        }\n",
        "",
        ["`peer-impl-Output-control` has goals", "goal invariant_of-self", "back_bounded : length back ≤ 65536"],
    ),
}


def plant(crate, folder, edit):
    """Copies the crate into this folder, with this edit."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(crate / part, folder / part)
    if edit:
        file, old, new = edit
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def check(folder, say, name, crate, edit, reasons):
    """What is wrong with this bug, if anything."""
    copy = folder / crate.name
    plant(crate, copy, edit)
    # A bug in the shard is refused there, and nothing above it is looked at.
    below = [*BELOW, SHARD] if crate == RELAY else BELOW
    is_proved, printed = prove(folder, *below, copy)
    if not edit:
        say("without a bug: proved" if is_proved else "")
        return [] if is_proved else [f"it isn't proved without a bug:\n{printed}"]
    if is_proved:
        return [f"{name} was proved"]
    if not all(it in printed for it in reasons):
        return [f"{name} was refused for another reason:\n{printed}"]
    say(f"{name}: refused, with", *reasons, sep="\n    ")
    return []


JOBS = [(name, crate, (file, old, new), reasons) for name, (crate, file, old, new, reasons) in BUGS.items()]
check_all(check, [("none", RELAY, None, []), *JOBS], [*BELOW, SHARD])
