"""What Python may do with the values, borrows and handles of Rust's that no recorded call does, and what it may not:
`test.py NAME...`, or all of them. A test that waits for good ends after LIMIT seconds with where each thread is."""

import contextlib
import ctypes
import faulthandler
import gc
import importlib.machinery
import importlib.util
import os
import pathlib
import random
import shutil
import struct
import sys
import tempfile
import threading
import time

import boundary
import moq_wire
import slab
import waits

LIMIT = 40
THREADS = 8
HAS_GIL = getattr(sys, "_is_gil_enabled", lambda: True)()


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


MOVED, HELD, OUTLIVED = "a handle's value was moved out", "a handle is already borrowed", "a borrow is invalid"


def refuses(why, *calls, library=boundary):
    for call in calls:
        with Raises(library.BorrowError, why):
            call()


def journal_of(*all):
    it = boundary.Journal.new()
    for byte in all:
        it.push(byte)
    return it


def bytes_of(data, library=boundary):
    return library.Bytes.view(data).clone()


def text_of(data, library=boundary):
    return library.String.view(data).clone()


def test_readme():
    """What the README shows."""
    assert boundary.hash(boundary.Bytes.view(b"rattle")) == 9569401199


def test_moves():
    journal = journal_of(7)
    assert type(journal.finish()) is int
    refuses(MOVED, journal.finish, journal.bytes, lambda: journal.push(7), lambda: len(boundary.joined(journal, None)))
    # It frees nothing twice, and nothing at all once the value is another's.
    assert journal.free() is None and journal.free() is None
    # A call that is refused takes nothing.
    one, other = journal_of(), journal_of()
    reader = one.reader()
    refuses(HELD, lambda: one.append(other), lambda: other.append(other))
    other.push(7)
    reader.free()
    one.append(other)
    refuses(MOVED, lambda: other.push(7))
    # Bytes, text and lists move as any other does, and end what was lent of them.
    data = bytes_of(b"ab")
    rest, whole = data.read(), data
    refuses("memoryview", lambda: boundary.Event.new_data(data))
    rest.release()
    event = boundary.Event.new_data(data)
    refuses(MOVED, data.read, data.copy, data.clone, data.as_mut, lambda: len(data), lambda: data == whole, lambda: hash(data))
    refuses(MOVED, lambda: boundary.Event.new_data(data), lambda: boundary.hash(data))
    # It isn't that variant, and stays.
    assert event.into_noted() is None and event.which() is boundary.Event_Kind.DATA
    lent = event.get_data()
    assert lent.copy() == b"ab" and event.into_data().copy() == b"ab"
    refuses(MOVED, event.which, event.into_data)
    refuses(OUTLIVED, lent.copy)
    # A clone is another value.
    kind = boundary.Kind.new_tagged(text_of("tag"))
    twin = kind.clone()
    kind.free()
    refuses(MOVED, kind.which)
    assert twin.get_tagged().copy() == "tag"


LARGE = 50_021


class Allocations:
    """Counts what steps allocate: how often, and how often for LARGE items, which any copy of those is."""

    def __init__(self):
        self.library = ctypes.CDLL(os.environ["ALLOCATIONS"])
        self.library.start.argtypes = [ctypes.c_size_t]
        self.library.start.restype = self.library.stop.restype = None
        self.library.count.argtypes = [ctypes.c_int]
        self.library.count.restype = ctypes.c_size_t
        # Where Python has objects of its own `malloc`ed, only the large ones say anything.
        self.is_noisy = os.environ.get("PYTHONMALLOC") == "malloc"
        self.runs = []

    @contextlib.contextmanager
    def __call__(self, count=None, larges=0):
        self.library.start(LARGE)
        try:
            yield
        finally:
            self.library.stop()
        got = self.library.count(1)
        assert got == larges, f"got {got} large allocations, expected {larges}"
        if count is not None:
            self.runs[-1].append((self.library.count(0), count))

    def check(self):
        """Python's own allocator needs another block now and then, but not at the same step of each run."""
        for at, step in enumerate(zip(*self.runs)):
            least = min(got for got, _ in step)
            assert self.is_noisy or least == step[0][1], f"step {at} has {least} allocations, not {step[0][1]}"


def test_stays():
    """What goes from one call into another stays where it is, and costs one handle, as its documentation says."""
    allocates = Allocations()
    for _ in range(4):
        allocates.runs.append([])
        stays(allocates)
    # The first makes what tells of all handles that a borrow has ended.
    del allocates.runs[0]
    allocates.check()


def stays(allocates):
    text, data, numbers = "x" * LARGE, bytes(LARGE), memoryview(struct.pack(f"{LARGE}I", *range(LARGE))).cast("I")
    # The view costs nothing, and the copy a handle and its memory.
    for make in lambda: boundary.String.view(text), lambda: boundary.Bytes.view(data), lambda: boundary.Vec_u32.view(numbers):
        with allocates(0):
            view = make()
        with allocates(2, 1):
            view.clone()
    name, body, levels = text_of(text), bytes_of(data), boundary.Vec_u32.view(numbers).clone()
    samples = boundary.Vec_Sample.new(0)
    # A message of them, through a call of the crate's and back.
    with allocates(1):
        kind = boundary.Kind.new_levels(levels, (1, True))
    with allocates(1):
        message = boundary.Message.from_fields(name, (1, 2, 3, 4), body, samples, kind, None)
    with allocates(0):
        lent = message.get_name(), message.get_body(), message.get_kind().get_levels_levels()
        assert [len(it) for it in lent] == [LARGE] * 3
    # Neither does reading where they lie, a hash or a `==`.
    with allocates(0):
        with lent[1].read() as one, lent[2].read() as other:
            assert one[-1] == 0 and other[-1] == LARGE - 1 and other.nbytes == 4 * LARGE
    with allocates(0):
        assert lent[1] == boundary.Bytes.view(data) and hash(lent[1]) == hash(boundary.Bytes.view(data))
        assert message.get_key() == (1, 2, 3, 4)
    with allocates(3):
        name, body, kind = message.into_parts()
    with allocates(1):
        levels, pair = kind.into_levels()
    assert pair == (1, True) and len(levels) == len(name) == len(body) == LARGE
    # Python's own copies are the caller's to make. Without a GIL, Python has another allocator for those.
    own = int(HAS_GIL)
    with allocates(own, own):
        assert name.copy() == text
    with allocates(own, own):
        assert body.copy() == data
    # Of `moq_wire`'s messages too: what was read is written with one large allocation, for the bytes that come out.
    lite = moq_wire.Version.LITE07
    datagram = moq_wire.Datagram.from_fields(3, None, 4, bytes_of(data, moq_wire))
    written = moq_wire.write(lite, moq_wire.Message.new_datagram(datagram))
    message, _ = moq_wire.read(lite, moq_wire.Kind.DATAGRAM, written).into_fields()
    assert len(message.get_datagram().get_payload()) == LARGE
    with allocates(larges=1):
        again = moq_wire.write(lite, message)
    assert again == written


def test_counts_own_thread():
    """A clone on another thread counts only there, even while this thread is counting."""
    allocates, data = Allocations(), bytes(LARGE)

    def worker(_):
        with allocates(larges=1):
            moq_wire.Bytes.view(data).clone()

    with allocates(larges=0):
        together(1, worker)
    with allocates(larges=1):
        moq_wire.Bytes.view(data).clone()


def test_holds():
    """What a value keeps borrowed is refused to others until that drops, and lives as long."""
    journal = journal_of(7, 8)
    reader = journal.reader()
    refuses("by what another call returned", lambda: journal.push(9), journal.finish, journal.bytes_mut)
    assert journal.bytes().copy() == b"\7\10"
    del reader
    journal.push(9)
    reader = journal.reader()
    refuses(HELD, journal.free)
    assert reader.next() == 7
    rest = reader.rest()
    del reader, journal
    # The borrow of a borrow has its reader stay, and that its journal.
    assert rest.copy() == b"\10\11"
    # As a slip does the bytes that it is made of, and so does its clone.
    data = bytes_of(b"\6day")
    slip = boundary.slip(data)
    twin = slip.clone()
    del slip
    refuses(HELD, data.as_mut)
    assert twin.get_written_to().copy() == b"day"
    # The call that takes it ends the borrow, though Python still has its handle.
    assert type(boundary.slip_number(twin)) is int
    boundary.reverse(data.as_mut())
    assert data.copy() == b"yad\6"

    # A view made from an exporter pins the underlying buffer until the last live use ends.
    for consume in (lambda it: it.free(), boundary.slip_number):
        data = bytes_of(b"\6day")
        slip = boundary.slip(boundary.Bytes.view(data.read()))
        twin = slip.clone()
        slip.free()
        refuses(HELD, data.as_mut)
        assert twin.get_written_to().copy() == b"day"
        consume(twin)
        boundary.reverse(data.as_mut())
        assert data.copy() == b"yad\6"

    data = bytes_of(b"\6day")
    slip = boundary.slip(boundary.Bytes.view(data.read()))
    part = slip.get_written_to()
    slip.free()
    refuses(HELD, data.as_mut)
    assert part.copy() == b"day"
    del part
    boundary.reverse(data.as_mut())


def test_borrows():
    journal = journal_of(7)
    lent = journal.bytes()
    assert type(lent) is boundary.BytesRef and lent.copy() == b"\7"
    assert boundary.hash(lent) == boundary.hash(boundary.Bytes.view(b"\7"))
    journal.push(8)
    refuses(OUTLIVED, lent.copy, lent.read, lent.clone, lambda: boundary.hash(lent), lambda: lent == lent)
    # One lasts for as long as what lent it, which it keeps.
    lent = journal.bytes()
    del journal
    gc.collect()
    others = [journal_of(1, 2) for _ in range(64)]
    assert lent.copy() == b"\7\10" and len(others) == 64
    # What only borrows can't be taken or changed.
    with Raises(TypeError, "cut() argument 'bytes' must be Bytes, not BytesRef"):
        boundary.cut(lent, 1)
    with Raises(TypeError, "must be BytesMut, not Bytes"):
        boundary.reverse(bytes_of(b"ab"))
    # One of a part lasts as long as the whole does.
    shelf = boundary.Shelf.from_fields(journal_of(5), boundary.Column.try_from_u32(3))
    inside = shelf.get_journal()
    lent = inside.bytes()
    assert lent.copy() == b"\5" and shelf.get_column().into_u32() == 3
    shelves = boundary.Vec_Shelf.new(1)
    shelves.push(shelf)
    refuses(OUTLIVED, inside.bytes, lent.copy)
    inside = shelves.get(0).get_journal()
    assert len(shelves) == 1 and inside.bytes().copy() == b"\5"
    for wrong in 1, 2**64 - 1:
        with Raises(IndexError, "Vec_Shelf.get() argument 'index'"):
            shelves.get(wrong)
    shelves.pop()
    refuses(OUTLIVED, inside.bytes)


def test_storage():
    """Both public and opaque Copy records put a 16-byte-aligned u128 inside Value."""
    wide = (1 << 127) + 17
    assert boundary.Wide.from_fields(5, wide).get_number() == wide
    class BadInt(int):
        def __and__(self, other):
            raise AssertionError("int subclass bitwise dispatch")

        def __rshift__(self, other):
            raise AssertionError("int subclass shift dispatch")

    assert boundary.Wide.from_fields(5, BadInt(wide)).get_number() == wide
    assert waits.ticket(1 << 63).number() == 1 << 63
    assert issubclass(boundary.Bytes, boundary.BytesRef)
    with Raises(TypeError, "cannot subclass"):

        class Evil(boundary.BytesRef):
            pass


def test_exports():
    """Only independent readers may re-export, and saving mv.obj can't keep a loan open."""
    data = bytes_of(b"bytes")
    first = data.read()
    exporter = first.obj
    other = memoryview(exporter)
    first.release()
    refuses(HELD, data.as_mut)
    assert bytes(other) == b"bytes"
    other.release()
    with Raises(BufferError, "released"):
        memoryview(exporter)

    place = data.as_mut()
    writer = place.write()
    exporter = writer.obj
    with Raises(BufferError, "writable"):
        memoryview(exporter)
    writer.release()
    with place.write() as again:
        again[0] = 1
    with Raises(BufferError, "released"):
        memoryview(exporter)
    assert len(place) == 5


def test_reads():
    """Python reads and writes numbers where they lie, and nothing changes or moves what it reads."""
    data = bytes_of(b"bytes")
    with data.read() as view:
        assert view.readonly and view == b"bytes" and hash(view) == hash(b"bytes") and view[1:3] == b"yt"
        with Raises(TypeError, "read-only"):
            view[0] = 1
        refuses("or by a memoryview: free() or release() that first", data.as_mut, lambda: boundary.cut(data, 1), data.free)
        # Reading beside it is fine.
        assert data.copy() == b"bytes" and len(data) == 5
        part = view[1:]
    refuses("memoryview", data.as_mut)
    # It outlives each name of its bytes, whose memory others then ask for.
    del data
    gc.collect()
    others = [bytes_of(b"other") for _ in range(64)]
    assert part == b"ytes" and len(others) == 64
    del part

    data = bytes_of(b"bytes")
    place = data.as_mut()
    with place.write() as view:
        view[:4] = b"rust"
        # Nothing else may look at the bytes while Python can write to them.
        refuses("a handle is borrowed exclusively", data.copy, data.read, lambda: len(data))
        refuses(HELD, place.write, lambda: boundary.reverse(place), lambda: len(place))
    assert len(place) == 5
    boundary.reverse(place)
    assert data.copy() == b"stsur"
    refuses(OUTLIVED, place.write, lambda: boundary.reverse(place), lambda: len(place))
    # A list of numbers, of any or of none.
    for numbers in [1, 2**32 - 1], []:
        memory = memoryview(struct.pack(f"{len(numbers)}I", *numbers))
        own = boundary.Vec_u32.view(memory.cast("I") if numbers else memory).clone()
        with own.read() as view:
            assert view.format == "I" and view.itemsize == 4 and view.tolist() == numbers and bytes(view) == bytes(memory)

    # Only the immutable owner reaches the native alignment check.
    for owner in bytes(16), bytearray(16):
        unaligned = memoryview(owner)[1:9].cast("I")
        with Raises(TypeError, "copy it with bytes()"):
            boundary.Vec_u32.view(unaligned)
    assert boundary.Vec_u32.zeroed(2).read().tolist() == [0, 0]


def test_views():
    """A view borrows memory that never changes. Any other has to be copied first."""
    assert boundary.Bytes.view(memoryview(b"a view")[2:]).copy() == b"view"
    data = bytes_of(b"bytes")
    lent = data.read()
    view = boundary.Bytes.view(lent[1:])
    assert view.copy() == b"ytes"
    # The retained slice has an independent export.
    lent.release()
    refuses("memoryview", data.as_mut)
    assert view.copy() == b"ytes"
    del view
    place = data.as_mut()
    writes, theirs = place.write(), bytes_of(b"theirs", slab).read()
    released = memoryview(b"released")
    released.release()
    many = memoryview(bytearray(b"array")).toreadonly(), writes, writes.toreadonly(), theirs, memoryview(b"gaps")[::2]
    for wrong in many:
        with Raises(TypeError, "copy it with bytes()"):
            boundary.Bytes.view(wrong)
        assert boundary.Bytes.view(bytes(wrong)).copy() == bytes(wrong)
    with Raises(TypeError, "isn't of the format I"):
        boundary.Vec_u32.view(b"four")
    with Raises(ValueError, "released"):
        boundary.Bytes.view(released)
    for wrong in bytearray(b"array"), "text", [1, 2], None, 3:
        with Raises(TypeError, "view() argument must be bytes or memoryview, not"):
            boundary.Bytes.view(wrong)
    text = boundary.String.view("n\u00e9")
    assert text.copy() == "n\u00e9" and len(text) == 3
    with Raises(UnicodeEncodeError, "surrogates"):
        boundary.String.view("\ud800")
    with Raises(TypeError, "view() argument must be str, not bytes"):
        boundary.String.view(b"text")


def test_errors():
    with Raises(moq_wire.ReadErrorException, "Short") as raised:
        moq_wire.read(moq_wire.Version.LITE07, moq_wire.Kind.GROUP, moq_wire.Bytes.view(b""))
    assert raised.error.error.which() is moq_wire.ReadError_Kind.SHORT and isinstance(raised.error, moq_wire.RustError)
    # The error is the one argument of its class.
    assert raised.error.args == (raised.error.error,)
    with Raises(boundary.NoCodeException, "Length(3)") as raised:
        boundary.Code.try_from_bytes(boundary.Bytes.view(b"\1\2\3"))
    assert raised.error.error.get_length() == 3
    with Raises(boundary.NoCodeException, "Order") as raised:
        boundary.Code.try_from_array_u8_2((9, 2))
    order = raised.error.error
    assert (order.get_order_low(), order.get_order_high(), order.get_length()) == (9, 2, None)
    assert boundary.Code.try_from_array_u8_2((2, 9)).into_tuple_u8_u8() == (2, 7)


def test_arguments():
    remaining = boundary.remaining
    assert remaining(5, 3, 10) == remaining(5, timeout=10, start=3) == 8
    with Raises(TypeError, "remaining() lacks the argument 'start'"):
        remaining(5)
    with Raises(TypeError, "remaining() takes 3 arguments, not 4"):
        remaining(1, 2, 3, 4)
    with Raises(TypeError, "remaining() got the argument 'now' twice"):
        remaining(1, 2, now=3)
    with Raises(TypeError, "remaining() has no argument 'then'"):
        remaining(1, 2, then=3)
    for wrong in -1, 2**64, 2**200, -(2**200):
        with Raises(OverflowError, "doesn't fit u64"):
            remaining(wrong, 0, 0)
    with Raises(TypeError, "must be int, not float"):
        remaining(1.0, 0, 0)
    with Raises(TypeError, "Journal.push() argument 'byte' must be int, not str"):
        journal_of("a")
    with Raises(TypeError, "Signal.new_at() argument 'value' must be Column, not int"):
        boundary.Signal.new_at(3)
    # An enumeration is never one of another, or its number.
    group = moq_wire.Bytes.view(b"")
    with Raises(TypeError, "read() argument 'version' must be Version, not int"):
        moq_wire.read(6, moq_wire.Kind.GROUP, group)
    with Raises(TypeError, "read() argument 'kind' must be Kind, not Version"):
        moq_wire.read(moq_wire.Version.LITE07, moq_wire.Version.LITE07, group)
    with Raises(TypeError, "cannot create 'slab.Cache' instances"):
        slab.Cache()
    # Two packages never share a value.
    with Raises(TypeError, "must be Bytes or BytesRef, not Bytes"):
        boundary.hash(slab.Bytes.view(b"ab"))
    with Raises(TypeError, ""):
        slab.Cache.advance(slab.StreamSlab.new(8, 1), 1)
    with Raises(AttributeError, ""):
        boundary.Stamp.from_fields(True, 4).day = 1


def test_values():
    Stamp = boundary.Stamp
    one, other = Stamp.from_fields(True, 4), Stamp.from_fields(True, 4)
    assert one == other and not one != other and hash(one) == hash(other) and {one: 1}[other] == 1
    assert one != Stamp.from_fields(True, 5) and one != (True, 4) and one != None
    assert repr(moq_wire.Group.from_fields(3, 70_000, 0)) == "Group { subscribe: 3, key: 70000, frame_start: 0 }"
    ack = boundary.Acked.new(5, 9)
    assert ack == boundary.Acked.new(5, 9) != boundary.Acked.new(5, 8) and hash(ack) == hash(boundary.Acked.new(5, 9))
    numbers = [boundary.Vec_u32.view(memoryview(struct.pack("2I", 1, it)).cast("I")) for it in (2, 3, 2)]
    assert numbers[0] == numbers[2] == numbers[0].clone() != numbers[1] and hash(numbers[0]) == hash(numbers[2])
    assert boundary.Column.try_from_u32(3) is not None
    # The numbers that Rattle's source gives them.
    assert boundary.Refused.SHORT == 3 and boundary.Refused.UNKNOWN == 7 and boundary.Refused(7) is boundary.Refused.UNKNOWN
    with Raises(TypeError, "'<' not supported"):
        one < other
    # An enum without data has its functions, one of whose names is a keyword here.
    gate, Phase = waits.Gate.new(), waits.Phase
    closed = Phase.of(gate)
    gate.open()
    assert closed is Phase.CLOSED and Phase.of(gate=gate) is Phase.OPEN and Phase.OPEN.is_open() and not closed.is_open()
    assert closed.or_(Phase.OPEN) is Phase.OPEN is Phase.or_(Phase.OPEN, closed)
    with Raises(TypeError, "doesn't apply to a 'int' object"):
        Phase.is_open(1)
    with Raises(TypeError, "Phase.or_() argument 'other'"):
        closed.or_(1)
    # What Rust doesn't compare is never told apart by accident, nor by its instance.
    journal, ticket = journal_of(1), waits.ticket(7)
    assert ticket.number() == 7 and waits.ticket(2**64 - 1).number() == 2**64 - 1
    for one, other in (ticket, waits.ticket(7)), (journal, journal), (journal, journal_of(1)), ([journal], [journal_of(1)]):
        with Raises(TypeError, "can't be compared"):
            one == other
        with Raises(TypeError, "can't be compared"):
            one != other
    for it in journal, ticket, boundary.Bytes.view(b"").clone().as_mut():
        with Raises(TypeError, "unhashable type"):
            hash(it)
    assert journal != ticket and journal != 7 and journal is not None and journal in [journal]


def cache(*frames):
    it = slab.Cache.new(4096, 16, 1 << 20)
    group = it.begin(it.open())
    for frame in frames:
        assert it.push(group, slab.Bytes.view(frame))
    return it, group


def test_drops():
    """The last reference drops a value, and with it what it keeps, unless a call took it."""
    gate = waits.Gate.new()
    gate.open()
    guests = [gate.guest() for _ in range(100)]
    assert waits.live() == 100
    for guest in guests[:50]:
        guest.visit()
        guest.free()
        guest.free()
    refuses(MOVED, guest.visits, library=waits)
    assert guests[60].leave() == 0 and waits.live() == 49
    del guest, guests
    assert waits.live() == 0


def until(ready):
    """Asks until it is so. Each time, it lets another thread go first, which may be the one that makes it so."""
    while not ready():
        time.sleep(0)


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


def test_release():
    """A thread releases a view, and drops what it is of, while a call of another reads the bytes."""
    ops = random.Random(7).randbytes(1 << 13)
    answer = slab.store_cases(slab.Bytes.view(ops))
    for _ in range(4):
        data, done = bytes_of(ops, slab), []
        view = data.read()
        lent = slab.Bytes.view(view)

        def run(n):
            nonlocal lent
            if n == 0:
                done.append(slab.store_cases(lent))
                return
            time.sleep(0.002)
            view.release()
            lent = None
            while not done:
                try:
                    return data.free()
                except slab.BorrowError:
                    pass

        together(2, run)
        assert done == [answer]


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
                gate.guest().free()
            case _:
                until(lambda: gate.waiting() >= 4)
                gate.open()

    together(5, run)
    assert waits.live() == 0


def test_shares():
    """Any number of calls may read a value that keeps a borrow, also at once. One that changes or frees it has it alone."""
    numbers = memoryview(struct.pack("3N", 5, 6, 7)).cast("Q")
    own = waits.Vec_usize.view(numbers).clone()
    one, other = waits.exporter(own, 1), waits.exporter(waits.Vec_usize.view(numbers), 2)
    assert waits.is_level(one, one) and waits.is_level(one, other)
    assert one.next() == 5 and not waits.is_level(one, other)
    gate = waits.Gate.new()

    def run(n):
        if n < THREADS - 1:
            assert one.left(gate) == 2
            return
        until(lambda: gate.waiting() >= THREADS - 1)
        assert one.get_type() == 1 and one.get_items().read().tolist() == [6, 7]
        refuses(HELD, one.next, one.free, own.free, library=waits)
        gate.open()

    together(THREADS, run)
    assert [one.next(), one.next(), one.next()] == [6, 7, None]
    one.free()
    refuses(MOVED, one.next, library=waits)
    own.free()
    assert waits.below(3).read().tolist() == [0, -1, -2]


def test_steps():
    """While threads step through a value that keeps a borrow, nothing changes what lent it, and no step is lost."""
    rounds = 200
    journal = journal_of(*(n % 251 for n in range(rounds)))
    reader, seen = journal.reader(), []

    def run(n):
        if n % 2:
            for _ in range(rounds):
                refuses(HELD, lambda: journal.push(1))
            return
        while True:
            try:
                step = reader.next()
            except boundary.BorrowError:
                continue
            if step is None:
                break
            seen.append(step)

    together(THREADS, run)
    assert sorted(seen) == sorted(n % 251 for n in range(rounds))


def test_not_sync():
    """A value that isn't `Sync` has one user at a time, though its method only reads it. The gate has many."""
    gate, count, refused = waits.Gate.new(), waits.Count.new(), []

    def run(n):
        if n == 0:
            assert count.after(gate) == 0
            return
        until(gate.waiting)
        refuses("already borrowed", lambda: count.after(gate), library=waits)
        refused.append(n)
        until(lambda: len(refused) >= THREADS - 1)
        gate.open()

    together(THREADS, run)
    assert count.after(gate) == 1


def test_storm():
    """Threads call, read, take and free the same handles. A call does all or raises `BorrowError`."""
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
                    match order.randrange(9):
                        case 0:
                            lent = it.chunk(group, 0)
                            assert lent is None or lent.copy() == payload
                        case 1:
                            assert it.push(group, slab.Bytes.view(payload))
                        case 2:
                            it.used()
                        case 3 if step > 300 and n == 0:
                            it.free()
                        case 4 if step > 200:
                            guests[which].free()
                        case 5 if step > 200:
                            guests[which].leave()
                        case 6:
                            guests[which].visits()
                        case 7:
                            lent = it.chunk(group, 0)
                            with lent.read() as view:
                                assert view == payload
                        case _:
                            guests[which].visit()
                            visits[n][which] += 1
                except (slab.BorrowError, waits.BorrowError):
                    pass
                lent = None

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


def test_imports():
    """Threads run the same extension at once, past the lock of `import`. Each class is made once, and all of its module are whole."""
    suffixes = tuple(importlib.machinery.EXTENSION_SUFFIXES)
    [library] = (it for it in pathlib.Path(boundary.__path__[0]).glob("_native.*") if it.name.endswith(suffixes))
    # Windows keeps the file of a library for as long as a process has it.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=os.name == "nt") as folder:
        for turn in range(12):
            # Another file has classes of its own, which nothing made yet.
            path = pathlib.Path(folder, f"{turn}{library.suffix}")
            shutil.copyfile(library, path)
            start, modules = threading.Barrier(THREADS), [None] * THREADS

            def run(n):
                loader = importlib.machinery.ExtensionFileLoader("boundary._native", str(path))
                module = importlib.util.module_from_spec(importlib.util.spec_from_file_location(loader.name, path, loader=loader))
                start.wait()
                loader.exec_module(module)
                modules[n] = module
                # What each kind of class has as its data: an owned value, a borrow of it, one to change, a memoryview's and a plain one.
                for byte in range(20):
                    own = module.Bytes.view(bytes([byte, n])).clone()
                    with own.as_mut().write() as view:
                        view[1] = byte
                    lent = own.view(own.read())
                    assert type(lent) is module.BytesRef and lent.copy() == bytes([byte, byte]) == own.copy()
                    stamp = module.Stamp.from_fields(True, byte)
                    assert type(stamp) is module.Stamp and stamp == module.Stamp.from_fields(True, byte)
                    assert module.Event_Kind(module.Event_Kind.DATA.value) is module.Event_Kind.DATA

            together(THREADS, run)
            for name, it in vars(modules[0]).items():
                if isinstance(it, type):
                    assert all(getattr(module, name) is it for module in modules), f"{name} was made twice"


if __name__ == "__main__":
    tests = {name.removeprefix("test_"): it for name, it in list(globals().items()) if name.startswith("test_")}
    took = {}
    for name in sys.argv[1:] or tests:
        # It starts anew for each, so that none ends for the time that others took.
        faulthandler.dump_traceback_later(LIMIT, exit=True)
        start = time.monotonic()
        try:
            tests[name]()
        except Exception:
            print(f"{name} fails", file=sys.stderr)
            raise
        took[name] = time.monotonic() - start
    slowest = max(took, key=took.get)
    kind = f"Python {sys.version.split()[0]} {'with' if HAS_GIL else 'without'} a GIL"
    print(f"{kind} passes {len(took)} tests in {sum(took.values()):.2f} s, of which {slowest} took {took[slowest]:.2f} s")
