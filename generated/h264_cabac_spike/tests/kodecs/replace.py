"""Replaces the engine in kodecs-h264's `cabac.rs` by the adapter, and what reads its registers. Every edit has to apply once, so
that a kodecs that changed fails here and doesn't keep its own engine."""

import re
import sys

path, adapter = sys.argv[1:]
with open(path) as file:
    text = file.read()
with open(adapter) as file:
    new = file.read()

edits = [
    # The struct and its methods, up to the next item.
    (r"/// The arithmetic decoding engine's registers.*?(?=/// The 8 bytes of `data` from `pos`)", lambda _: new + "\n"),
    # The bytes that it loads.
    (r"/// The 8 bytes of `data` from `pos`.*?(?=/// The arithmetic decoder over one slice's data)", ""),
    # Its table.
    (r"/// What a bin needs of its context's state.*?(?=/// What `generated)", ""),
    (r"let mut suffix = arith;", "let suffix = &mut *arith;"),
    (r"\n\s*arith = suffix;", ""),
    (r"self\.arith\.value >> ALIGN", "self.arith.offset()"),
    (r"self\.arith\.range >> ALIGN", "self.arith.range()"),
]
for pattern, by in edits:
    text, count = re.subn(pattern, by, text, flags=re.DOTALL)
    if count != 1:
        sys.exit(f"{path} has {count} of {pattern}")
# kodecs copies its engine into a local for each loop. Ours has no copy, so they borrow it.
for old, new_text in [("let mut arith = self.arith;", "let arith = &mut self.arith;"), ("\t\tself.arith = arith;\n", "")]:
    if text.count(old) != 4:
        sys.exit(f"{path} has {text.count(old)} of {old}")
    text = text.replace(old, new_text)
with open(path, "w") as file:
    file.write(text)
