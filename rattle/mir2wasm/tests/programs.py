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
    # By the name of the file with the interpreter's answers.
    answers: dict[str, Callable]

    @property
    def folder(self):
        return RATTLE / self.name / "mir"

    @property
    def module(self):
        """What `just mir2wasm` compiled it to."""
        return MODULES / f"{self.name}.wasm"

    def mir(self):
        return subprocess.run([RATTLE / "snek.sh", "mir", self.name], check=True, stdout=subprocess.PIPE).stdout

    def cases(self):
        return [bytes.fromhex(it) for it in (self.folder / "cases.txt").read_text().splitlines()]

    def expected(self, name):
        return [int(it) for it in (self.folder / f"{name}.txt").read_text().splitlines()]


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
    # A result of more than one scalar goes to memory that the caller gives.
    results, window, out, buf = engine.place(bytes(176), WEIGHTS, output, buffer)
    engine.call("comb::filter", old_period, F32(old_gain << 16), I32(old), I32(results), result=None)
    engine.call("comb::filter", new_period, F32(new_gain << 16), I32(new), I32(results + 16), result=None)
    # The period, the gain and the tapset. No window has an address of zero.
    filters = [struct.unpack("<QIB3x", engine.read(results + it, 16)) for it in (0, 16)]
    filters = [it for period, gain, tapset in filters for it in (period, F32(gain), I32(tapset))]
    has_window = flags & 1
    engine.call("comb::fade", *filters, I32(has_window), window, 120, I32(results + 32), result=None)
    fade = struct.unpack("<QIB3xQIB3xQQ", engine.read(results + 32, 48))
    if (fade[6] != 0) != has_window:
        return "a window that comes or goes"
    fade = [fade[0], F32(fade[1]), I32(fade[2]), fade[3], F32(fade[4]), I32(fade[5]), I32(has_window), *fade[6:]]
    engine.call("comb::comb", *fade, at, n, I32(results + 80), result=None)
    comb = struct.unpack("<QIB3xQIB3xQQQQ", engine.read(results + 80, 64))
    # The byte of the first tapset tells the missing one apart.
    if comb[2] > 2:
        return 3
    comb = [comb[0], F32(comb[1]), I32(comb[2]), comb[3], F32(comb[4]), I32(comb[5]), I32(has_window), *comb[6:]]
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
