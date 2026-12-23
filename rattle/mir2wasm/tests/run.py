"""run.py

Compares what the modules in `modules/` answer in each engine with what Rattle's interpreter did, and checks that this sees
a wrong instruction. `just mir2wasm` rewrites the modules."""

import sys
import time

from engines import ENGINES, Trap
from programs import PROGRAMS

# An instruction before `local.set`, or before `end`, and a wrong one for it.
PLANTED = {
    "spike": ("i32.rem_u", 0x70, "i32.div_u", 0x6E, 0x21),
    "comb": ("f32.sub", 0x93, "f32.add", 0x92, 0x21),
    "varint": ("i64.lt_u", 0x54, "i64.le_u", 0x58, 0x21),
}


def mismatches(module, program):
    """What is wrong in each engine, as text."""
    cases = program.cases()
    for make in ENGINES:
        engine = make(module)
        for name, answer in program.answers.items():
            expected = program.expected(name)
            assert len(expected) == len(cases) > 0
            wrong = 0
            for case, right in zip(cases, expected):
                try:
                    found = answer(engine, case)
                except Trap as trap:
                    found = f"a trap, {trap}"
                if found != right:
                    wrong += 1
                    if wrong == 1:
                        first = f"{found} and not {right} on {case.hex()[:80]}"
            if wrong > 0:
                yield f"{program.name}, {name} in {make.__name__}: {wrong} of {len(cases)} cases are wrong, such as {first}"
        engine.close()


def main():
    failures = []
    for program in PROGRAMS:
        start = time.perf_counter()
        module = program.module.read_bytes()
        failures += mismatches(module, program)
        answers = len(program.cases()) * len(program.answers)
        took = time.perf_counter() - start
        print(f"{program.name}: {len(module)} bytes, {answers} answers in {len(ENGINES)} engines, {took:.1f} s")

        name, old, other, new, after = PLANTED[program.name]
        at = module.rindex(bytes([old, after]))
        seen = list(mismatches(module[:at] + bytes([new]) + module[at + 1 :], program))
        for engine in ENGINES:
            if not any(f" in {engine.__name__}: " in it for it in seen):
                failures.append(f"{program.name} in {engine.__name__}: no case sees {other} in place of {name}")
        print(f"  with {other} in place of {name}:", *seen, sep="\n    ")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
