"""run.py COMPILER...

Compiles the programs with this command, which takes the exports as arguments and MIR on stdin, and compares what the
modules answer in each engine with what Rattle's interpreter did."""

import subprocess
import sys
import time

from engines import ENGINES, Trap
from programs import PROGRAMS


def compile_with(command, program):
    mir = (program.folder / "program.mir").read_bytes()
    done = subprocess.run([*command, *program.exports], input=mir, capture_output=True)
    if done.returncode != 0:
        raise SystemExit(f"{program.name}: {done.stderr.decode()}")
    return done.stdout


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
                        yield f"{program.name}, {name} in {make.__name__}: {found} and not {right} on {case.hex()[:80]}"
            if wrong > 0:
                yield f"{program.name}, {name} in {make.__name__}: {wrong} of {len(cases)} cases are wrong"
        engine.close()


def main():
    failed = False
    for program in PROGRAMS:
        start = time.perf_counter()
        module = compile_with(sys.argv[1:], program)
        for text in mismatches(module, program):
            print(text)
            failed = True
        answers = len(program.cases()) * len(program.answers)
        took = time.perf_counter() - start
        print(f"{program.name}: {len(module)} bytes, {answers} answers in {len(ENGINES)} engines, {took:.1f} s")
    sys.exit(failed)


if __name__ == "__main__":
    main()
