"""test.py PROGRAM (--gives-rights-up | --keeps-rights) WORKERS

Runs `native_relay` over loopback, and compares each byte that arrives with what was sent. The
peers are wire.py's, which shares no code with the relay."""

import asyncio
import random
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(Path(__file__).parent.parent / "lockdown"))
from capable import as_root  # noqa: E402
from wire import Peer, ANSWER, PART, REQUEST, STOP, STREAM, datagram, end, group, record, start, subscribe, varint  # noqa: E402

NAME = "live/room", "run-1"


def payload(track, key, size):
    """Bytes that say whose they are, so none passes for another's."""
    return random.Random(f"{track} {key}").randbytes(size)


async def publisher(port, path, epoch=1):
    peer = await Peer.connect(port)
    peer.writer.write(start(path, NAME[1], epoch))
    return peer


async def reader(port, path, track="video", is_datagrams=False, reads=True):
    """Announcing and subscribing take different ways, so ask until the relay knows the broadcast."""
    peer = await Peer.connect(port)
    if is_datagrams:
        await peer.udp()
    for id in range(1, 1000):
        if await peer.subscribe(id, path, NAME[1], track, is_datagrams):
            peer.id = id
            return peer
        await asyncio.sleep(0.01)
    raise AssertionError(f"nobody has {path}")


async def many(port, _):
    """8 publishers with 2 tracks each, and 24 readers of 4 of those. Each group arrives, once, in order, and whole."""
    paths = [f"live/{it}" for it in range(8)]
    publishers = [await publisher(port, path) for path in paths]
    tracks = [(paths[it % 8], ["video", "audio"][it // 8]) for it in range(16)]
    for path in paths:
        await (await reader(port, path)).close()
    readers = []
    for number in range(24):
        peer = await reader(port, *tracks[number % 16])
        peer.has = {peer.id: tracks[number % 16]}
        for more in range(1, 4):
            name = tracks[(number + 5 * more) % 16]
            assert await peer.subscribe(1000 + more, name[0], NAME[1], name[1])
            peer.has[1000 + more] = name
        readers.append(peer)
    sizes = [0, 1, 100, 5000, 16384, 16385, 40000, 65500, 65536, 200000, 262000]
    count = 120
    for key in range(count):
        for name in tracks:
            peer = publishers[paths.index(name[0])]
            id = await peer.publishes(name[0], NAME[1], name[1], False)
            frames = payload(name, key, random.Random(f"{name}{key}").choice(sizes))
            cuts = list(range(0, len(frames), 30000)) or [0]
            for number, cut in enumerate(cuts):
                peer.writer.write(group(id, 7 * key, frames[cut : cut + 30000], number, cut == cuts[-1]))
            await peer.writer.drain()
        # A track keeps 16 groups, so nobody may be further behind.
        if key % 8 == 7:
            for peer in readers:
                await peer.until(lambda: all(len(peer.groups.get(id, [])) == key + 1 for id in peer.has))
    for peer in readers:
        for id, name in peer.has.items():
            for key, (got, frames) in enumerate(peer.groups[id]):
                size = random.Random(f"{name}{key}").choice(sizes)
                assert got == 7 * key and frames == payload(name, key, size), f"group {key} of {name}"
    for peer in publishers + readers:
        await peer.close()
    return f"{sum(len(it) for peer in readers for it in peer.groups.values())} groups"


async def datagrams(port, _):
    source = await publisher(port, NAME[0])
    await source.udp()
    readers = [await reader(port, NAME[0], "position", True) for _ in range(20)]
    id = await source.publishes(*NAME, "position", True)
    # The longest that fits with the reader's header, which is as long as ours here.
    for key in range(400):
        source.send_datagram(datagram(id, key, payload("position", key, key * 3 % 1190)))
        if key % 8 == 7:
            for peer in readers:
                await peer.until(lambda: len(peer.datagrams.get(peer.id, [])) == key + 1)
    for peer in readers:
        expected = [(key, payload("position", key, key * 3 % 1190)) for key in range(400)]
        assert peer.datagrams[peer.id] == expected
    # One from a stranger, and one of a track that isn't there, change nothing.
    stranger = await Peer.connect(port)
    await stranger.udp()
    stranger.send_datagram(datagram(id, 1, b"forged"))
    source.send_datagram(datagram(id + 99, 1, b"no track"))
    source.send_datagram(datagram(id, 1000, b"last"))
    for peer in readers:
        await peer.until(lambda: peer.datagrams[peer.id][-1] == (1000, b"last"))
        assert len(peer.datagrams[peer.id]) == 401
    for peer in [source, stranger, *readers]:
        await peer.close()
    return f"{401 * len(readers)} datagrams"


def memory(process):
    lines = Path(f"/proc/{process.pid}/status").read_text().splitlines()
    return next(int(line.split()[1]) // 1024 for line in lines if line.startswith("VmRSS"))


async def locked(port, process):
    """Each thread gave up what the relay started with. Only Rattle says that it did so before it heard of a peer."""
    await (await publisher(port, NAME[0])).close()
    # The main thread and the workers, of which some may still have to start.
    while len(threads := list(Path(f"/proc/{process.pid}/task").glob("*/status"))) < int(process.args[2]) + 1:
        await asyncio.sleep(0.01)
    threads = [it.read_text() for it in threads]
    for it in threads:
        has = dict(line.split(":\t") for line in it.splitlines() if line.startswith(("Cap", "NoNewPrivs")))
        assert has["NoNewPrivs"] == "1" and {has[it] for it in ("CapInh", "CapPrm", "CapEff")} == {"0" * 16}, has
    return f"{len(threads)} threads"


async def slow(port, process):
    """One reader that doesn't read costs the others nothing, and the relay no more memory. Later it gets what is new."""
    source = await publisher(port, NAME[0])
    fast = await reader(port, NAME[0])
    lazy = await reader(port, NAME[0])
    lazy.task.cancel()
    await asyncio.sleep(0)
    id = await source.publishes(*NAME, "video", False)
    count, size = 3000, 60000
    levels = []
    for key in range(count):
        source.writer.write(group(id, key, payload("slow", key % 10, size)))
        if key % 8 == 7:
            await source.writer.drain()
            await fast.until(lambda: len(fast.groups.get(fast.id, [])) == key + 1)
        if key % 1000 == 999:
            levels.append(memory(process))
    assert [key for key, _ in fast.groups[fast.id]] == list(range(count))
    lazy.task = asyncio.create_task(lazy.run())
    await lazy.until(lambda: lazy.groups.get(lazy.id) and lazy.groups[lazy.id][-1][0] == count - 1)
    keys = [key for key, _ in lazy.groups[lazy.id]]
    assert keys == sorted(set(keys)) and len(keys) < count, "a slow reader gets each group once, and not all"
    assert all(frames == payload("slow", key % 10, size) for key, frames in lazy.groups[lazy.id])
    assert levels[-1] <= levels[0] + 16, f"memory grew: {levels}"
    for peer in (source, fast, lazy):
        await peer.close()
    return f"{len(keys)} of {count} groups for the slow reader, {levels[-1]} MiB"


async def leaves(port, _):
    """Peers that go away in the middle of a message, or of a group that they get."""
    source = await publisher(port, NAME[0])
    stays = await reader(port, NAME[0])
    id = await source.publishes(*NAME, "video", False)
    for key in range(20):
        # A publisher of another broadcast stops in its group.
        other = await publisher(port, "live/other", key + 1)
        watcher = await reader(port, "live/other")
        theirs = await other.publishes("live/other", NAME[1], "video", False)
        other.writer.write(group(theirs, 1, b"first part", is_last=False))
        whole = group(theirs, 1, bytes(50000), 1)
        other.writer.write(whole[: random.Random(key).randrange(1, len(whole))])
        await other.close()
        await watcher.until(lambda: watcher.answers[watcher.id][-1] == b"")
        assert watcher.id not in watcher.groups, "a part of a group came through"
        # A reader stops in the middle of what it gets, or ends its subscription there.
        big = payload("big", key, 250000)
        halves = [await reader(port, NAME[0]), await reader(port, NAME[0])]
        for part in range(0, 5):
            source.writer.write(group(id, key, big[part * 50000 : (part + 1) * 50000], part, part == 4))
        halves[0].writer.transport.abort()
        halves[1].writer.write(record(STOP, varint(halves[1].id)))
        await stays.until(lambda: len(stays.groups.get(stays.id, [])) == key + 1)
        assert stays.groups[stays.id][-1] == (key, big)
        assert await halves[1].subscribe(5000, *NAME, "video"), "the connection still works"
        # It started with the newest group of the time, which may be the last round's.
        assert all(it in [(key, big), (key - 1, payload("big", key - 1, 250000))] for it in halves[1].groups.get(halves[1].id, []))
        for peer in (halves[1], watcher):
            await peer.close()
    # Once the publisher is gone, its broadcast is too, until another has it.
    await source.close()
    await stays.until(lambda: stays.answers[stays.id][-1] == b"")
    asker = await Peer.connect(port)
    assert not await asker.subscribe(1, *NAME, "video")
    again = await publisher(port, NAME[0], 2)
    heir = await reader(port, NAME[0])
    again.writer.write(group(await again.publishes(*NAME, "video", False), 5, b"new"))
    await heir.until(lambda: heir.groups.get(heir.id) == [(5, b"new")])
    again.writer.write(end(0))
    for peer in (stays, asker, again, heir):
        await peer.close()
    return "20 rounds"


async def hostile(port, _):
    """What no peer may send ends its connection, and nothing else."""
    source = await publisher(port, NAME[0])
    stays = await reader(port, NAME[0])
    id = await source.publishes(*NAME, "video", False)
    good = [start("a", "b"), subscribe(1, "a", "b", "c"), group(id, 1, b"xyz"), subscribe(2, "a", "b", "c", True), end(0)]
    bad = [
        b"\xff\xff\xff\xff", b"\0\1\0\1", b"\0\0\0\0", record(9, b""), record(STREAM, b""), record(PART, b""),
        record(REQUEST, b""), record(ANSWER, b""), record(STOP, b""), record(4, b"\0"), record(4, b"\0\1\2"),
        group(id, 1, b"another's track"), group(1 << 40, 1, b""), end(7), start("a", "b") + end(0) + end(0),
        subscribe(1, "a", "b", "c") * 2, subscribe(1, "a", "b", "c") + record(STOP, b"\1") + subscribe(1, "a", "b", "d"),
        start("a//b", "b"), subscribe(1, "a", "", "c"), subscribe(1, "p" * 5000, "b", "c"),
        record(STREAM, varint(3) + varint(5) + varint(0)), subscribe(1, "a", "b", "c")[:-1] + b"\1",
    ]  # fmt: skip
    # Each good one cut short, with a length that fits.
    for whole in good:
        bad += [(cut - 4).to_bytes(4, "big") + whole[4:cut] for cut in range(5, len(whole)) if whole is not good[2]]
    for data in bad:
        peer = await Peer.connect(port)
        peer.writer.write(data)
        try:
            await peer.until(lambda: peer.is_closed, 5)
        except TimeoutError:
            raise AssertionError(f"the relay took {data[:80]}") from None
        await peer.close()
    # Noise either ends it or waits for more.
    noise = random.Random(1)
    for _ in range(300):
        peer = await Peer.connect(port)
        body = noise.choice(good)[4:]
        body = bytes(it if noise.random() > 0.1 else noise.randrange(256) for it in body)
        peer.writer.write(len(body).to_bytes(4, "big") + body + noise.randbytes(noise.randrange(60)))
        await peer.writer.drain()
        await peer.close()
    source.writer.write(group(id, 1, b"still here"))
    await stays.until(lambda: stays.groups.get(stays.id) == [(1, b"still here")])
    for peer in (source, stays):
        await peer.close()
    return f"{len(bad)} refused, 300 of noise"


def all_open(peer, ids):
    """Whether the relay took these subscriptions. `reader` may have tried others before its publisher was known."""
    return all(peer.answers.get(id, [b""])[0] for id in ids)


async def limits(port, process):
    """A peer that wants more than its share loses its connection, or the group that is too large."""
    source = await publisher(port, NAME[0])
    greedy = await reader(port, NAME[0])
    for id in range(5000, 5000 + 1023):
        greedy.writer.write(subscribe(id, *NAME, "video"))
    await greedy.until(lambda: all_open(greedy, range(5000, 5000 + 1023)))
    greedy.writer.write(subscribe(9999, *NAME, "video"))
    await greedy.until(lambda: greedy.is_closed)
    claims = await publisher(port, "live/0")
    for key in range(1, 1024):
        claims.writer.write(start(f"live/{key}", NAME[1]))
    # All of these are known.
    last = await reader(port, "live/1023")
    claims.writer.write(start("live/1024", NAME[1]))
    await claims.until(lambda: claims.is_closed)

    stays = await reader(port, NAME[0])
    id = await source.publishes(*NAME, "video", False)
    part = payload("limits", 0, 50000)
    before = memory(process)
    # The first is too large to forward, and the second would never end.
    for number in range(6):
        source.writer.write(group(id, 1, part, number, number == 5))
    for number in range(2400):
        source.writer.write(group(id, 2, part, number, False))
        await source.writer.drain()
    source.writer.write(group(id, 3, b"small enough"))
    await stays.until(lambda: stays.groups.get(stays.id))
    assert stays.groups[stays.id] == [(3, b"small enough")]
    grown = memory(process) - before
    assert grown <= 64 + 32, f"the relay grew by {grown} MiB"
    for peer in (source, greedy, claims, last, stays):
        await peer.close()
    return f"120 MB of one group cost {grown} MiB"


LARGE = payload("large", 0, 250000)


def write_large(peer, id, key):
    """One group in five parts."""
    for part in range(5):
        peer.writer.write(group(id, key, LARGE[part * 50000 : (part + 1) * 50000], part, part == 4))


async def ends(port, _):
    """What is over makes room: tracks whose publisher left, and those that a publisher declines, which ends no other."""
    # 80 MB in all, of which a worker holds 64.
    for round in range(20):
        source = await publisher(port, NAME[0], round + 1)
        guest = await reader(port, NAME[0])
        id = await source.publishes(*NAME, "video", False)
        for key in range(16):
            write_large(source, id, key)
            await source.writer.drain()
            await guest.until(lambda: len(guest.groups.get(guest.id, [])) == key + 1)
        assert guest.groups[guest.id][-1] == (15, LARGE)
        await source.close()
        await guest.until(lambda: guest.answers[guest.id][-1] == b"")
        await guest.close()
    # The relay's ID for the declined track is also the ID of a subscription that the same peer has.
    source = await publisher(port, NAME[0], 100)
    both = await publisher(port, "live/both")
    asker = await reader(port, "live/both")
    id = await both.publishes("live/both", NAME[1], "video", False)
    assert await both.subscribe(id, *NAME, "video")
    both.writer.write(record(ANSWER, varint(id)))
    await asker.until(lambda: asker.answers[asker.id][-1] == b"")
    assert not await asker.subscribe(5000, "live/both", NAME[1], "video")
    source.writer.write(group(await source.publishes(*NAME, "video", False), 1, b"other"))
    await both.until(lambda: both.groups.get(id) == [(1, b"other")])
    for peer in (source, both, asker):
        await peer.close()
    return "80 MB of tracks that ended"


async def crowd(port, _):
    """A reader of many tracks costs neither their publisher its connection, nor others the room, though it stops reading."""
    source = await publisher(port, NAME[0])
    fast = await reader(port, NAME[0])
    lazy = await reader(port, NAME[0], "0")
    names = [f"{it} {'x' * 300}" for it in range(400)]
    lazy.writer.write(b"".join(subscribe(5000 + it, *NAME, name) for it, name in enumerate(names)))
    await lazy.until(lambda: all_open(lazy, range(5000, 5000 + 400)))
    ids = [await source.publishes(*NAME, name, False) for name in names]
    lazy.task.cancel()
    await asyncio.sleep(0)
    # A large group for each, which only a reader could still hold after 16 small ones. Those come together, for a track
    # whose newest group is small and between large ones keeps all of their slab.
    for first in range(0, 400, 100):
        for id in ids[first : first + 100]:
            write_large(source, id, 0)
            await source.writer.drain()
        for key in range(1, 17):
            for id in ids[first : first + 100]:
                source.writer.write(group(id, key, b"small"))
        await source.writer.drain()
    id = await source.publishes(*NAME, "video", False)
    for key in range(50):
        write_large(source, id, key)
        await fast.until(lambda: len(fast.groups.get(fast.id, [])) == key + 1)
    lazy.task = asyncio.create_task(lazy.run())
    await lazy.until(lambda: all(lazy.groups.get(5000 + it, [(0, b"")])[-1] == (16, b"small") for it in range(400)))
    for peer in (source, fast, lazy):
        await peer.close()
    return "400 tracks for a reader that stops"


async def run(program, rights, workers):
    first = {"--gives-rights-up": [locked], "--keeps-rights": []}[rights]
    for case in (*first, many, datagrams, slow, leaves, hostile, limits, ends, crowd):
        with subprocess.Popen([program, "0", str(workers)], preexec_fn=as_root, stdout=subprocess.PIPE, text=True) as process:
            try:
                port = int(process.stdout.readline().split(":")[2].split()[0])
                said = await asyncio.wait_for(case(port, process), 120)
                assert process.poll() is None, f"the relay exited with {process.returncode}"
                print(f"{workers:2} workers, {case.__name__}: {said}", flush=True)
            finally:
                process.kill()


asyncio.run(run(sys.argv[1], sys.argv[2], int(sys.argv[3])))
