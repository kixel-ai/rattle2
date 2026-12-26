"""Prints the inputs that the interpreter and the translation both run, each as a line of hexadecimal.

A line is a byte of flags (1 a window, 2 audio and not any floats, 4 a sample too few in the buffer and 8 in the output),
the tapsets, little-endian words for the periods, `at`, `n` and the upper halves of the gains' bits, and then the samples.
"""

import random
import struct
from pathlib import Path

random.seed(1)
# 62.5 ms of music at 48 kHz: the left channel of testvector11.dec, from RFC 8251's test vectors for Opus, from 9.1875 s.
CLIP = Path(__file__).with_name("clip.s16le").read_bytes()
WINDOW, AUDIO, SHORT_BUFFER, SHORT_OUTPUT = 1, 2, 4, 8


def show(flags, tapsets, periods, at, n, gains, samples, *keep):
    halves = [struct.unpack("<I", struct.pack("<f", it))[0] >> 16 for it in gains]
    print((bytes([flags, *tapsets]) + struct.pack("<6H", *periods, at, n, *halves) + samples).hex(), *keep)


def clip(count):
    start = random.randrange(len(CLIP) // 2 - count + 1)
    return CLIP[2 * start : 2 * (start + count)]


def at_least(periods):
    return max(15, *periods) + 2


# Where a condition only just holds, or doesn't.
for window, n in [(0, 0), (0, 1), (1, 119), (1, 120), (1, 121)]:
    for at in (17, 16, 1):
        show(window | AUDIO, (0, 1), (15, 0), at, n, (0.5, 0.75), clip(140), "keep")
for flags in (SHORT_BUFFER, SHORT_OUTPUT, SHORT_BUFFER | SHORT_OUTPUT):
    show(flags | AUDIO, (1, 0), (20, 30), 32, 20, (0.5, 0.5), clip(52), "keep")
show(AUDIO, (3, 0), (20, 30), 32, 20, (0.5, 0.5), clip(52), "keep")
show(AUDIO, (0, 3), (20, 30), 32, 20, (0.5, 0.5), clip(52), "keep")
# With and without each gain, and with nothing to fade.
for window in (0, WINDOW):
    for gains in [(0.0, 0.0), (-0.0, 0.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5), (float("nan"), 0.5), (0.5, float("inf"))]:
        for tapsets, periods in [((1, 1), (40, 40)), ((1, 2), (40, 40)), ((1, 1), (40, 41)), ((0, 0), (0, 15))]:
            show(window | AUDIO, tapsets, periods, at_least(periods), 125, gains, clip(100))

for case in range(110):
    flags = random.choice([0, WINDOW, WINDOW]) | random.choice([0, AUDIO])
    longest = 1022 if case % 10 == 0 else 100
    periods = [random.randrange(longest + 1) for _ in range(2)]
    at = at_least(periods) + random.choice([0, 0, random.randrange(20)])
    n = random.randrange(120, 260)
    gains = [random.choice([-1, 1]) * random.random() for _ in range(2)]
    tapsets = [random.randrange(3) for _ in range(2)]
    samples = clip(min(at + n, 700)) if flags & AUDIO else random.randbytes(random.randrange(40, 600))
    show(flags, tapsets, periods, at, n, gains, samples)
