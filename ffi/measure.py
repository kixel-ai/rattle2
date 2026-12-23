"""What a call from Python costs: `measure.py count`, with `copies.c` preloaded, or `measure.py time`."""

import ctypes
import sys
import time

import rattle2_moq as moq

LITE07, SIZE = moq.Version.LITE07, 1200
is_counting = sys.argv[1] == "count"
if is_counting:
    # A length that nothing else has, so that each copy of it is one of the payload.
    SIZE = 50_021
payload = bytes([7]) * SIZE
group = moq.Message.Group(moq.Group(3, 70_000, 0))
datagram = moq.Message.Datagram(moq.Datagram(3, None, 90_000, payload))
group_bytes, datagram_bytes = bytes(moq.write(LITE07, group)), bytes(moq.write(LITE07, datagram))

cache = moq.Cache.new(65536, 64, 1 << 20)
track = cache.open()
newest = cache.begin(track)
pushed = 0


def push():
    global newest, pushed
    pushed += 1
    if pushed % 50 == 0:
        newest = cache.begin(track)
    assert cache.push(newest, payload)


push()
operations = {
    "read GROUP": lambda: moq.read(LITE07, moq.Kind.GROUP, group_bytes),
    "write GROUP": lambda: moq.write(LITE07, group),
    "read datagram": lambda: moq.read(LITE07, moq.Kind.DATAGRAM, datagram_bytes),
    "write datagram": lambda: moq.write(LITE07, datagram),
    "push frame": push,
    "read frame": lambda: cache.chunk(newest, 0),
    "read frame, copied": lambda: bytes(cache.chunk(newest, 0)),
}
for name, run in operations.items():
    if is_counting:
        library = ctypes.CDLL(None)
        library.copies_reset(SIZE)
        run()
        print(f"| {name} | {library.copies_of(1)} | {library.copies_of(0)} |")
        continue
    rounds = []
    for _ in range(7):
        start = time.perf_counter_ns()
        for _ in range(50_000):
            run()
        rounds.append((time.perf_counter_ns() - start) / 50_000)
    print(f"Python | {name} | {round(sorted(rounds)[3])}")
