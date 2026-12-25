"""run.py

Compares what the modules in `modules/` answer in each engine with what Rattle's interpreter did.
`just mir2wasm` rewrites the modules."""

import sys
from concurrent.futures import ThreadPoolExecutor

from engines import ENGINES, Invalid, Trap
from programs import PROGRAMS

def compare(module, program, engine):
    """What is wrong in an engine, as text."""
    wrongs = []
    for name, answer in program.answers.items():
        cases, expected = program.cases(name)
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
            for engine in ENGINES:
                jobs.append((program, engine, len(module), pool.submit(compare, module, program, engine)))
    failures = []
    for program, engine, size, wrong in jobs:
        failures += wrong.result()
        answers = sum(len(program.cases(it)[0]) for it in program.answers)
        print(f"{program.name} in {engine.__name__}: {size} bytes, {answers} answers, {'wrong' if wrong.result() else 'all right'}")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
