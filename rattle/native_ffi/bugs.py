#!/usr/bin/env python3
"""Plants one change at a time in copies of the crates that call foreign code, and checks that Rattle refuses each for its
own reason. It proves a false axiom, which only the tests in native/tests/contracts can see. Run native_ffi.sh first, which
leaves the image there."""

import shutil
import subprocess
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RATTLE))

from mutants import check_all, prove  # noqa: E402

CRATES = subprocess.run([RATTLE / "snek.sh", "list", "native_ffi"], capture_output=True, text=True, check=True).stdout.split()
OURS = ["native_crypto", "native_udp", "native_ffi"]
BELOW = [RATTLE / it for it in CRATES if it not in OURS]
IMAGE = RATTLE.parent / ".tmp/proofs/native_ffi.foreign/image"
AXIOMS = ["native_crypto", "native_udp"]

UDP, CRYPTO, MAIN = "native_udp/src/foreign.rt", "native_crypto/src/foreign.rt", "native_ffi/src/main.rt"
START = "fn main() -> u8 {\n"
SEND = "        ensures { result ≤ℤ pos (length entries.now) };"

# name: each file, what to replace and by what; the axioms that the verdict may take; and what Rattle has to say when it
# refuses it, or none if it proves it.
BUGS = {
    # C that is given a function could call it at any time and on any thread.
    "callback": (
        [
            (UDP, 'unsafe extern "C" {\n', 'unsafe extern "C" {\n    #[total]\n    #[link_name = "rattle2_udp_setup"]\n    pub safe fn on_receive(call: extern "C" fn(i32)) -> i32;\n\n'),
            (MAIN, "#[unconfined]\n" + START, 'extern "C" fn arrived(_count: i32) {}\n\n#[unconfined]\n' + START + "    let _status = native_udp::foreign::on_receive(arrived);\n"),
        ],
        AXIOMS,
        ["error", "a pointer to a C function has no contract"],
    ),
    # A function that foreign code finds by its name.
    "export": (
        [(MAIN, "#[unconfined]\n" + START, '#[unsafe(no_mangle)]\npub extern "C" fn arrived(_count: i32) {}\n\n#[unconfined]\n' + START)],
        AXIOMS,
        ["foreign code may call it"],
    ),
    "invariant_in_header": (
        [(UDP, "    pub ecn: u32,\n", "    pub ecn: u32,\n    ghost fits: { ecn < 4 },\n")],
        AXIOMS,
        ["has an invariant"],
    ),
    "unlisted_crate": ([], ["native_crypto"], ["`native_udp::foreign::", "no `--axiom`"]),
    # Without what the C promises, its callers have open goals.
    "no_plain_len": (
        [(CRYPTO, "-> bool\n        ensures { plain_len.new ≤ length payload.new };", "-> bool;")],
        AXIOMS,
        ["`keys-impl-OpeningKey-decrypt` has goals"],
    ),
    "no_bound_on_entries": (
        [(UDP, "        ensures count { result ≤ℤ pos (length entries.new) }\n", "")],
        AXIOMS,
        ["`impl-Socket-receive` has goals"],
    ),
    "may_block_forever": (
        [(UDP, '    #[total]\n    #[link_name = "rattle2_udp_send"]', '    #[link_name = "rattle2_udp_send"]')],
        AXIOMS,
        ["`impl-Socket-send` has goals"],
    ),
    # Rattle has to believe this. FALSE_OF_SEND in native/tests/contracts/udp.rs shows calls that it is false of.
    "false_contract": ([(UDP, SEND, SEND.replace("≤ℤ", "≡"))], AXIOMS, None),
}


def check(folder, say, name, edits, axioms, reasons):
    """What is wrong with this change, if anything."""
    for crate in OURS:
        for part in ["src", "specs", "proofs"]:
            if (RATTLE / crate / part).exists():
                shutil.copytree(RATTLE / crate / part, folder / crate / part)
    for file, old, new in edits:
        text = (folder / file).read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update bugs.py:\n{old}")
        (folder / file).write_text(text.replace(old, new))
    options = ["--image", IMAGE, *(word for it in axioms for word in ("--axiom", it))]
    is_proved, printed = prove(folder, *options, *BELOW, *(folder / it for it in OURS))
    if reasons is None:
        say(f"{name}: {'proved, as it should be' if is_proved else 'refused'}")
        return [] if is_proved else [f"{name} was refused:\n{printed}"]
    if is_proved:
        return [f"{name} was proved"]
    if not all(it in printed for it in reasons):
        return [f"{name} was refused for another reason:\n{printed}"]
    say(f"{name}: refused, with", *reasons, sep="\n    ")
    return []


check_all(check, [("none", [], AXIOMS, None), *((name, *bug) for name, bug in BUGS.items())], BELOW)
