#!/usr/bin/env python3
"""kodecs_bugs.py [CRATE...]

Plants one bug at a time in copies of `kodecs_h265` and `kodecs_rtmp_wire`, and checks that Rattle refuses each for its own
reason. Then it runs the copy without proofs on some of the interpreter's inputs. With no bug all answers are the
interpreter's, and each bug has to change one or stop the program, unless it is one that `UNSEEN` explains."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RATTLE = Path(__file__).resolve().parent

# crate: name: file, what to replace, by what, and what Rattle has to say when it refuses it.
BUGS = {
    "kodecs_h265": {
        # Takes a 32nd zero, and then shifts a number past its 32 bits.
        "golomb_shift": ("bits.rt", "zeros == 31", "zeros == 32", ["`bits-impl-BitReader-a-code` has goals", "goal zeros-preserved,", "known.zeros-2.result 31`"]),
        # Looks at the byte after the payload's last one.
        "escape_lookahead": ("nal.rt", "i + 1 < payload.len()", "i + 1 <= payload.len()", ["goal in_bounds-payload-2,", "(bytes.i + 1) < (length args.payload.now)"]),
        # Splits a stream at a start code without passing it, so the next unit is the same one.
        "stuck_unit": ("nal.rt", "self.rest = rest;\n        Ok(Some(trim(unit)))", "self.rest = bytes;\n        Ok(Some(trim(unit)))", ["`nal-impl-Units-a-split` has goals", "length self.new.rest.now < length self.old.rest.now"]),
        # Lets a predicted set have more pictures than its arrays.
        "crowded_set": ("rps.rt", "ensure(to.count < room, if before { \"NumNegativePics\" } else { \"NumPositivePics\" })?;\n", "", ["`rps-impl-Candidates-add` has goals", "⟦to.new.count ≤ room⟧"]),
        # Reads one tile more than there is room for.
        "tile_rows": ("pps.rt", "rows_minus1 < 22", "rows_minus1 <= 22", ["`pps-impl-Tiles-read` has goals", "goal split_evenly-then-uniform-requires,"]),
        # Leaves nothing for the tiles after this one.
        "greedy_tile": ("pps.rt", "r.upto(left - (last - i) - 1)", "r.upto(left - (last - i))", ["`pps-read_sizes` has goals", "goal sizes-preserved,"]),
        # Trusts how many long-term pictures the SPS and the slice have together.
        "crowded_slice": ("slice.rt", "let own = r.upto8(room)?;", "let own = r.upto8(16)?;\n        let _ = room;", ["goal in_bounds-it-lsbs,", "pictures.i < 16"]),
        # Doesn't check the number of a long-term picture.
        "long_term_index": ("slice.rt", "if index >= known as u32 {", "if index > known as u32 {", ["goal picture-lsbs-requires,", "⟦index < 32⟧"]),
    },
    "kodecs_rtmp_wire": {
        # Reads containers inside of any number of others.
        "unbounded_nesting": ("amf0.rt", "is_container && depth >= MAX_DEPTH", "is_container && depth > 1_000_000", ["`amf0-impl-Reader-a-value` has goals", "goal properties-requires,", "⟦depth < 64⟧"]),
        # Copies one byte more than a chunk has.
        "one_too_many": ("chunk.rt", "self.start..self.start + count]", "self.start..self.start + count + 1]", ["`chunk-impl-Decoder-read_data` has goals", "⟦fits self slice⟧"]),
        # Lets the unfinished messages have any length.
        "unbounded_messages": ("chunk.rt", "!is_whole && length > MAX_ASSEMBLY - others", "!is_whole && length > 0xff_ffff - 0 * others", ["the goal fails, where it asks for `known.after-match-assembly.others + known.length.result ≤ 67108864`"]),
        # Forgets a message, but not what it was promised.
        "leaked_charge": ("chunk.rt", "                self.charged -= assembly.header.length as usize;\n", "                let _ = assembly;\n", ["`chunk-impl-Decoder-abort` has goals", "goal invariant_of-self,"]),
        # Goes on with a message whose length changed.
        "changed_length": ("header.rt", "self.length == first.length && ", "", ["`header-impl-Header-continues` has goals", "self.now.length ≡ first.now.length"]),
        # Reads the digest of a packet 1 past its end.
        "digest_offset": ("handshake.rt", "% 728 + 776", "% 728 + 806", ["`handshake-server_offset` has goals", "⟦result < 1504⟧"]),
    },
}

# The bugs that no input of ours shows, and why.
UNSEEN = {
    "escape_lookahead": "it reads past the end of the input, where a run without proofs finds any byte",
}


def comparison(crate):
    """A `main` that compares the shorter cases with the interpreter's answers."""
    mir = RATTLE / crate / "mir"
    cases = (mir / "cases.txt").read_text().splitlines()
    checks = []
    for answers in sorted(mir.glob("*_cases.txt")):
        for case, answer in zip(cases, answers.read_text().splitlines(), strict=True):
            if len(case) <= (10_000 if answers.stem == "handshake_cases" else 1400):
                checks.append(f"    if cases::{answers.stem}(&{list(bytes.fromhex(case))}) != {answer} {{\n        return 1;\n    }}\n")
    # A function for a few each, so that none is too large to compile.
    parts = [checks[i : i + 20] for i in range(0, len(checks), 20)]
    functions = "".join(f"fn part{i}() -> u8 {{\n{''.join(part)}    0\n}}\n\n" for i, part in enumerate(parts))
    calls = "".join(f"    if part{i}() != 0 {{\n        return 1;\n    }}\n" for i in range(len(parts)))
    return f"{functions}fn main() -> u8 {{\n{calls}    0\n}}\n"


def plant(crate, folder, bug):
    """Copies the crate into this folder, with the bug if there is one."""
    for part in ["src", "specs", "proofs"]:
        shutil.copytree(RATTLE / crate / part, folder / part)
    if bug:
        file, old, new = bug[:3]
        source = folder / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} doesn't have this exactly once, so update kodecs_bugs.py:\n{old}")
        source.write_text(text.replace(old, new))


def check(crate, name, bug, folder):
    """What is wrong with this bug, if anything."""
    plant(crate, folder, bug)
    if bug:
        proved = subprocess.run([RATTLE / "snek.sh", "prove", "--raw", folder], capture_output=True, text=True)
        printed = proved.stdout + proved.stderr
        if proved.returncode == 0:
            yield f"{name} was proved"
        elif not bug[3] or not all(it in printed for it in bug[3]):
            yield f"{name} was refused for another reason:\n{printed}"
        else:
            print(f"{name}: refused, with", *bug[3], sep="\n    ")
    program = folder / "src" / "main.rt"
    text = program.read_text()
    program.write_text(text[: text.index("/// 0 if the cases")] + comparison(crate))
    # Without proofs, so that it can run.
    subprocess.run([RATTLE / "snek.sh", "prove", "--raw", "--unproved", folder], check=True, capture_output=True)
    command = [RATTLE / "sandbox.sh", "--offline", "--proofs", "timeout", "20", f"/proofs/{crate}-unproved"]
    status = subprocess.run(command, capture_output=True).returncode
    print(f"{name}: the comparison exits with {status}", flush=True)
    if (status == 0) != (name == "none" or name in UNSEEN):
        yield f"the comparison shouldn't exit with {status} for {name}"


def main():
    failures = []
    with tempfile.TemporaryDirectory() as root:
        for crate in sys.argv[1:] or BUGS:
            for name, bug in {"none": None, **BUGS[crate]}.items():
                # The folder gives the crate its name.
                failures += check(crate, name, bug, Path(root) / crate / name / crate)
    if failures:
        sys.exit("\n".join(failures))


main()
