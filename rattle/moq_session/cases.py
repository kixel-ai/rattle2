"""Prints inputs, each as hexadecimal, for the functions of `cases.rt`, `announcing.rt`, `following.rt`, `life.rt` and `naming.rt`: random scripts, and conversations of
a peer that says what it may, in any order and pieces, and much that it may not. The interpreter runs all functions on all of
them."""

import random

random.seed(11)

# The streams of `peer_cases` in the order that they get their places: the peer's first, then ours.
FIRST, SETUP, ANNOUNCED, INFO, ASKED, LISTED = range(6)


def varint(value):
    """In moq-lite-07's form, where the leading ones count the bytes that follow."""
    return bytes([value]) if value < 0x80 else (value | 0x8000).to_bytes(2)


def message(*fields):
    body = b"".join(it if isinstance(it, bytes) else varint(it) for it in fields)
    return varint(len(body)) + body


def typed(kind, *fields):
    return varint(kind) + message(*fields)


def start(range_, group, largest=b"\x01"):
    return typed(4, range_, 0 if group is None else group + 1, largest)


def end(group):
    return typed(1, group)


def lost(kind, first, last):
    return typed(kind, first, last, *([0] if kind == 5 else []))


def group(key, *frames, subscription=0, ends=True):
    return varint(0) + message(subscription, key, 0) + b"".join(varint(len(it) + 1) + it for it in frames) + b"\0\1" * ends


def largest(key, frame, ended):
    return b"\x02" + varint(key) + varint(frame) + bytes([ended])


SAID = bytes([1, 1, 0])
PROPERTIES = bytes([6, 128, 0, 0, 0, 0, 0])
TRACK = typed(6, bytes([1]) + b"a", 0, 0, 0, bytes([1]) + b"v")


def subscribe(id_, track=b"v", tail=bytes([1, 131, 0, 0, 0, 0])):
    return typed(2, id_, bytes([1]) + b"a", 0, 0, 0, bytes([len(track)]) + track, tail)


# What an update says after the numbers of the ranges: one is removed, and one added.
def update(removed, tail):
    return message(1, removed, 1, tail)


ANY = [
    SAID, PROPERTIES, TRACK, subscribe(0), subscribe(1), subscribe(2, b"x"),
    start(0, 0), start(0, 2, largest(3, 0, 1)), start(0, None), start(1, 0), start(0, 0, b"\0"),
    end(0), end(3), end(9), lost(2, 0, 2), lost(3, 1, 4), lost(5, 2, 3), lost(2, 3, 3),
    group(0, b"one", b"two"), group(1), group(2, b"x" * 90), group(7, b"late", ends=False), group(1, subscription=5),
    update(0, bytes([132, 0, 3, 1, 0, 2, 2, 0, 0, 0])), update(0, bytes([129, 0, 0, 0, 0, 0])),
    bytes([255] * 9), bytes([0, 0, 0]), bytes([9]), bytes([2, 255, 255]),
]  # fmt: skip


def path(text):
    return bytes([len(text)]) + text


def claim(epoch, cost=0, above=0, flags=0, chain=()):
    return varint(epoch), varint(cost) + varint(above) + bytes([flags, 128]) + varint(len(chain)) + b"".join(map(varint, chain))


def announced(suffix, identity=b"x", base=0, keep=0, epoch=1, **rest):
    epoch, rest = claim(epoch, **rest)
    return typed(0, base, keep, path(suffix), path(identity) + b"\0" + epoch, rest)


def changed(id_, epoch, **rest):
    return typed(2, id_, *claim(epoch, **rest))


def requested(remove=(), add=(), more=0):
    return typed(5, more, len(remove), *remove, len(add), *(path(it) + b"\0" for it in add))


def hop(node, session=1):
    return varint(node) + b"\0" + varint(session)


def route(*hops, flags=0, cost=1):
    return typed(7, len(hops), *hops, bytes([flags, 128]), cost)


GONE, FLOOR, SYNCED, OK = 1, 3, 4, typed(6)
# The peer forwards too, and is node 9.
NODE = varint(1) + message(1, 5, 2, varint(9) + b"\0")
NEWS = [
    OK, OK, typed(SYNCED, 0), typed(SYNCED, 1),
    announced(b""), announced(b"e"), announced(b"e/f", b"y"), announced(b"g", base=1, keep=1), announced(b"e", chain=[3, 4]),
    announced(b"e", chain=[7]), announced(b"e" * 50), announced(b"e", epoch=9, cost=5, above=1), announced(b"b/e"),
    changed(0, 2), changed(1, 1, cost=70), changed(5, 1), typed(GONE, 0, 0), typed(GONE, 0, 1), typed(GONE, 1, 1),
    requested(add=[b"a"]), requested(add=[b"", b"c"]), requested(add=[b"a", b"c"]), requested([0]), requested([0], [b"c"]),
    requested([1]), requested(add=[b"a"], more=1), requested(more=0),
    route(hop(9)), route(hop(5), hop(9)), route(hop(5, 2), hop(9), flags=2), route(hop(7), hop(9)), route(hop(5)), typed(8, 0),
    typed(8, 1), typed(9, hop(9), varint(5) + b"\0"), typed(10, varint(9) + b"\0"), typed(FLOOR, 0, 1), typed(FLOOR, 0, 7),
    typed(11, 0), typed(5, 1, 0), bytes([255] * 5),
]  # fmt: skip


class Talk:
    def __init__(self, forwards=0):
        self.script = bytearray([forwards])
        self.streams = 0

    def open(self, is_bidi):
        self.script += bytes([0 if is_bidi else 16])
        # Ours come after its first.
        self.streams += 1 if self.streams else 6
        return 0 if self.streams == 6 else self.streams - 1

    def send(self, stream, data):
        """In pieces."""
        while data:
            count = random.choice([1, 2, 3, 4, len(data), len(data)])
            now, data = data[:count], data[count:]
            place = stream % 16 << 4
            self.script += bytes([place | count] if len(now) == count and count < 5 else [place | 5, len(now)]) + now

    def end(self, stream):
        self.script += bytes([6 | stream % 8 << 4])

    def reset(self, stream):
        self.script += bytes([0x86 | stream % 8 << 4])

    def stop(self, stream):
        self.script += bytes([7 | stream % 16 << 4])


def subscribed():
    """The peer answers our subscription, and may break off anywhere."""
    talk = Talk()
    setup = talk.open(False)
    steps = [(setup, SAID, True), (INFO, PROPERTIES, True)]
    first = random.randrange(4)
    last = first + random.randrange(1, 5)
    steps.append((ASKED, start(0, first, largest(last, 0, random.randrange(2))), False))
    for key in range(first, last):
        frames = [random.randbytes(random.choice([0, 1, 5, 40])) for _ in range(random.randrange(4))]
        steps.append((None, group(key, *frames, ends=bool(frames) and random.random() < 0.8), random.random() < 0.9))
    if random.random() < 0.8:
        steps.append((ASKED, end(last), False))
    if random.random() < 0.5:
        steps[1:] = random.sample(steps[1:], len(steps) - 1)
    for stream, data, ends in steps:
        if random.random() < 0.05:
            data = random.choice(ANY)
        if random.random() < 0.05:
            break
        if stream is None:
            stream = talk.open(False)
        talk.send(stream, data)
        if ends:
            talk.end(stream)
    if random.random() < 0.3:
        random.choice([talk.reset, talk.stop, talk.end])(random.choice([ASKED, INFO, SETUP]))
    return bytes(talk.script)


def subscribing():
    """The peer subscribes to our track, changes its mind, and stops some of what it gets."""
    talk = Talk()
    stream = talk.open(True)
    talk.send(stream, subscribe(random.randrange(2), random.choice([b"v", b"v", b"v", b"x"])))
    for removed in range(random.randrange(4)):
        talk.send(stream, random.choice([update(removed, bytes([129 + removed, 0, 0, 0, 0, 0])), update(removed, bytes([130 + removed, 0, 0, 2, 5, 0, 0, 0])), random.choice(ANY)]))
        if random.random() < 0.4:
            talk.stop(random.randrange(16))
    if random.random() < 0.5:
        other = talk.open(True)
        talk.send(other, random.choice([TRACK, subscribe(0), subscribe(3)]))
    random.choice([talk.end, talk.end, talk.reset, talk.stop])(stream)
    return bytes(talk.script)


def anything():
    """Whole messages, wherever."""
    talk = Talk()
    for _ in range(random.randrange(3, 9)):
        stream = talk.open(random.random() < 0.4) if random.random() < 0.6 or not talk.streams else random.randrange(8)
        talk.send(stream, random.choice(ANY))
        if random.random() < 0.3:
            random.choice([talk.end, talk.reset, talk.stop])(stream)
    return bytes(talk.script)


def announcing():
    """The peer announces and asks, in an order that is right more often than not."""
    forwards = random.randrange(2)
    talk = Talk(forwards)
    setup = talk.open(False)
    said = NODE if forwards and random.random() < 0.7 else SAID
    stream = talk.open(False)
    steps = [(setup, said), (stream, varint(3))]
    news = [requested(add=[random.choice([b"", b"a", b"c"])]), OK]
    if forwards:
        news += [route(hop(9)), announced(b"e"), announced(b"g", b"y"), typed(FLOOR, 0, 2), typed(GONE, 0, 0), typed(FLOOR, 0, 3)]
    else:
        news += [announced(b"e"), typed(SYNCED, 0), announced(b"e/f", b"y"), changed(0, 2), typed(GONE, 0, 0), typed(GONE, 1, 1)]
    for index in range(random.randrange(3)):
        news.insert(random.randrange(2, len(news)), requested(*random.choice([([index], []), ([], [b"c"]), ([index], [b"a/b"])])))
    for index in range(random.choice([0, 0, 1, 2])):
        news[random.randrange(len(news))] = random.choice(NEWS)
    steps += [(stream, it) for it in news[: random.randrange(1, len(news) + 1)]]
    if random.random() < 0.3:
        steps[0], steps[1] = steps[1], steps[0]
    for at, data in steps:
        talk.send(at, data)
        if at == setup:
            talk.end(at)
    if random.random() < 0.4:
        random.choice([talk.end, talk.end, talk.reset])(stream)
    elif random.random() < 0.2:
        talk.stop(ANNOUNCED)
    return bytes(talk.script)


def saying():
    """Whole messages of announcements, wherever."""
    talk = Talk(random.randrange(2))
    talk.send(talk.open(False), random.choice([SAID, NODE]))
    stream = talk.open(False)
    talk.send(stream, varint(3))
    for _ in range(random.randrange(2, 9)):
        talk.send(stream, random.choice(NEWS))
    return bytes(talk.script)


def listed(kind, name):
    return typed(0, kind, bytes([len(name)]) + name, bytes([2, 128, 0]) if kind else PROPERTIES)


def left(is_finished, kind, name):
    return typed(1 + is_finished, kind, bytes([len(name)]) + name)


def tracks(name, tail=bytes([0, 0, 0])):
    return typed(8, bytes([len(name)]) + name, tail)


# The peer's SETUP allows a TRACKS_INCOMPLETE.
RESYNC = varint(1) + message(1, 8, 0)
LISTINGS = [
    listed(0, b"v"), listed(0, b"v"), listed(1, b"v"), listed(0, b""), listed(1, b"a"), listed(0, b"n" * 70),
    left(0, 0, b"v"), left(1, 0, b"v"), left(0, 1, b"v"), left(1, 1, b"a"), typed(4), typed(4), typed(5), typed(5), typed(3),
    bytes([255] * 9), typed(0, 2, bytes([1]) + b"v"),
]  # fmt: skip


def listing():
    """The peer lists its tracks, in an order that is right more often than not, and asks for ours."""
    talk = Talk()
    setup = talk.open(False)
    said = [listed(0, b"v"), listed(1, b"v"), typed(4), left(0, 0, b"v"), listed(0, b"v"), typed(5), left(1, 1, b"v"), typed(4)]
    for _ in range(random.choice([0, 0, 1, 2])):
        said[random.randrange(len(said))] = random.choice(LISTINGS)
    steps = [(LISTED, it) for it in said[: random.randrange(1, len(said) + 1)]]
    # Its SETUP may come late.
    steps.insert(random.choice([0, 0, 0, random.randrange(len(steps) + 1)]), (setup, random.choice([RESYNC, RESYNC, SAID])))
    for at, data in steps:
        talk.send(at, data)
    if random.random() < 0.6:
        random.choice([talk.end, talk.end, talk.reset, talk.stop])(LISTED)
    for _ in range(random.randrange(3)):
        stream = talk.open(True)
        talk.send(stream, random.choice([tracks(b"a"), tracks(b"a"), tracks(b"c/d"), tracks(b"x"), tracks(b"a", bytes([1, 105, 0, 0]))]))
        if random.random() < 0.3:
            random.choice([talk.end, talk.reset, talk.stop])(stream)
    return bytes(talk.script)


def following():
    """A script for `following.rt`: first some readers, what the track is and the answers, and then mostly groups."""
    def steps(kinds, count):
        return b"".join(bytes([random.choice(kinds) + 16 * random.randrange(16), random.randrange(256)]) for _ in range(count))

    setup = bytes([random.choice([31, 159, *range(256)[::4], *range(256)[1::4]])])
    return setup + steps([0, 0, 2, 3, 4, 4], random.randrange(3, 9)) + steps([0, 1, 4, 4, 6, 6, 7, 8, 9, 10, 11, 11, 12, 13, 14, 15], random.randrange(5, 50))


cases = [random.randbytes(4 + size) for size in range(0, 150, 2)]
for make in [subscribed, subscribing, anything, announcing, announcing, saying, listing, listing, following, following]:
    cases += [make() for _ in range(45)]
print(*dict.fromkeys(it.hex() for it in cases), sep="\n")
