"""What calls from Python cost in `snek ffi`'s bindings, and in rust2's if RUST2 is the folder with those: `measure.py count`, with
ffi/copies.c preloaded, or `measure.py time`. rust2 has all crates in one module, and a prefix for most. Each line starts from Python's own
values and looks at what it gets, so that both do the same: rust2 converts in the call, and here each conversion is one."""

import ctypes
import os
import sys
import time
from types import SimpleNamespace

from rattle2_moq import auth, mux, slab, wire

SIZE = 1200


def box(kind, *parts):
    body = b"".join(it if isinstance(it, bytes) else it.to_bytes(4, "big") for it in parts)
    return (8 + len(body)).to_bytes(4, "big") + kind + body


def fragment(payload):
    def moof(offset):
        run = box(b"trun", 0x701, 1, offset, 3000, len(payload), 0x0200_0000)
        return box(b"moof", box(b"mfhd", 0, 1), box(b"traf", box(b"tfhd", 0x02_0000, 1), box(b"tfdt", 0, 90_000), run))

    return moof(len(moof(0)) + 8) + box(b"mdat", payload)


def pusher(cache, push):
    """Pushes a frame, 50 to a group."""
    track = cache.open()
    state = SimpleNamespace(newest=cache.begin(track), pushed=0)

    def run():
        state.pushed += 1
        if state.pushed % 50 == 0:
            state.newest = cache.begin(track)
        assert push(state.newest)

    run()
    return state, run


def snek(payload, wire, slab, auth, mux):
    """The names of the calls, with what they run."""
    view = wire.Bytes.view
    lite, Kind, Message = wire.Version.LITE07, wire.Kind, wire.Message

    def group():
        return Message.new_group(wire.Group.from_fields(3, 70_000, 0))

    def datagram():
        return Message.new_datagram(wire.Datagram.from_fields(3, None, 90_000, view(payload).clone()))

    group_bytes, datagram_bytes = wire.write(lite, group()).copy(), wire.write(lite, datagram()).copy()

    def read_group():
        it = wire.read(lite, Kind.GROUP, view(group_bytes)).get_message().get_group()
        return it.get_subscribe(), it.get_key(), it.get_frame_start()

    def read_datagram():
        it = wire.read(lite, Kind.DATAGRAM, view(datagram_bytes)).get_message().get_datagram()
        return it.get_subscribe(), it.get_sequence(), it.get_timestamp(), it.get_payload().read()

    def forward(kind, message):
        return wire.write(lite, wire.read(lite, kind, view(message)).into_fields()[0]).read()

    cache = slab.Cache.new(65536, 64, 1 << 20)
    state, push = pusher(cache, lambda group: cache.push(group, slab.Bytes.view(payload)))
    mp4, unit = fragment(payload), b"\0\0\0\1\x65" + payload[5:]
    scale = mux.Timescale.new(90_000)
    video = mux.Track.new(scale, True, mux.Defaults.new(0, 0, 0))
    text = auth.String.view

    def frames():
        frame = mux.fragment_frames(mux.Bytes.view(mp4), None, video).get(0)
        range = frame.get_payload()
        return range.get_start(), range.get_end(), frame.get_at(), frame.get_duration(), frame.get_is_keyframe()

    def units():
        found = mux.annexb_units(mux.Bytes.view(unit), True)
        range = found.get_all().get(0)
        return range.get_start(), range.get_end(), found.get_error()

    def names(*all):
        made = auth.Vec_String.new(len(all))
        for it in all:
            made.push(text(it).clone())
        return made

    claims = auth.Claims.from_fields(text("customer/room").clone(), names("camera"), names(""))

    def authorize():
        granted = claims.clone().authorize(text("customer/room"))
        return granted.get_publish().get(0).copy(), granted.get_subscribe().get(0).copy()

    return {
        "Read a `GROUP`": read_group,
        "Write one": lambda: wire.write(lite, group()).read(),
        "Read one, and write it": lambda: forward(Kind.GROUP, group_bytes),
        "Read a datagram": read_datagram,
        "Write a datagram": lambda: wire.write(lite, datagram()).read(),
        "Read one, and write it again": lambda: forward(Kind.DATAGRAM, datagram_bytes),
        "Put a frame in the cache": push,
        "Get one": lambda: cache.chunk(state.newest, 0).read(),
        "Find the sample of a fragment": frames,
        "Find an Annex B unit": units,
        "Rescale a timestamp": lambda: mux.Timestamp.new(90_000, scale).ticks(scale),
        "Authorize a path": authorize,
    }


def converting(payload, wire, slab, auth, mux):
    """The same calls, where each converts what it takes and gives."""
    lite, Kind, Message = wire.Version.LITE07, wire.Kind, wire.Message

    def group():
        return Message.Group(wire.Group(3, 70_000, 0))

    def datagram():
        return Message.Datagram(wire.Datagram(3, None, 90_000, payload))

    group_bytes, datagram_bytes = bytes(wire.write(lite, group())), bytes(wire.write(lite, datagram()))

    def read_group():
        it = wire.read(lite, Kind.GROUP, group_bytes).message._0
        return it.subscribe, it.key, it.frame_start

    def read_datagram():
        it = wire.read(lite, Kind.DATAGRAM, datagram_bytes).message._0
        return it.subscribe, it.sequence, it.timestamp, it.payload

    cache = slab.Cache.new(65536, 64, 1 << 20)
    state, push = pusher(cache, lambda group: cache.push(group, payload))
    mp4, unit = fragment(payload), b"\0\0\0\1\x65" + payload[5:]
    scale = mux.Timescale.new(90_000)
    video = mux.Track.new(scale, True, mux.Defaults.new(0, 0, 0))
    claims = auth.Claims(root="customer/room", publish=["camera"], subscribe=[""])

    def frames():
        frame = mux.fragment_frames(mp4, None, video)[0]
        return frame.payload.start, frame.payload.end, frame.at, frame.duration, frame.is_keyframe

    def units():
        found = mux.annexb_units(unit, True)
        return found.all[0].start, found.all[0].end, found.error

    def authorize():
        granted = claims.authorize("customer/room")
        return granted.publish[0], granted.subscribe[0]

    return {
        "Read a `GROUP`": read_group,
        "Write one": lambda: wire.write(lite, group()),
        "Read one, and write it": lambda: wire.write(lite, wire.read(lite, Kind.GROUP, group_bytes).message),
        "Read a datagram": read_datagram,
        "Write a datagram": lambda: wire.write(lite, datagram()),
        "Read one, and write it again": lambda: wire.write(lite, wire.read(lite, Kind.DATAGRAM, datagram_bytes).message),
        "Put a frame in the cache": push,
        "Get one": lambda: cache.chunk(state.newest, 0),
        "Find the sample of a fragment": frames,
        "Find an Annex B unit": units,
        "Rescale a timestamp": lambda: mux.Timestamp.new(90_000, scale).ticks(scale),
        "Authorize a path": authorize,
    }


class Prefixed:
    """A crate's items in rust2's one package."""

    def __init__(self, module, prefix):
        self.module, self.prefix = module, prefix

    def __getattr__(self, name):
        prefix = self.prefix.title() if name[0].isupper() else self.prefix + "_"
        return getattr(self.module, prefix + name)


def rust2(folder):
    """Its module, which has the name of our package."""
    is_ours = lambda name: name.split(".")[0] == "rattle2_moq"
    ours = {name: sys.modules.pop(name) for name in list(sys.modules) if is_ours(name)}
    sys.path.insert(0, folder)
    try:
        import rattle2_moq as theirs
    finally:
        sys.path.remove(folder)
        for name in filter(is_ours, list(sys.modules)):
            del sys.modules[name]
        sys.modules.update(ours)
    return theirs


def bindings(payload):
    all = {"`snek ffi`": snek(payload, wire, slab, auth, mux)}
    if folder := os.environ.get("RUST2"):
        moq = rust2(folder)
        all["rust2"] = converting(payload, moq, moq, Prefixed(moq, "auth"), Prefixed(moq, "mux"))
    return all


def copies(run, size):
    library = ctypes.CDLL(None)
    library.copies_reset(size)
    run()
    return str(library.copies_of(1) + library.copies_of(0))


def nanoseconds(runs):
    """The median of several rounds of each, in turn, in CPU time."""
    rounds = [[] for _ in runs]
    for _ in range(9):
        for run, times in zip(runs, rounds):
            start = time.process_time_ns()
            for _ in range(20_000):
                run()
            times.append((time.process_time_ns() - start) / 20_000)
    return [f"{sorted(times)[4]:.0f} ns" for times in rounds]


def table(what, all, measure):
    print(f"| {what} | {' | '.join(all)} |")
    print("|---|" + "---:|" * len(all))
    for name in next(iter(all.values())):
        print(f"| {name} | {' | '.join(measure([it[name] for it in all.values()]))} |")


if __name__ == "__main__":
    if sys.argv[1] == "count":
        # A length that nothing else has, so that each copy of it is one of the payload.
        size = 50_021
        table("Copies", bindings(bytes([7]) * size), lambda runs: [copies(it, size) for it in runs])
    else:
        table("Time", bindings(bytes([7]) * SIZE), nanoseconds)
