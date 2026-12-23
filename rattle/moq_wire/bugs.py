#!/usr/bin/env python3
"""Plants bugs in copies of the crates below `moq_wire`, and checks that

- Rattle refuses each for its own reason, and nothing else. Each is in a function of its own, so one proof of a crate shows
  all of its bugs.
- Rattle's interpreter gives other answers than moq's own crates on what `moq.txt` recorded, or stops. That also sees a
  mistake that the contracts say nothing about. It doesn't see a length that only pointers of 32 bits cut off, nor a message
  over the limit, since none is recorded."""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

RATTLE = Path(__file__).resolve().parent.parent
CRATES = ["kio", "paths", "kixel_net", "moq_coding", "moq_ietf", "moq_lite", "moq_wire"]

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "kixel_net": [
        # Never ends, on a path with a `\`.
        ("path.rt",
         "            escaping = byte == b'\\\\' && !escaping;\n            at += 1;\n        }\n        // The last",
         "            if byte == b'\\\\' {\n                escaping = true;\n                continue;\n            }\n"
         "            escaping = false;\n            at += 1;\n        }\n        // The last",
         "path-impl-Path-cut", "loop-at-smaller", "paths"),
    ],
    "moq_coding": [
        # Reads past the end of the message.
        ("coding/decode.rt",
         "match self.buf.split_at_checked(len) {\n            Some((head, rest)) => {\n                self.buf = rest;\n"
         "                Ok(head)\n            }\n            None => Err(self.short(len)),\n        }",
         "let (head, rest) = self.buf.split_at(len);\n        self.buf = rest;\n        Ok(head)",
         "coding-decode-impl-Decoder-a-slice", "split_at-head-requires", "ietf"),
        # Cuts off a length that needs 64 bits, where a pointer has 32.
        ("coding/decode.rt",
         "let Ok(len) = usize::try_from(len) else { return Err(DecodeError::BoundsExceeded) };",
         "let len = len as usize;", "coding-decode-impl-Decoder-a-bytes", "cast-len", None),
        # Subtracts the tag of another width.
        ("coding/varint.rt", "Some((number!(a - 0x40, b), rest))", "Some((number!(a - 0x80, b), rest))",
         "coding-varint-read_quic", "number!overflow_sub-result", "lite"),
        # Has two bytes in the wrong order.
        ("coding/varint.rt", "Some((number!(a - 0xc0, b, c), rest))", "Some((number!(a - 0xc0, c, b), rest))",
         "coding-varint-read_leading_ones", "returns-clause-inverse", "ietf"),
    ],
    "moq_ietf": [
        # Reads the same property forever.
        ("object.rt",
         "let property = next(&mut r, previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "let property = next(&mut r.clone(), previous, &mut known)?;\n        if property.id == IMMUTABLE",
         "object-sealed_list", "loop-r-smaller", "objects"),
        # Overflows if a peer sends large deltas.
        ("parameters.rt",
         "let Some(next) = id.checked_add(r.varint()?) else { return Err(DecodeError::BoundsExceeded) };\n"
         "            id = next;\n            // Unknown SETUP",
         "id += r.varint()?;\n            // Unknown SETUP", "parameters-impl-Parameters-decode", "overflow_add-id", "ietf"),
        # Takes a length of two bytes for a varint, and the other way around.
        ("message.rt", "    if !version.varint_length() {\n        return Ok(r.u16()?",
         "    if version.varint_length() {\n        return Ok(r.u16()?",
         "message-decode_length", "returns-then-varint_length-clause-inverse", "ietf"),
    ],
    "moq_lite": [
        # Swaps two fields of the same type.
        ("group.rt",
         "let subscribe = r.varint()?;\n        let key = r.varint()?;\n        Ok(Group {",
         "let key = r.varint()?;\n        let subscribe = r.varint()?;\n        Ok(Group {",
         "group-impl-Message-a-for-Group-decode_msg", "returns", "lite"),
        # Has a time that is one too far back.
        ("group.rt", "let behind = self.prev - timestamp - 1;", "let behind = self.prev - timestamp;",
         "group-impl-Clock-encode_delta", "returns-clause-delta", "objects"),
        # Swaps how far a live join may lag with when its groups expire.
        ("ranges.rt", "first: Some(wire_millis(min)), second: Some(wire_millis(max))",
         "first: Some(wire_millis(max)), second: Some(wire_millis(min))", "ranges-wire_anchor", "returns-clause-wrote", "lite"),
        # Lets the peer choose how large a message is.
        ("message.rt",
         "Ok(size) if size <= max => Ok(size),\n        Ok(size) => Err(DecodeError::MessageTooLarge { size, max }),",
         "Ok(size) => Ok(size),", "message-decode_size", "returns-clause-bounded", None),
    ],
}


# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Reads a message without the parameter as one that asks for no objects.
    ("moq_ietf", "subscribe.rt", "forward: Version::forward_state(forward, paused).unwrap_or(true),\n            // A zero cap",
     "forward: Version::forward_state(forward, paused).unwrap_or(false),\n            // A zero cap", "ietf"),
    # Forgets one group too many.
    ("moq_coding", "ledger.rt", "self.forgotten.is_some_and(|below| group < below)",
     "self.forgotten.is_some_and(|below| group <= below)", "ledger"),
    # Keeps what a route cost before, in an update of a relay's announcement.
    ("moq_ietf", "publish_namespace.rt", "cost: self.cost.unwrap_or(held.cost),", "cost: held.cost,", "adverts"),
    # Accepts a relay's announcement without the path that it took.
    ("moq_ietf", "publish_namespace.rt", "(false, None) if cost.is_none() => Ok(None),",
     "(_, None) if cost.is_none() => Ok(None),", "adverts"),
    # Shows the credential in the query of a path.
    ("moq_lite", "setup.rt", "if bytes[at] == b'?' {", "if bytes[at] == b'#' {", "sessions"),
]


def plant(crate, bugs, root):
    """A copy of the crate with these bugs."""
    copy = Path(root) / crate
    for part in ["src", "specs", "lemmas", "proofs"]:
        if (RATTLE / crate / part).exists():
            copytree(RATTLE / crate / part, copy / part)
    for file, old, new in bugs:
        source = copy / "src" / file
        text = source.read_text()
        if text.count(old) != 1:
            sys.exit(f"{file} of {crate} doesn't have this exactly once, so update bugs.py:\n{old}")
        source.write_text(text.replace(old, new))
    return copy


def prove(crate, bugs):
    """What Rattle prints of a crate with these bugs, or none if it proves it."""
    with tempfile.TemporaryDirectory() as root:
        copy = plant(crate, bugs, root)
        below = [RATTLE / it for it in CRATES[: CRATES.index(crate)]]
        proved = subprocess.run([RATTLE / "prove.sh", *below, copy], capture_output=True, text=True)
        return None if proved.returncode == 0 else proved.stdout + proved.stderr


def refusals(crate):
    """Checks what Rattle refuses of a crate with all of its bugs."""
    printed = prove(crate, [it[:3] for it in BUGS[crate]])
    if printed is None:
        return [f"{crate} was proved with its bugs"]
    refused, failures = {}, []
    for part in re.split(r"^error: ", printed, flags=re.M):
        if name := re.match(r"`(\S+)` has goals", part):
            refused[name[1]] = re.findall(r"^ +goal (\S+?),", part, re.M)
    for _, _, _, function, goal, _ in BUGS[crate]:
        if goal in refused.pop(function, []):
            print(f"{crate}: {function} is refused, for {goal}")
        else:
            failures.append(f"{function} wasn't refused for {goal}:\n{printed}")
    return failures + [f"{function} of {crate} has no bug, but was refused for {goals}" for function, goals in refused.items()]


def interpret(crate, bugs, target):
    """How a program ends in Rattle's interpreter that gives 0 if the crates, with these bugs, have the recorded answers."""
    recorded = [line.split() for line in (RATTLE / "moq_wire/moq.txt").read_text().splitlines()]
    cases = [f"(&[{", ".join(map(str, bytes.fromhex(hex)))}], {answer})" for name, hex, answer in recorded if name == target]
    assert cases
    with tempfile.TemporaryDirectory() as root:
        copies = {it: plant(it, bugs if it == crate else [], root) for it in CRATES}
        main = copies["moq_wire"] / "src/main.rt"
        text = main.read_text()
        start = text.index("fn main() -> u8 {")
        main.write_text(f"""{text[:start]}
const CASES: [(&[u8], u64); {len(cases)}] = [{", ".join(cases)}];

fn main() -> u8 {{
    for (bytes, answer) in CASES.iter() {{
        if {target}_cases(bytes) != *answer {{
            return 1;
        }}
    }}
    0
}}
""")
        folders = [word for name, copy in copies.items() for word in ("--ro-bind", copy, f"/crates/{name}")]
        library = subprocess.run(["bash", "-euc", 'source "$0"; echo "$STDLIB"', RATTLE / "pin.sh"], capture_output=True, text=True, check=True)
        sandbox = [RATTLE / "sandbox.sh", "--offline", "--ro-bind", library.stdout.strip(), "/stdlib", *folders]
        ran = subprocess.run([*sandbox, "python3", "-I", "/ours/interpret.py", *CRATES], capture_output=True, text=True)
        return ran.stdout.strip() or ran.stderr


def proofs():
    """What is wrong with what Rattle proves, which it does one at a time."""
    failures = [it for crate in BUGS for it in refusals(crate)]
    for crate, file, old, new, _ in UNSEEN:
        if printed := prove(crate, [(file, old, new)]):
            failures.append(f"{file} of {crate} was refused, so it belongs in BUGS:\n{printed}")
        else:
            print(f"{crate}: {file} is proved with a bug that its contracts say nothing about")
    return failures


def answers(crate, bugs, target):
    """What is wrong with what the interpreter gives."""
    ended = interpret(crate, bugs, target)
    what = f"{crate}/{bugs[0][0]}: {bugs[0][2].strip().splitlines()[0]}" if bugs else "no bug"
    if re.match(r"returned 0$" if not bugs else r"returned 1$|faulted: |ran out of steps", ended):
        print(f"{target}, with {what}: {ended.splitlines()[0]}")
        return []
    return [f"the interpreter gives on {target}, with {what}: {ended}"]


def main():
    seen = [(crate, [it[:3]], it[5]) for crate, bugs in BUGS.items() for it in bugs if it[5]]
    seen += [(crate, [tuple(bug)], target) for crate, *bug, target in UNSEEN]
    runs = [(None, [], target) for target in sorted({it[2] for it in seen})] + seen
    with ThreadPoolExecutor(8) as pool:
        jobs = [pool.submit(proofs), *(pool.submit(answers, *it) for it in runs)]
    if failures := [failure for it in jobs for failure in it.result()]:
        sys.exit("\n".join(failures))


main()
