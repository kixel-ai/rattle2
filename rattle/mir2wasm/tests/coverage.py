"""coverage.py

Checks for which exports the compiler says that the module is proven to do what the MIR says, and what it names for the
others."""

import sys

from compiler import compile_all
from programs import PROGRAMS

FLOATS = "not covered, for a float"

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
}


def main():
    answers = compile_all([(["--covered", *it.exports], it.mir()) for it in PROGRAMS])
    found = dict(line.split(": ", 1) for it in answers for line in it.module.decode().splitlines())
    print(*(f"{name}: {it}" for name, it in found.items()), sep="\n")
    # A function's line comes after what isn't covered.
    if {name: it.split(" in the function on line ")[0] for name, it in found.items()} != EXPECTED:
        sys.exit(f"not {EXPECTED}")


if __name__ == "__main__":
    main()
