"""Prints inputs, each as hexadecimal, for both functions of `cases.rt`: random scripts, and conversations of a peer that says
what it may, in any order and pieces, and much that it may not. The interpreter runs both functions on all of them."""

import random

random.seed(11)

# The streams of `peer_cases` in the order that they get their places: the peer's first, then ours.
FIRST, SETUP, ASKED, INFO = range(4)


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


class Talk:
    def __init__(self):
        self.script = bytearray()
        self.streams = 0

    def open(self, is_bidi):
        self.script += bytes([0 if is_bidi else 16])
        # Ours come after its first.
        self.streams += 1 if self.streams else 4
        return 0 if self.streams == 4 else self.streams - 1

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


cases = [random.randbytes(4 + size) for size in range(0, 150, 2)]
for make in [subscribed, subscribing, anything]:
    cases += [make() for _ in range(45)]
print(*dict.fromkeys(it.hex() for it in cases), sep="\n")
