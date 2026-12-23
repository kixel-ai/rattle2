"""run.py

Compares what the modules in `modules/` answer in each engine with what Rattle's interpreter did, and checks that this sees
a wrong instruction. `just mir2wasm` rewrites the modules."""

import sys
from concurrent.futures import ThreadPoolExecutor

from engines import ENGINES, Invalid, Trap
from programs import PROGRAMS

# An instruction before `local.set`, or before `end`, and a wrong one for it.
PLANTED = {
    "spike": ("i32.rem_u", 0x70, "i32.div_u", 0x6E, 0x21),
    "comb": ("f32.sub", 0x93, "f32.add", 0x92, 0x21),
    "varint": ("i64.lt_u", 0x54, "i64.le_u", 0x58, 0x21),
}


def compare(module, program, engine):
    """What is wrong in an engine, as text."""
    cases = program.cases()
    wrongs = []
    for name, answer in program.answers.items():
        expected = program.expected(name)
        assert len(expected) == len(cases) > 0
        try:
            found = engine(module).answers(answer, cases)
        except Invalid as error:
            return [f"{program.name} in {engine.__name__}: the module isn't valid, {error}"]
        wrong = [it for it in zip(cases, found, expected, strict=True) if it[1] != it[2]]
        if wrong:
            case, it, right = wrong[0]
            it = f"a trap, {it}" if isinstance(it, Trap) else it
            first = f"{it} and not {right} on {case.hex()[:80]}"
            wrongs.append(f"{program.name}, {name} in {engine.__name__}: {len(wrong)} of {len(cases)} cases are wrong, such as {first}")
    return wrongs


def main():
    jobs = []
    # Each comparison is mostly a process of its own.
    with ThreadPoolExecutor(6) as pool:
        for program in PROGRAMS:
            module = program.module.read_bytes()
            name, old, other, new, after = PLANTED[program.name]
            at = module.rindex(bytes([old, after]))
            broken = module[:at] + bytes([new]) + module[at + 1 :]
            for engine in ENGINES:
                right = pool.submit(compare, module, program, engine)
                wrong = pool.submit(compare, broken, program, engine)
                jobs.append((program, engine, len(module), f"{other} in place of {name}", right, wrong))
    failures = []
    for program, engine, size, planted, right, wrong in jobs:
        failures += right.result()
        answers = len(program.cases()) * len(program.answers)
        print(f"{program.name} in {engine.__name__}: {size} bytes, {answers} answers, {'wrong' if right.result() else 'all right'}")
        if not wrong.result():
            failures.append(f"{program.name} in {engine.__name__}: no case sees {planted}")
        print(f"  with {planted}:", *wrong.result(), sep="\n    ")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
