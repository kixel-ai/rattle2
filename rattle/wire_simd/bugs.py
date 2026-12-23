"""Bugs for `rattle/bugs.py` to plant in `wire_simd`."""

KEYS = "        " + "a, b, c, d, " * 7 + "a, b, c, d,\n"

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "wire_simd": [
        # A varint of two bytes passes for two of one.
        ("vectors.rt", "u8x8::splat(64)", "u8x8::splat(65)", "vectors-read_varints", "read-preserved", None),
        # Two lanes of the key change places.
        ("vectors.rt", KEYS, KEYS.replace("a, b, c, d,\n", "a, b, d, c,\n"), "vectors-mask", "mask-preserved", None),
        # The key starts at its second byte.
        ("scalar.rt", "key[at % 4]", "key[(at + 1) % 4]", "scalar-mask", "mask-preserved", None),
        # Any varint takes one byte.
        ("scalar.rt", "bytes.len() - reader.remaining()", "used + 1", "scalar-next", "returns", None),
        # The next varint starts where this one did.
        ("scalar.rt", "        used = end;\n", "        let _ = end;\n", "scalar-read_varints", "read-preserved", None),
    ],
}

UNSEEN = []
