"""coverage.py

Checks for which exports the compiler says that the module is proven to do what the MIR says, and what it names for the
others."""

import sys

from compiler import compile_all
from programs import PROGRAMS

FLOATS = "not covered, for a float in the function on line"

# The compiler finds what stops `chain` and `caller` only after what stops `callee`.
CHAIN = b"""fn chain(_0: u64) -> u64 {
    let _1: u64
    _1 = call caller(_0)
    return _1
}

fn caller(_0: u64) -> u64 {
    let _1: u64
    _1 = call callee(_0)
    return _1
}

fn callee(_0: u64) -> u64 {
    let _1: f64
    return _0
}
"""

ALONE = b"""fn alone(_0: f64) -> f64 {
    return _0
}
"""

# How each answer begins.
EXPECTED = {
    "spike::sum_of": "covered",
    "spike::tally": "covered",
    "comb::filter": FLOATS,
    "comb::fade": "covered",
    "comb::comb": FLOATS,
    "comb::filter_in_place": FLOATS,
    "comb::filter_into": FLOATS,
    "varint::value": "covered",
    "varint::rest": "covered",
    "varint::size": "covered",
    "varint::written": "covered",
    "chain": f"{FLOATS} 13",
    "caller": f"{FLOATS} 13",
    "callee": f"{FLOATS} 13",
    "alone": f"{FLOATS} 1",
}


def main():
    programs = [(it.exports, it.mir()) for it in PROGRAMS] + [(["chain", "caller", "callee"], CHAIN), (["alone"], ALONE)]
    answers = compile_all([(["--covered", *exports], mir) for exports, mir in programs])
    found = dict(line.split(": ", 1) for it in answers for line in it.module.decode().splitlines())
    print(*(f"{name}: {it}" for name, it in found.items()), sep="\n")
    if found.keys() != EXPECTED.keys() or not all(found[name].startswith(it) for name, it in EXPECTED.items()):
        sys.exit(f"not {EXPECTED}")


if __name__ == "__main__":
    main()
