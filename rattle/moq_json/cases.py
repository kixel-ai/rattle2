"""Prints the scripts that `src/cases.rt` describes, each as hexadecimal."""

import random
import struct

rand = random.Random(9)
NULL, FALSE, TRUE, UNSIGNED, NEGATIVE, FLOAT, STRING, ARRAY, OBJECT = range(9)


def member(key: bytes, value) -> bytes:
    tag, payload = body(value)
    return struct.pack("<Q", len(key) | tag << 28 | len(payload) << 32) + key + payload


def body(value) -> tuple[int, bytes]:
    match value:
        case None:
            return NULL, b""
        case bool():
            return TRUE if value else FALSE, b""
        case int():
            return (UNSIGNED, struct.pack("<Q", value)) if value >= 0 else (NEGATIVE, struct.pack("<q", value))
        case float():
            return FLOAT, struct.pack("<d", value)
        case str():
            return STRING, value.encode()
        case list():
            return ARRAY, b"".join(member(b"", it) for it in value)
        case dict():
            return OBJECT, b"".join(member(key.encode(), it) for key, it in sorted(value.items(), key=lambda it: it[0].encode()))
    raise TypeError(value)


KEYS = ["", "a", "ab", "b", "tracks", "é", "\U0001f600", "z"]
LEAVES = [0, 1, 2**64 - 1, -1, -(2**63), 0.0, -0.0, 1.5, 5e-324, 1.7976931348623157e308, "", "a", "b", "é", True, False]


def value(depth: int, nulls: float = 0.1):
    kind = rand.random()
    if kind < nulls:
        return None
    if depth == 0 or kind < 0.5:
        return rand.choice(LEAVES)
    if kind < 0.6:
        return [value(depth - 1) for _ in range(rand.randrange(3))]
    return {key: value(depth - 1, nulls) for key in rand.sample(KEYS, rand.randrange(4))}


def edited(it, depth: int, nulls: float):
    """The value with a few members changed."""
    if not isinstance(it, dict) or rand.random() < 0.1:
        return value(depth, nulls)
    it = dict(it)
    for _ in range(rand.randrange(1, 3)):
        key = rand.choice(KEYS)
        if key in it and rand.random() < 0.3:
            del it[key]
        else:
            it[key] = edited(it.get(key), max(depth - 1, 0), nulls)
    return it


def nested(depth: int, tag: int) -> bytes:
    inner = b""
    for _ in range(depth):
        inner = struct.pack("<Q", tag << 28 | len(inner) << 32) + inner
    return inner


def broken(block: bytes) -> bytes:
    """Bytes that are likely no value: a bit, a length or an order is wrong, or a part is missing."""
    if not block:
        return b"\0" * rand.randrange(12)
    out = bytearray(block)
    match rand.randrange(4):
        case 0:
            out[rand.randrange(len(out))] ^= 1 << rand.randrange(8)
        case 1:
            del out[rand.randrange(len(out)) :]
        case 2:
            at = rand.randrange(len(out))
            out[at:at] = bytes(rand.randrange(256) for _ in range(rand.randrange(1, 9)))
        case 3:
            out = out * 2
    return bytes(out)


def step(what: int, block: bytes = b"") -> bytes:
    return bytes([what]) + struct.pack("<H", len(block)) + block


def document(it) -> bytes:
    return member(b"", it)


def track() -> bytes:
    """What a writer and its reader do, at times with a loss."""
    nulls = rand.choice([0.0, 0.0, 0.1])
    it = {key: value(1, nulls) for key in rand.sample(KEYS, 4)}
    out = bytes([rand.choice([4, 20, 255]), rand.choice([1, 3, 13, 13, 13, 255, 12])])
    for _ in range(rand.randrange(1, 6)):
        if rand.random() < 0.2:
            out += step(0, broken(document(it)))
        out += step(1) if rand.random() < 0.05 else step(0, document(it))
        text = b" " * rand.randrange(40)
        out += step(2, text) + step(2, text)
        out += step(4) if rand.random() < 0.1 else step(3)
        out += step(7)
        if rand.random() < 0.9:
            it = edited(it, 2, nulls)
    return out


def reader() -> bytes:
    """Frames that a stranger could send."""
    out = bytes([1, rand.choice([1, 3, 5, 255])])
    out += step(rand.choice([5, 5, 5, 6]), document(value(2)))
    for _ in range(rand.randrange(1, 4)):
        patch = document(value(3, 0.3))
        out += step(8) if rand.random() < 0.05 else step(6, broken(patch) if rand.random() < 0.2 else patch)
        out += step(7)
    return out


def single() -> bytes:
    block = document(value(3))
    return bytes([1, 1]) + step(9, broken(block) if rand.random() < 0.7 else block)


for _ in range(240):
    print(track().hex())
for _ in range(240):
    print(reader().hex())
for _ in range(240):
    print(single().hex())
for depth in (126, 127, 128):
    for tag in (ARRAY, OBJECT):
        for what in (0, 5, 9):
            print((bytes([255, 255]) + step(what, nested(depth, tag)) + step(7)).hex())


# ---- The scripts of `src/window_cases.rt`


def entry():
    return value(2) if rand.random() < 0.8 else rand.randrange(5)


def header(offset, start, records) -> bytes:
    """A header, at times in one of its other forms."""
    if rand.random() < 0.1:
        return document([offset, None if start == offset else start, records])
    out = {"offset": offset, "records": records}
    if start != offset or rand.random() < 0.2:
        out["start"] = None if start == offset and rand.random() < 0.5 else start
    if rand.random() < 0.1:
        out[rand.choice(["z", "a", "p"])] = entry()
    return document(out)


def window_writer() -> bytes:
    """A writer's edits, at times with a loss."""
    out = bytes([2, rand.choice([3, 8, 255]), rand.random() < 0.8, rand.choice([0, 0, 1, 2, 5]), 255, 255])
    for _ in range(rand.randrange(3, 12)):
        kind = rand.random()
        if kind < 0.6:
            block = document(entry())
            out += step(0, broken(block) if rand.random() < 0.1 else block)
        elif kind < 0.95:
            out += step(1, b" " * rand.randrange(4))
        else:
            out += step(2)
        text = b" " * rand.randrange(40)
        out += step(3, text) + step(3, text)
        out += step(5) if rand.random() < 0.1 else step(4)
        out += step(11)
    return out


def window_reader() -> bytes:
    """A writer's groups, of which some are lost, and at times what a stranger could send."""
    out = bytes([2, 1, 1, 0, rand.choice([4, 255, 255]), rand.choice([2, 9, 255])])
    log, offset = [entry() for _ in range(rand.randrange(4))], 0
    offset = rand.randrange(len(log) + 1)
    for _ in range(rand.randrange(1, 5)):
        start = offset if rand.random() < 0.7 else rand.randrange(offset, len(log) + 1)
        lost = rand.random() < 0.3
        frames = [step(6, header(offset, start, log[start:]))]
        for _ in range(rand.randrange(5)):
            if rand.random() < 0.6:
                log.append(entry())
                frames.append(step(7, document({"push": log[-1]})))
            else:
                count = rand.randrange(len(log) - offset + 1)
                offset += count
                frames.append(step(7, document({"pop": count})))
        if rand.random() < 0.15:
            frames.insert(rand.randrange(len(frames) + 1), rand.choice([
                step(7, document({"pop": rand.choice([-1, 1.0, 300, 2**64 - 1])})),
                step(7, document({"push": 1, "pop": 1})),
                step(7, document({"other": 1})),
                step(7, document([1])),
                step(7, broken(document({"push": entry()}))),
                step(6, header(rand.choice([0, 1, 2**53 - 1, 2**53, 2**64 - 1]), rand.choice([0, 2, 2**53 - 1, 2**64 - 1]), [entry()])),
                step(6, document({"offset": 1})),
                step(6, document({"offset": 1, "records": {}, "start": 1.0})),
                step(6, document([1, 1])),
                step(6, document([1, 1, [], []])),
                step(6, broken(header(offset, offset, log[offset:]))),
                step(8),
            ]))
        if not lost:
            out += b"".join(frames[: rand.randrange(1, len(frames) + 1)] if rand.random() < 0.3 else frames) + step(11)
    return out


def stream_reader() -> bytes:
    out = bytes([2, 1, 1, 0, rand.choice([1, 3, 255]), 1])
    for _ in range(rand.randrange(1, 5)):
        block = document(value(2))
        out += step(10) if rand.random() < 0.1 else step(9, broken(block) if rand.random() < 0.2 else block)
    return out


for _ in range(160):
    print(window_writer().hex())
for _ in range(240):
    print(window_reader().hex())
for _ in range(40):
    print(stream_reader().hex())
for depth in (124, 125, 126):
    print((bytes([2, 255, 1, 0, 255, 255]) + step(0, nested(depth, ARRAY)) + step(3) + step(4) + step(11)).hex())
