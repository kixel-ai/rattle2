"""The programs that `mir2wasm` compiles, and what each answers on a line of its cases."""

import struct
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

from engines import F32, I32

RATTLE = Path(__file__).resolve().parents[2]
MODULES = RATTLE / "mir2wasm/modules"
MASK = (1 << 64) - 1


@dataclass(frozen=True)
class Program:
    name: str
    # Whose folder in rattle/ has the cases, and whose MIR `snek` has.
    exports: list[str]
    # By the functions' names in cases.txt.
    answers: dict[str, Callable]

    @property
    def folder(self):
        return RATTLE / self.name / "mir"

    @property
    def module(self):
        """What `just mir2wasm` compiled it to."""
        return MODULES / f"{self.name}.wasm"

    def mir(self):
        return subprocess.run([RATTLE / "snek.sh", "inspect", "mir", self.name], check=True, stdout=subprocess.PIPE).stdout

    def cases(self, name):
        """The inputs of a function, and what the interpreter answered."""
        rows = [it.split(" ") for it in (self.folder / "cases.txt").read_text().splitlines()]
        own = [(bytes.fromhex(it[1]), int(it[2])) for it in rows if it[0] == name]
        assert own, f"{self.name} has no cases of {name}"
        return [list(it) for it in zip(*own)]


def on_slice(function):
    """Calls a function from `&[u8]` to a `u64`."""

    def answer(engine, case):
        [at] = engine.place(case)
        return engine.call(function, at, len(case))

    return answer


class Hash:
    def __init__(self):
        self.value = 0

    def add(self, value):
        product = (self.value ^ value) * 0x100000001B3 & MASK
        self.value = (product << 5 | product >> 59) & MASK

    def samples(self, samples):
        for (it,) in struct.iter_unpack("<I", samples):
            # Which NaN it is may differ from run to run.
            self.add(1 if it & 0x7FFFFFFF > 0x7F800000 else it)


def floats(values):
    return b"".join(struct.pack("<f", it) for it in values)


WEIGHTS = floats(it / 121 for it in range(1, 121))


# The scalars of what `rattle/comb` returns. That of an enum is its variant's index, and its other fields are anything if it
# doesn't have them.
FILTER = ["i64", "f32", "i32"]
FADE = [*FILTER, *FILTER, "i32", "i64", "i64"]
COMB = ["i32", *FADE, "i64", "i64"]


def as_arguments(types, values):
    kinds = {"i64": int, "i32": I32, "f32": F32}
    return [kinds[type](value) for type, value in zip(types, values, strict=True)]


def comb_cases(engine, case):
    """What `rattle/comb/src/cases.rt` does, which the interpreter ran. It has a heap, so we don't compile it."""
    flags, old, new, *words = struct.unpack("<3B6H", case[:15])
    if old > 2 or new > 2:
        return 1
    old_period, new_period, at, n, old_gain, new_gain = words
    samples = case[15:]
    if flags & 2:
        samples = floats(it / 32768 for (it,) in struct.iter_unpack("<h", samples[: len(samples) // 2 * 2]))
    samples = samples[: len(samples) // 4 * 4]
    size = 4 * (at + n - (flags >> 2 & 1))
    buffer = (samples * (size // len(samples) + 1))[:size]
    output = floats([7.0] * (n + 1 - 2 * (flags >> 3 & 1)))
    window, out, buf = engine.place(WEIGHTS, output, buffer)
    has_window = flags & 1
    filters = []
    for period, gain, tapset in ((old_period, old_gain, old), (new_period, new_gain, new)):
        found = engine.call_all("comb::filter", FILTER, period, F32(gain << 16), I32(tapset))
        filters += as_arguments(FILTER, found)
    fade = as_arguments(FADE, engine.call_all("comb::fade", FADE, *filters, I32(has_window), window, 120))
    has_comb, *comb = as_arguments(COMB, engine.call_all("comb::comb", COMB, *fade, at, n))
    if has_comb.value != 1:
        return 3
    hash = Hash()
    hash.add(engine.call("comb::filter_into", buf, len(buffer) // 4, *comb, out, len(output) // 4, result="i32") ^ 1)
    hash.samples(engine.read(out, len(output)))
    hash.add(engine.call("comb::filter_in_place", buf, len(buffer) // 4, *comb, result="i32") ^ 1)
    hash.samples(engine.read(buf, len(buffer)))
    return hash.value


PROGRAMS = [
    Program(
        "spike",
        ["spike::sum_of", "spike::tally"],
        # `sum_of` only calls `sum`.
        {"sum": on_slice("spike::sum_of"), "tally": on_slice("spike::tally")},
    ),
    Program(
        "comb",
        ["comb::filter", "comb::fade", "comb::comb", "comb::filter_in_place", "comb::filter_into"],
        {"comb_cases": comb_cases},
    ),
    Program(
        "varint",
        ["varint::value", "varint::rest", "varint::size", "varint::written"],
        {it: on_slice(f"varint::{it}") for it in ("value", "rest", "size", "written")},
    ),
]
