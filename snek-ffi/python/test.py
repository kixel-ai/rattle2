"""What Python may do with the values, borrows and handles of Rust's, as no recorded call has it: `test.py NAME...`, or all of them.
A test that waits for good ends after LIMIT seconds with where each thread is."""

import copy
import faulthandler
import gc
import os
import pathlib
import random
import sys
import threading
import time

import moq_auth
import moq_mux_core
import moq_track
import moq_wire
import rattle2_spike
import slab
import waits

LIMIT = int(os.environ.get("LIMIT", 40))
THREADS = 8


class Raises:
    """That the block raises this, with a message that has the text."""

    def __init__(self, exception, text):
        self.exception, self.text = exception, text

    def __enter__(self):
        return self

    def __exit__(self, kind, error, trace):
        assert kind is self.exception, f"{kind} and not {self.exception}: {error}"
        assert self.text in str(error), f"{str(error)!r} doesn't say {self.text!r}"
        self.error = error
        return True


def test_spike():
    """The README's function gives what Rattle's interpreter gave."""
    folder = pathlib.Path("rattle/spike/mir")
    cases, answers = ((folder / f"{it}.txt").read_text().splitlines() for it in ("cases", "sum"))
    assert cases and len(cases) == len(answers)
    for case, answer in zip(cases, answers):
        assert rattle2_spike.sum(bytes.fromhex(case)) == int(answer), case
    assert rattle2_spike.sum(b"rattle") == 652


def test_records():
    group = moq_wire.Group(3, key=70_000, frame_start=0)
    assert (group.subscribe, group.key, group.frame_start) == (3, 70_000, 0)
    assert group == moq_wire.Group(3, 70_000, 0) and hash(group) == hash(moq_wire.Group(3, 70_000, 0))
    assert group != (3, 70_000, 0) and (3, 70_000, 0) != group and group != moq_wire.Group(3, 70_000, 1)
    # Of another class with the same fields.
    assert moq_wire.Location(1, 2) != moq_wire.Position(1, 2)
    assert repr(group) == "Group(subscribe=3, key=70000, frame_start=0)"
    assert copy.deepcopy(group) == group
    with Raises(AttributeError, ""):
        group.key = 1
    with Raises(TypeError, "'<' not supported"):
        group < group
    message = moq_wire.Message.Group(group)
    match message:
        case moq_wire.Message.Group(moq_wire.Group(subscribe=3, key=key)):
            assert key == 70_000
        case _:
            raise AssertionError(message)
    assert isinstance(message, moq_wire.Message)
    lite = moq_wire.Version.LITE07
    datagram = moq_wire.Datagram(1, None, 2, b"payload")
    read = moq_wire.read(lite, moq_wire.Kind.DATAGRAM, moq_wire.write(lite, moq_wire.Message.Datagram(datagram)))
    assert read.message == moq_wire.Message.Datagram(datagram) and type(read.message._0.payload) is memoryview
    assert repr(read.message._0).endswith("payload=b'payload')")


def test_errors():
    with Raises(moq_wire.ReadErrorException, "ReadError.Short()") as raised:
        moq_wire.read(moq_wire.Version.LITE07, moq_wire.Kind.GROUP, b"")
    assert raised.error.error == moq_wire.ReadError.Short() and isinstance(raised.error, moq_wire.RustError)
    claims = moq_auth.Claims(root="demo", publish=["a"], subscribe=[])
    with Raises(moq_auth.RefusedException, "ROOT_MISMATCH") as raised:
        claims.authorize("other")
    assert raised.error.error.code is moq_auth.Code.ROOT_MISMATCH
    # The fields of an error are never taken for arguments of its class.
    assert raised.error.args == (raised.error.error,)


def test_arguments():
    read, lite, group = moq_wire.read, moq_wire.Version.LITE07, moq_wire.Kind.GROUP
    with Raises(TypeError, "read() lacks the argument 'bytes'"):
        read(lite, group)
    with Raises(TypeError, "read() takes 3 arguments, not 4"):
        read(lite, group, b"", b"")
    with Raises(TypeError, "read() got the argument 'kind' twice"):
        read(lite, group, kind=group)
    with Raises(TypeError, "read() has no argument 'data'"):
        read(lite, group, data=b"")
    with Raises(TypeError, "read() argument 'kind' must be Kind, not Version"):
        read(lite, lite, b"")
    with Raises(TypeError, "argument 'version' must be Version, not int"):
        read(6, group, b"")
    for wrong in "text", [1, 2], None, 3:
        with Raises(TypeError, "argument 'bytes' must be bytes or memoryview, not"):
            read(lite, group, wrong)
    write = lambda *fields: moq_wire.write(lite, moq_wire.Message.Group(moq_wire.Group(*fields)))
    for wrong in -1, 2**64, 2**200, -(2**200):
        with Raises(OverflowError, "doesn't fit u64"):
            write(wrong, 0, 0)
    with Raises(TypeError, "must be int, not float"):
        write(1.0, 0, 0)
    with Raises(TypeError, "must be Group, not Probe"):
        moq_wire.write(lite, moq_wire.Message.Group(moq_wire.Probe(None, None)))
    # A record whose `__new__` was gone around.
    with Raises(TypeError, "must be a tuple of 3"):
        moq_wire.write(lite, moq_wire.Message.Group(tuple.__new__(moq_wire.Group, (1,))))
    with Raises(TypeError, "must be a list or a tuple, not str"):
        moq_auth.Claims("demo", "camera", []).validate()
    with Raises(UnicodeEncodeError, "surrogates"):
        moq_auth.check_root("\ud800")
    assert moq_auth.Claims("demo", ("camera",), ()).validate() is None
    assert moq_auth.parse_link("peer") is moq_auth.Link.PEER
    with Raises(TypeError, "cannot create 'slab.Cache' instances"):
        slab.Cache()
    with Raises(TypeError, ""):
        type("Other", (slab.Cache,), {})
    with Raises(TypeError, ""):
        slab.Cache.advance(slab.StreamSlab.new(8, 1), 1)


def cache(*frames):
    it = slab.Cache.new(4096, 16, 1 << 20)
    group = it.begin(it.open())
    for frame in frames:
        assert it.push(group, frame)
    return it, group


def test_buffers():
    it, group = cache(b"bytes", memoryview(b"a view")[2:], memoryview(b"cast").cast("b"))
    chunks = [bytes(it.chunk(group, n)) for n in range(3)]
    assert chunks == [b"bytes", b"view", b"cast"], chunks
    first = it.chunk(group, 0)
    assert first.readonly and first == b"bytes" and hash(first) == hash(b"bytes") and first[1:3] == b"yt"
    with Raises(TypeError, "read-only"):
        first[0] = 1
    # A view of Rust's crosses to another value, whole or in part.
    other, there = cache(first, first[1:], first.cast("b"))
    assert [bytes(other.chunk(there, n)) for n in range(3)] == [b"bytes", b"ytes", b"bytes"]
    # What only a copy could cross for, the caller has to copy: memory that may change, that of another package, or with gaps.
    released = memoryview(b"released")
    released.release()
    theirs = moq_wire.write(moq_wire.Version.LITE07, moq_wire.Message.Goaway(""))
    for wrong in bytearray(b"array"), memoryview(bytearray(b"array")).toreadonly(), theirs, first[::2], memoryview(b"gaps")[::2]:
        with Raises(TypeError, "argument 'bytes' may change or has gaps: copy it with bytes()"):
            other.push(there, wrong)
        assert other.push(there, bytes(wrong))
    with Raises(ValueError, "released"):
        other.push(there, released)
    # Rust owns the fields of what it takes and the text of what it gives, so those are copies, and each function says so.
    assert "Rust gets a copy of the text, bytes and lists in `message`." in moq_wire.write.__doc__
    assert "Returns a copy of Rust's text." in moq_wire.join_paths.__doc__ and "copy" not in slab.Cache.push.__doc__
    assert moq_wire.write(moq_wire.Version.LITE07, moq_wire.Message.Group(moq_wire.Group(1, 2, 3))) != b""
    assert it.chunk(group, 9) is None


def test_views():
    it, group = cache(b"first")
    view = it.chunk(group, 0)
    with Raises(slab.BorrowError, "Cache.push(): a handle is already borrowed by what Cache.chunk() returned"):
        it.push(group, b"second")
    # Reading beside it is fine, and a view of the view borrows as long.
    assert it.used() > 0 and it.chunk(group, 0) == b"first"
    part = view[1:]
    view.release()
    with Raises(slab.BorrowError, "Cache.push()"):
        it.push(group, b"second")
    del part
    assert it.push(group, b"second")
    with it.chunk(group, 1) as view:
        assert view == b"second"
    it.trim()
    # The view outlives each name of its cache, whose memory others then ask for.
    view = it.chunk(group, 0)
    del it
    gc.collect()
    others = [cache(b"other")[0] for _ in range(64)]
    assert view == b"first", bytes(view)
    del view
    assert len(others) == 64


def test_writes():
    store = slab.StreamSlab.new(64, 2)
    tail = store.tail(4)
    assert not tail.readonly
    tail[:4] = b"rust"
    # Nothing else may look at the store while Python can write to it.
    with Raises(slab.BorrowError, "StreamSlab.publish(): a handle is already borrowed by what StreamSlab.tail() returned"):
        store.publish(4)
    with Raises(slab.BorrowError, "StreamSlab.allocated(): a handle is borrowed exclusively by what StreamSlab.tail() returned"):
        store.allocated()
    # What may change is never read in place, also through a view that can't.
    for wrong in tail, tail[:4], tail.toreadonly():
        with Raises(TypeError, "copy it with bytes()"):
            slab.store_cases(wrong)
    del wrong
    tail.release()
    piece = store.publish(4)
    assert store.get(piece) == b"rust" and piece.len() == 4
    assert store.release(piece) is None
    for use in piece.len, lambda: store.get(piece), lambda: store.release(piece):
        with Raises(slab.BorrowError, "a handle's value was moved out"):
            use()
    # The view outlives each name of its store.
    tail = store.tail(4)
    del store
    gc.collect()
    others = [slab.StreamSlab.new(64, 2) for _ in range(64)]
    tail[:4] = b"rust"
    assert tail[:4] == b"rust" and len(others) == 64


def test_release():
    """A thread releases a view, and drops what it is of, while a call of another reads the bytes."""
    ops = random.Random(7).randbytes(1 << 13)
    answer = slab.store_cases(ops)
    for _ in range(4):
        store = slab.StreamSlab.new(len(ops), 2)
        piece = store.append_whole(ops)
        assert piece is not None
        view, done = store.get(piece), []

        def run(n):
            if n == 0:
                done.append(slab.store_cases(view))
                return
            time.sleep(0.002)
            view.release()
            while not done:
                try:
                    return store.__exit__(None, None, None)
                except slab.BorrowError:
                    pass

        together(2, run)
        assert done == [answer]


def test_close():
    with slab.Cache.new(4096, 16, 1 << 20) as it:
        group = it.begin(it.open())
        assert it.push(group, b"frame")
        view = it.chunk(group, 0)
        with Raises(slab.BorrowError, "a handle is already borrowed"):
            it.__exit__(None, None, None)
        assert view == b"frame"
        view.release()
    with Raises(slab.BorrowError, "Cache.used(): a handle's value was moved out"):
        it.used()
    it.__exit__(None, None, None)
    gate = waits.Gate.new()
    gate.open()
    guests = [gate.guest() for _ in range(100)]
    assert waits.live() == 100
    for guest in guests[:50]:
        with guest:
            guest.visit()
    assert guests[60].leave() == 0
    assert waits.live() == 49
    del guest, guests
    assert waits.live() == 0


def test_opaque():
    """Two values that only Rust sees inside of never compare as unequal just because they are two instances."""
    ticket = waits.ticket(7)
    assert ticket.number() == 7 and waits.ticket(2**64 - 1).number() == 2**64 - 1
    engine = moq_track.Engine.new(moq_track.Config.new(1 << 16))
    track = engine.open_track(None, 0, True)
    same, _ = moq_track.Event.new_fetch(track, 7).into_fetch()
    for one, other in (ticket, waits.ticket(7)), (track, same), (track, track), ([track], [same]):
        with Raises(TypeError, "can't be compared"):
            one == other
        with Raises(TypeError, "can't be compared"):
            one != other
    with Raises(TypeError, "two of Ticket can't be compared"):
        ticket < ticket
    with Raises(TypeError, "unhashable type"):
        {track: 1}
    assert track != ticket and track != 7 and track is not None and track in [track]


def test_variants():
    """An enum that crosses as an object, as it has one in it."""
    Lead = moq_mux_core.Lead
    span = moq_mux_core.next_unit(b"\0\0\0\1\x65rust", True)
    assert span is not None
    leads = [Lead.new_short(7), Lead.new_carries(span), Lead.new_lacks(9), Lead.new_unreadable()]
    assert [it.which() for it in leads] == [0, 1, 2, 3]
    carried = leads[1].into_carries()
    assert carried is not None and (carried.start(), carried.end()) == (span.start(), span.end()) == (4, 9)
    assert leads[0].into_carries() is None and leads[2].into_lacks() == 9


def test_events():
    engine = moq_track.Engine.new(moq_track.Config.new(1 << 16))
    track = engine.open_track(None, 0, True)
    assert type(track) is moq_track.Track
    event = moq_track.Event.new_fetch(track, 7)
    assert event.which() == 0 and event.into_evicted() is None and event.into_fold() is None
    same, key = event.into_fetch()
    assert type(same) is moq_track.Track and key == 7
    assert moq_track.Event.new_evicted(track, 8).into_evicted()[1] == 8
    assert moq_track.Event.new_fold(track, key).into_fold()[1] == 7
    asked = moq_track.Event.new_asked(track)
    assert type(asked.into_asked()) is moq_track.Track and asked.which() == 3 and event.into_asked() is None
    group = engine.begin(track, 0)
    reader = engine.open_reader(track, None, 2**62, 1 << 20)
    assert engine.poll(reader, 5) == moq_track.Step.Group(0) and engine.poll(reader, 5) == moq_track.Step.Wait()
    assert engine.write(group, b"frame", 0) == moq_track.Taken.All()
    assert engine.pop_woken() == 5 and engine.pop_woken() is None
    assert engine.poll(reader, 5) == moq_track.Step.Chunk(5, 0) and engine.bytes(reader) == b"frame"


def together(count, run):
    """Runs `run(n)` in this many threads, and raises what one of them does."""
    failed = []

    def guarded(n):
        try:
            run(n)
        except BaseException as error:
            failed.append(error)

    threads = [threading.Thread(target=guarded, args=(n,), daemon=True) for n in range(count)]
    for it in threads:
        it.start()
    for it in threads:
        it.join()
    if failed:
        raise failed[0]


def test_contract():
    """An extension refuses the classes of a package that was written for another."""
    with Raises(ImportError, "of different versions"):
        waits._native._register(1)


def test_waits():
    """Two calls and two drops that wait for a thread of Python's, which goes on only once all of them wait."""
    gate = waits.Gate.new()

    def run(n):
        match n:
            case 0 | 1:
                gate.pass_()
            case 2:
                guest = gate.guest()
                del guest
            case 3:
                with gate.guest():
                    pass
            case _:
                while gate.waiting() < 4:
                    pass
                gate.open()

    together(5, run)
    assert waits.live() == 0


def test_not_sync():
    """A value that isn't `Sync` has one user at a time, though its method only reads it. The gate has many."""
    gate, count, refused = waits.Gate.new(), waits.Count.new(), []

    def run(n):
        if n == 0:
            assert count.after(gate) == 0
            return
        while gate.waiting() == 0:
            pass
        with Raises(waits.BorrowError, "already borrowed"):
            count.after(gate)
        refused.append(n)
        while len(refused) < THREADS - 1:
            pass
        gate.open()

    together(THREADS, run)
    assert count.after(gate) == 1


def test_storm():
    """Threads call, read views of, take and close the same handles. A call does all or raises `BorrowError`."""
    gate = waits.Gate.new()
    gate.open()
    payload = bytes(range(256)) * 4
    for _ in range(12):
        it, group = cache(payload)
        guests = [gate.guest() for _ in range(THREADS)]
        visits, start = [[0] * THREADS for _ in range(THREADS)], threading.Barrier(THREADS)

        def run(n):
            order = random.Random(n)
            start.wait()
            for step in range(400):
                which = order.randrange(THREADS)
                try:
                    match order.randrange(8):
                        case 0:
                            view = it.chunk(group, 0)
                            assert view is None or view == payload
                        case 1:
                            assert it.push(group, payload)
                        case 2:
                            it.used()
                        case 3 if step > 300 and n == 0:
                            it.__exit__(None, None, None)
                        case 4 if step > 200:
                            guests[which].__exit__(None, None, None)
                        case 5 if step > 200:
                            guests[which].leave()
                        case 6:
                            guests[which].visits()
                        case _:
                            guests[which].visit()
                            visits[n][which] += 1
                except (slab.BorrowError, waits.BorrowError):
                    pass
                view = None

        together(THREADS, run)
        for which, guest in enumerate(guests):
            try:
                assert guest.visits() == sum(it[which] for it in visits)
            except waits.BorrowError:
                pass
        del guest, guests, it
        assert waits.live() == 0, waits.live()


def test_visits():
    """No call of two threads on one handle is lost."""
    gate = waits.Gate.new()
    gate.open()
    guest, done = gate.guest(), [0] * THREADS

    def run(n):
        for _ in range(4_000):
            try:
                guest.visit()
                done[n] += 1
            except waits.BorrowError:
                pass

    together(THREADS, run)
    assert guest.visits() == sum(done)


if __name__ == "__main__":
    faulthandler.dump_traceback_later(LIMIT, exit=True)
    tests = {name.removeprefix("test_"): it for name, it in list(globals().items()) if name.startswith("test_")}
    for name in sys.argv[1:] or tests:
        tests[name]()
    has_gil = getattr(sys, "_is_gil_enabled", lambda: True)()
    print(f"Python {sys.version.split()[0]} {'with' if has_gil else 'without'} a GIL passes {len(sys.argv[1:] or tests)} tests")
