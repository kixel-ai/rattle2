"""refuse.py

Checks that the compiler names what it doesn't translate, and that whatever it makes of broken MIR is a valid module or a
message. The proof says the latter for all input, about our own reading of WebAssembly's rules, and this asks an engine."""

import random
import sys
from collections import Counter

from compiler import compile_all
from engines import invalid
from programs import PROGRAMS

PROGRAM = """fn f(_0: u64, _1: u64) -> u64 {
    term t0 = pair
    let _2: u64
    let _3: non_null
%s
    return _2
}

type pair {
    variant(u64, u64)
}
"""

# The body of a function from two `u64` to one, and what the message has to say. `_3` may point to a `t0`.
REFUSED = {
    "a loop that is a statement we don't know": ("    while _0 {\n    }", "line 5: no translation for `while`"),
    "an operator": ("    _2 = pow.strict u64 _0, _1", "no translation for the operator `pow.strict`"),
    "a mode": ("    _2 = add.saturating u64 _0, _1", "no translation for the operator `add.saturating`"),
    "an operator that a type doesn't have": ("    _2 = rem.strict f64 0:f64, 0:f64", "no translation for the operator `rem.strict`"),
    "an intrinsic": ("    _2 = intrinsic ctpop<u64>(_0)", "no translation for the intrinsic `ctpop`"),
    "an atomic access": ("    _2 = atomic_load.acquire u64 *(_0: u64)", "no translation for the operator `atomic_load.acquire`"),
    "a type": ("    _2 = 0:u128", "no translation for the type `u128`"),
    "a function that isn't there": ("    _2 = call missing(_0)", "the MIR doesn't have the function `missing`"),
    "a variable that isn't there": ("    _2 = _9", "the MIR has a variable that isn't defined"),
    "a value of another type": ("    _2 = lt u64 _0, _1", "the MIR has a value of the wrong type"),
    "what never runs": ("    return _0\n    _2 = _1", "no translation for what never runs, `_2`"),
    "an exit of nothing": ("    exit 0", "the MIR leaves more blocks than it is in"),
    "a pointer that moves on from a field": ("    _2 = load *(_3: t0).0.1.further(_1)", "no translation for what moves on from a field, `further`"),
    "a number that is too large": ("    _2 = 18446744073709551616:u64", "in place of `18446744073709551616`"),
}


def refused():
    """What it should have refused in other words."""
    jobs = [(["f"], (PROGRAM % body).encode()) for body, _ in REFUSED.values()]
    for (name, (_, message)), it in zip(REFUSED.items(), compile_all(jobs)):
        if message not in it.message:
            yield f"{name}: {it.message or 'compiled'}, and not {message}"
        else:
            print(f"  {it.message}")


def broken(count, seed):
    """Programs with a few of their words replaced by others, deleted or repeated."""
    source = random.Random(seed)
    for _ in range(count):
        program = source.choice(PROGRAMS)
        words = program.mir().decode().replace("\n", " \n ").split(" ")
        for _ in range(source.choice([1, 1, 1, 2, 4])):
            at = source.randrange(len(words))
            match source.randrange(3):
                case 0:
                    words[at] = source.choice(words)
                case 1:
                    del words[at]
                case 2:
                    words.insert(at, words[at])
        yield [source.choice(program.exports)], " ".join(words).encode()


def main():
    failures = list(refused())
    counts = Counter()
    modules = []
    for it in compile_all(list(broken(int(sys.argv[1]) if len(sys.argv) > 1 else 2000, 1))):
        counts[it.message.split(": ", 1)[-1].split("`")[0] if it.module is None else "compiled"] += 1
        if it.module is not None:
            modules.append(it.module)
    assert modules
    failures += [f"V8 refuses a module: {modules[it].hex()}" for it in invalid(modules)]
    print(*(f"{count:5} {it}" for it, count in counts.most_common()), sep="\n")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
