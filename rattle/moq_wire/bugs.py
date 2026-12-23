#!/usr/bin/env python3
"""bugs.py [CRATE...]

Plants bugs in copies of the crates below `moq_wire`, and checks that Rattle refuses each for its own reason, and nothing
else. Each bug is in a function of its own, so one proof of a crate shows all of its bugs."""

import re
import subprocess
import sys
import tempfile
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent.parent
CRATES = ["kio", "paths", "kixel_net", "moq_coding", "moq_ietf", "moq_lite"]

# crate: a file, what to replace, by what, and what Rattle says of it: the function whose goal it can't prove, and the goal.
BUGS = {
    "kixel_net": [
        # Never ends, on a path with a `\`.
        ("path.rt",
         "            escaping = byte == b'\\\\' && !escaping;\n            at += 1;\n        }\n        // The last",
         "            if byte == b'\\\\' {\n                escaping = true;\n                continue;\n            }\n"
         "            escaping = false;\n            at += 1;\n        }\n        // The last",
         "path-impl-Path-cut", "loop-at-smaller"),
    ],
    "moq_coding": [
        # Reads past the end of the message.
        ("coding/decode.rt",
         "match self.buf.split_at_checked(len) {\n            Some((head, rest)) => {\n                self.buf = rest;\n"
         "                Ok(head)\n            }\n            None => Err(self.short(len)),\n        }",
         "let (head, rest) = self.buf.split_at(len);\n        self.buf = rest;\n        Ok(head)",
         "coding-decode-impl-Decoder-a-slice", "split_at-head-requires"),
        # Cuts off a length that needs 64 bits, where a pointer has 32.
        ("coding/decode.rt",
         "let Ok(len) = usize::try_from(len) else { return Err(DecodeError::BoundsExceeded) };",
         "let len = len as usize;", "coding-decode-impl-Decoder-a-bytes", "cast-len"),
        # Subtracts the tag of another width.
        ("coding/varint.rt", "Some((number!(a - 0x40, b), rest))", "Some((number!(a - 0x80, b), rest))",
         "coding-varint-read_quic", "number!overflow_sub-result"),
        # Has two bytes in the wrong order.
        ("coding/varint.rt", "Some((number!(a - 0xc0, b, c), rest))", "Some((number!(a - 0xc0, c, b), rest))",
         "coding-varint-read_leading_ones", "returns-clause-inverse"),
    ],
    "moq_ietf": [
        # Reads the same property forever.
        ("object.rt",
         "let property = next(&mut r, previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "let property = next(&mut r.clone(), previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "object-sealed_list", "loop-r-smaller"),
        # Overflows if a peer sends large deltas.
        ("parameters.rt",
         "let Some(next) = id.checked_add(r.varint()?) else { return Err(DecodeError::BoundsExceeded) };\n"
         "            id = next;\n            // Unknown SETUP",
         "id += r.varint()?;\n            // Unknown SETUP", "parameters-impl-Parameters-decode", "overflow_add-id"),
        # Takes a length of two bytes for a varint, and the other way around.
        ("message.rt", "    if !version.varint_length() {\n        return Ok(r.u16()?",
         "    if version.varint_length() {\n        return Ok(r.u16()?",
         "message-decode_length", "returns-then-varint_length-clause-inverse"),
    ],
    "moq_lite": [
        # Swaps two fields of the same type.
        ("group.rt",
         "let subscribe = r.varint()?;\n        let key = r.varint()?;\n        Ok(Group {",
         "let key = r.varint()?;\n        let subscribe = r.varint()?;\n        Ok(Group {",
         "group-impl-Message-a-for-Group-decode_msg", "returns"),
        # Has a time that is one too far back.
        ("group.rt", "let behind = self.prev - timestamp - 1;", "let behind = self.prev - timestamp;",
         "group-impl-Clock-encode_delta", "returns-clause-delta"),
        # Lets the peer choose how large a message is.
        ("message.rt",
         "Ok(size) if size <= max => Ok(size),\n        Ok(size) => Err(DecodeError::MessageTooLarge { size, max }),",
         "Ok(size) => Ok(size),", "message-decode_size", "returns-clause-bounded"),
    ],
}


def prove(crate, bugs, root):
    """What Rattle prints of a crate with these bugs, or none if it proves it."""
    copy = Path(root) / crate
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (RATTLE / crate / part).exists():
            copytree(RATTLE / crate / part, copy / part)
    for file, old, new, _, _ in bugs:
        source = copy / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    below = [RATTLE / it for it in CRATES[: CRATES.index(crate)]]
    proved = subprocess.run([RATTLE / "prove.sh", *below, copy], capture_output=True, text=True)
    return None if proved.returncode == 0 else proved.stdout + proved.stderr


def main():
    failures = []
    for crate in sys.argv[1:] or BUGS:
        with tempfile.TemporaryDirectory() as root:
            printed = prove(crate, BUGS[crate], root)
        if printed is None:
            failures.append(f"{crate} was proved with its bugs")
            continue
        # Each function that Rattle refuses, with its goals.
        refused = {}
        for part in re.split(r"^error: ", printed, flags=re.M):
            if name := re.match(r"`(\S+)` has goals", part):
                refused[name[1]] = re.findall(r"^ +goal (\S+?),", part, re.M)
        for _, _, _, function, goal in BUGS[crate]:
            if goal in refused.pop(function, []):
                print(f"{crate}: {function} is refused, for {goal}")
            else:
                failures.append(f"{function} wasn't refused for {goal}:\n{printed}")
        failures += [f"{function} of {crate} has no bug, but was refused for {goals}" for function, goals in refused.items()]
    if failures:
        sys.exit("\n".join(failures))


main()
