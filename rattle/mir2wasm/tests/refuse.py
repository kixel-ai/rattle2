"""refuse.py

Checks that the compiler names what it doesn't translate, and that whatever it makes of broken MIR is a valid module or a
message. The proof says the latter for all input, about our own reading of WebAssembly's rules, and this asks an engine."""

import random
import sys
from collections import Counter

import wasmtime
from compiler import compile_all
from programs import PROGRAMS, RATTLE

# The body of a function from two `u64` to one, and what the message has to say.
REFUSED = {
    "a loop that is a statement we don't know": ("    while _0 {\n    }", "line 2: no translation for `while`"),
    "an operator": ("    _2 = pow.strict u64 _0, _1", "no translation for the operator `pow`"),
    "a mode": ("    _2 = add.saturating u64 _0, _1", "no translation for the operator `add`"),
    "an operator that a type doesn't have": ("    _2 = rem.strict f64 0:f64, 0:f64", "no translation for the operator `rem`"),
    "an intrinsic": ("    _2 = intrinsic ctpop<u64>(_0)", "no translation for the intrinsic `ctpop`"),
    "an atomic access": ("    _2 = atomic_load.acquire u64 *(_0: u64)", "no translation for `atomic_load`"),
    "a type": ("    _2 = 0:u128", "no translation for `u128`"),
    "a function that isn't there": ("    _2 = call missing(_0)", "the MIR doesn't have the function `missing`"),
    "a variable that isn't there": ("    _2 = _9", "the MIR has a variable that isn't defined"),
    "a value of another type": ("    _2 = lt u64 _0, _1", "the MIR has a value of the wrong type"),
    "what never runs": ("    return _0\n    _2 = _1", "no translation for what never runs, `_2`"),
    "an exit of nothing": ("    exit 0", "the MIR leaves more blocks than it is in"),
    "a number that is too large": ("    _2 = 18446744073709551616:u64", "in place of `18446744073709551616`"),
}


def refused():
    """What it should have refused in other words."""
    mir = lambda body: f"fn f(_0: u64, _1: u64) -> u64 {{\n{body}\n    return _2\n}}\n".replace("{\n", "{\n    let _2: u64\n", 1)
    jobs = [(["f"], mir(body).encode()) for body, _ in REFUSED.values()]
    for (name, (_, message)), it in zip(REFUSED.items(), compile_all(jobs)):
        if message not in it.message:
            yield f"{name}: {it.message or 'compiled'}, and not {message}"
        else:
            print(f"  {it.message}")


def larger_programs():
    """It takes none of these whole, and says why."""
    names = ["boundary", "rangemap", "slab", "wait", "hls", "kongest/facade", "moq_wire"]
    jobs = []
    for name in names:
        mir = (RATTLE / name / "mir/program.mir").read_bytes()
        functions = [line.split("(")[0][3:].strip('"') for line in mir.decode().splitlines() if line.startswith("fn ")]
        jobs += [([it], mir) for it in functions if "<" not in it]
    return names, jobs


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
    engine = wasmtime.Engine()
    counts = Counter()
    for it in compile_all(list(broken(int(sys.argv[1]) if len(sys.argv) > 1 else 2000, 1))):
        counts[it.message.split(": ", 1)[-1].split("`")[0] if it.module is None else "compiled"] += 1
        if it.module is not None:
            try:
                wasmtime.Module.validate(engine, it.module)
            except wasmtime.WasmtimeError as error:
                failures.append(f"a module isn't valid: {error}")
    print(*(f"{count:5} {it}" for it, count in counts.most_common()), sep="\n")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
