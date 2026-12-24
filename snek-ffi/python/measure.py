"""What a call from Python costs in `snek ffi`'s bindings, and in rust2's if it is there: `measure.py count`, with ffi/copies.c
preloaded, or `measure.py time`. rust2 has all crates in one package, and a prefix for most."""

import ctypes
import sys
import time
from types import SimpleNamespace

import moq_auth
import moq_mux_core
import moq_wire
import slab

is_counting = sys.argv[1] == "count"
# To count, a length that nothing else has, so that each copy of it is one of the payload.
SIZE = 50_021 if is_counting else 1200
payload = bytes([7]) * SIZE


def box(kind, *parts):
    body = b"".join(it if isinstance(it, bytes) else it.to_bytes(4, "big") for it in parts)
    return (8 + len(body)).to_bytes(4, "big") + kind + body


def moof(offset):
    run = box(b"trun", 0x701, 1, offset, 3000, SIZE, 0x0200_0000)
    return box(b"moof", box(b"mfhd", 0, 1), box(b"traf", box(b"tfhd", 0x02_0000, 1), box(b"tfdt", 0, 90_000), run))


def operations(wire, slab, auth, mux):
    lite = wire.Version.LITE07
    group = wire.Message.Group(wire.Group(3, 70_000, 0))
    datagram = wire.Message.Datagram(wire.Datagram(3, None, 90_000, payload))
    group_bytes, datagram_bytes = bytes(wire.write(lite, group)), bytes(wire.write(lite, datagram))
    cache = slab.Cache.new(65536, 64, 1 << 20)
    track = cache.open()
    state = SimpleNamespace(newest=cache.begin(track), pushed=0)

    def push():
        state.pushed += 1
        if state.pushed % 50 == 0:
            state.newest = cache.begin(track)
        assert cache.push(state.newest, payload)

    push()
    fragment = moof(len(moof(0)) + 8) + box(b"mdat", payload)
    unit = b"\0\0\0\1\x65" + payload[5:]
    scale = mux.Timescale.new(90_000)
    video = mux.Track.new(scale, True, mux.Defaults.new(0, 0, 0))
    claims = auth.Claims(root="customer/room", publish=["camera"], subscribe=[""])
    assert len(mux.fragment_frames(fragment, None, video)) == len(mux.annexb_units(unit, True).all) == 1
    return {
        "Read a `GROUP`": lambda: wire.read(lite, wire.Kind.GROUP, group_bytes),
        "Write one": lambda: wire.write(lite, group),
        "Read a datagram": lambda: wire.read(lite, wire.Kind.DATAGRAM, datagram_bytes),
        "Write a datagram": lambda: wire.write(lite, datagram),
        "Put a frame in the cache": push,
        "Get one": lambda: cache.chunk(state.newest, 0),
        "Find the sample of a fragment": lambda: mux.fragment_frames(fragment, None, video),
        "Find an Annex B unit": lambda: mux.annexb_units(unit, True),
        "Rescale a timestamp": lambda: mux.Timestamp.new(90_000, scale).ticks(scale),
        "Authorize a path": lambda: claims.authorize("customer/room"),
    }


class Prefixed:
    """A crate's items in rust2's one package."""

    def __init__(self, module, prefix):
        self.module, self.prefix = module, prefix

    def __getattr__(self, name):
        prefix = self.prefix.title() if name[0].isupper() else self.prefix + "_"
        return getattr(self.module, prefix + name)


bindings = {"`snek ffi`": operations(moq_wire, slab, moq_auth, moq_mux_core)}
try:
    import rattle2_moq as moq
except ImportError:
    pass
else:
    bindings["rust2"] = operations(moq, moq, Prefixed(moq, "auth"), Prefixed(moq, "mux"))


def copies(run):
    library = ctypes.CDLL(None)
    library.copies_reset(SIZE)
    run()
    return str(library.copies_of(1) + library.copies_of(0))


def nanoseconds(runs):
    """The median of several rounds of each, in turn."""
    rounds = [[] for _ in runs]
    for _ in range(9):
        for run, times in zip(runs, rounds):
            start = time.perf_counter_ns()
            for _ in range(20_000):
                run()
            times.append((time.perf_counter_ns() - start) / 20_000)
    return [f"{sorted(times)[4]:.0f} ns" for times in rounds]


print(f"| {'Copies' if is_counting else 'Time'} | {' | '.join(bindings)} |")
print("|---|" + "---:|" * len(bindings))
for name in operations(moq_wire, slab, moq_auth, moq_mux_core):
    runs = [it[name] for it in bindings.values()]
    print(f"| {name} | {' | '.join(map(copies, runs) if is_counting else nanoseconds(runs))} |")
