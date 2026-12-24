"""Prints inputs, each as hexadecimal, for the functions of `cases.rt`: random scripts, and conversations of a peer that says
what it may, in any order and pieces, and much that it may not. The interpreter runs both functions on all of them."""

import random

random.seed(23)

# The streams of `peer_cases` in the order that they get their places: the peer's first, then ours.
FIRST, SETUP, ASKED = range(3)


def varint(value):
    """The leading ones count the bytes that follow."""
    if value < 0x80:
        return bytes([value])
    if value < 0x4000:
        return (value | 0x8000).to_bytes(2)
    return bytes([0xF0]) + value.to_bytes(4)


def fields(*them):
    return b"".join(it if isinstance(it, bytes) else varint(it) for it in them)


def typed(kind, *them):
    body = fields(*them)
    return varint(kind) + varint(len(body)) + body


def text(it):
    return bytes([len(it)]) + it


def params(**them):
    """Each by its number, such as `x21`, with its bytes."""
    keys = sorted((int(key[1:], 16), it) for key, it in them.items())
    before = [0, *(key for key, _ in keys)]
    return varint(len(keys)) + b"".join(varint(key - last) + it for last, (key, it) in zip(before, keys))


SAID = bytes([0xAF, 0, 0])
SAID_MORE = typed(0x2F00, 1, text(b"/path"))
ALL, NEXT, LATER = b"\0", b"\5", b"\1\0"


def since(group, end=None):
    return bytes([2, group, 0]) if end is None else bytes([3, group, 0, end - group])


def subscribe(id_, track=b"v", **them):
    return typed(3, id_, 1, text(b"a"), text(track), params(**them))


def update(id_, **them):
    return typed(2, id_, params(**them))


def accepted(alias, group=None, properties=b""):
    return typed(4, alias, params(**({} if group is None else {"x9": bytes([group, 0])})), properties)


def refused(code):
    return typed(5, code, 0, 0)


def done(count, status=2):
    return typed(0xB, status, count, 0)


AGREED = typed(7, 0)
END_OF_GROUP, END_OF_TRACK = b"\0\0\3", b"\0\0\4"


def group(alias, key, *frames, ends=END_OF_GROUP, kind=0x50, more=b"\0"):
    """`more` has the subgroup and the priority that `kind` asks for."""
    objects = b"".join(b"\0" + (varint(len(it)) + it if it else b"\0\0") for it in frames)
    return varint(kind) + fields(alias, key) + more + objects + ends


ANY = [
    SAID, SAID_MORE, subscribe(0), subscribe(1), subscribe(2, b"x"), subscribe(3, x21=since(0, 2)), subscribe(1, x25=b"\1\0"),
    accepted(0), accepted(7), accepted(7, 3), accepted(7, None, b"\7\1\1"), refused(0x10), done(0), done(1), done(300), done(1, 9),
    AGREED, update(0), update(5, x21=since(1)), group(7, 0, b"one"), group(7, 1), group(9, 0, b"x" * 90), group(7, 0, ends=b""),
    group(7, 2, b"x", ends=END_OF_TRACK), group(7, 0, kind=0x54, more=b"\1\0"), group(7, 3, kind=0x10), group(7, 0, ends=b"\1\1a"),
    typed(0x16, 0, 0), typed(0x1D, 0), typed(6, 0), typed(0x50, 1), typed(0x10, 0, 0, 0), typed(9, 0), varint(5) + b"\0",
    bytes([255] * 9), bytes([0, 0, 0]), b"\xf0\x13\x2b\x3e\x28\0\0",
]  # fmt: skip


class Talk:
    def __init__(self, is_client=0):
        self.script = bytearray([is_client])
        self.streams = 0

    def open(self, is_bidi):
        self.script += bytes([0 if is_bidi else 16])
        # Ours come after its first.
        self.streams += 1 if self.streams else 3
        return 0 if self.streams == 3 else self.streams - 1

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
        self.script += bytes([7 | stream % 8 << 4])

    def wait(self, count):
        """So many steps of 300 ms."""
        self.script += bytes([0x87 | count << 3])


def subscribed():
    """The peer answers our subscription, and may break off anywhere. Groups may come before the answer, or never."""
    talk = Talk()
    steps = [(talk.open(False), SAID, None), (ASKED, accepted(7), None)]
    count = random.randrange(5)
    for key in range(count):
        frames = [random.randbytes(random.choice([0, 1, 5, 40])) for _ in range(random.randrange(4))]
        kind, more = random.choice([(0x50, b"\0"), (0x50, b"\0"), (0x70, b""), (0x54, b"\0\0"), (0x58, b"\0")])
        ends = random.choice([END_OF_GROUP, END_OF_GROUP, END_OF_GROUP, b"", END_OF_TRACK])
        steps.append((None, group(7, key, *frames, ends=ends, kind=kind, more=more), talk.end))
    if random.random() < 0.8:
        steps.append((ASKED, done(count + random.choice([0, 0, 0, 1])), talk.end))
    if random.random() < 0.5:
        # An answer goes before a PUBLISH_DONE all the same.
        steps[1:] = random.sample(steps[1:], len(steps) - 1)
        places = [at for at, (stream, _, _) in enumerate(steps) if stream == ASKED]
        if len(places) == 2 and steps[places[0]][2]:
            steps[places[0]], steps[places[1]] = steps[places[1]], steps[places[0]]
    for stream, data, then in steps:
        if random.random() < 0.05:
            data = random.choice(ANY)
        if random.random() < 0.05:
            break
        if random.random() < 0.1:
            talk.wait(random.randrange(5))
        if stream is None:
            stream = talk.open(False)
        talk.send(stream, data)
        if then and random.random() < 0.95:
            then(stream)
    if random.random() < 0.3:
        random.choice([talk.reset, talk.stop, talk.end])(random.choice([ASKED, ASKED, SETUP]))
    if random.random() < 0.5:
        talk.wait(4)
    return bytes(talk.script)


def subscribing():
    """The peer subscribes to our track, changes its mind, and stops some of what it gets."""
    talk = Talk()
    stream = talk.open(True)
    filters = [ALL, NEXT, LATER, since(0), since(0, 1), since(1), since(9), b"\1\1"]
    asks = {"x21": random.choice(filters)} if random.random() < 0.7 else {}
    if random.random() < 0.3:
        asks["x11"] = b"\1"
    if random.random() < 0.3:
        # A fill of one group back.
        asks["x23"] = random.choice([params(x21=b"\1\1"), params(x21=since(0, 0)), params()])
    talk.send(stream, subscribe(0, random.choice([b"v", b"v", b"v", b"x"]), **asks))
    for index in range(random.randrange(4)):
        changes = random.choice([{"x11": b"\1"}, {"x11": b"\0"}, {"x21": random.choice(filters)}, {"x20": b"\5"}, {}])
        talk.send(stream, random.choice(ANY) if random.random() < 0.2 else update(2 + 2 * index, **changes))
        if random.random() < 0.4:
            talk.stop(random.randrange(8))
    if random.random() < 0.5:
        talk.send(talk.open(True), random.choice([subscribe(8), subscribe(9), typed(0x16, 0), typed(6, 0), typed(0x50, 0)]))
    random.choice([talk.end, talk.end, talk.reset, talk.stop])(stream)
    return bytes(talk.script)


def anything():
    """Whole messages, wherever."""
    talk = Talk(random.randrange(2))
    for _ in range(random.randrange(3, 9)):
        stream = talk.open(random.random() < 0.4) if random.random() < 0.6 or not talk.streams else random.randrange(8)
        talk.send(stream, random.choice(ANY))
        if random.random() < 0.3:
            random.choice([talk.end, talk.reset, talk.stop])(stream)
        if random.random() < 0.1:
            talk.wait(4)
    return bytes(talk.script)


cases = [random.randbytes(4 + size) for size in range(0, 150, 2)]
for make in [subscribed, subscribed, subscribing, subscribing, anything]:
    cases += [make() for _ in range(45)]
print(*dict.fromkeys(it.hex() for it in cases), sep="\n")
