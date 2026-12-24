"""Prints inputs for `flate_cases`, each as hexadecimal: the steps of a group or two, as `src/cases.rt` reads them. `frames.txt`
has a few of moq's frames as zlib-rs sends them, which `just flate-record` wrote."""

import pathlib
import random

random.seed(7)
cases = []


def step(kind, size, given):
    return bytes([kind]) + size.to_bytes(2, "little") + len(given).to_bytes(2, "little") + given


def reset():
    return step(0, 0, b"")


def relay(given, size=None):
    """A frame of these bytes from our encoder to our decoder, or one that repeats them."""
    return step(1, len(given) if size is None else size, given)


def read(sent, size):
    """These bytes to our decoder."""
    return step(2, size, sent)


def read_large(sent, size):
    """The same for 16 times this size."""
    return step(3, size, sent)


# ---- Our encoder's frames.

cases += [b"", relay(b""), relay(b"a") + relay(b"") + relay(b"a") + relay(b"b")]
for size in range(2, 9):
    given = random.randbytes(size)
    cases.append(relay(given) + relay(given) + relay(given[1:]))

# The lengths and distances where a match's symbol changes.
for period in (1, 2, 3, 4, 5, 257, 258, 259, 513):
    given = random.randbytes(period)
    for size in (period + 3, 258, 259, 1100):
        cases.append(relay(given, size) + relay(b"!") + relay(given, size))

# As one long frame after another.
for size in (4096, 4097, 8000, 8250, 16383, 16384, 16385):
    given = random.randbytes(200)
    cases.append(relay(given, size) + relay(given, 100) + relay(given, 25000) + relay(given, 100) * 3 + reset() + relay(given, 50))
cases.append(b"".join(relay(random.randbytes(30), 24000) for _ in range(5)))

# A copy from as far back as one can, and from one byte further.
for between in (32727, 32728, 32729):
    given = random.randbytes(40)
    cases.append(relay(given) + relay(b"-", between) + relay(given))

# Bytes that don't compress, with many literals or few, and some that are far rarer than others.
for size in (30, 300, 3000):
    cases.append(relay(random.randbytes(size)) + relay(bytes(random.choices(range(256), k=size))))
    cases.append(relay(bytes(random.choices(range(4), k=size))) + relay(bytes(random.choices(b"etaoin shrdlu", k=size))))
    cases.append(relay(bytes(min(int(random.expovariate(0.5) * 4), 255) for _ in range(size))))
skewed = b"".join(bytes([it]) * max(1, 3000 >> it) for it in range(22))
cases.append(relay(bytes(random.sample(skewed, len(skewed)))))

# Frames that are mostly the last one.
for _ in range(12):
    words = [random.choice(['"id":', "true,", "null", "1920", '"name":"', '"},', "video/", "\n"]) for _ in range(40)]
    group = b""
    for _ in range(4):
        words[random.randrange(40)] = str(random.randrange(10 ** random.randrange(1, 9)))
        group += relay("".join(words).encode())
    cases.append(group)

# ---- What zlib-rs sends, and what no one should.

groups = {}
for line in pathlib.Path(__file__).with_name("frames.txt").read_text().splitlines():
    name, sent, plain = line.split()
    groups.setdefault(name, []).append((bytes.fromhex(sent), len(plain) // 2))
groups = dict.fromkeys(tuple(it) for it in groups.values())
for frames in groups:
    cases.append(b"".join(read(*it) for it in frames))


def hurt(sent):
    at = random.randrange(len(sent))
    match random.randrange(5):
        case 0:
            return sent[:at]
        case 1:
            return sent[:at] + random.randbytes(1) + sent[at:]
        case 2:
            return sent[:at] + sent[at + 1 :]
        case 3:
            # Often in the header.
            at = min(at, random.randrange(60))
    return sent[:at] + bytes([sent[at] ^ 1 << random.randrange(8)]) + sent[at + 1 :]


for frames in groups:
    for turn in range(8 if len(frames[0][0]) > 400 else 32):
        sent, size = frames[-1]
        sent, size = (sent, size + random.choice((-1, 1))) if turn == 0 else (hurt(sent), size)
        # After an error the group is lost, but not the next one.
        end = read(sent, size) + read(*frames[0]) + reset() + read(*frames[0])
        cases.append(b"".join(read(*it) for it in frames[:-1]) + end)

# Whole streams by hand: a stored block, one that is the stream's last, an unknown kind, no block at all, a size that no
# frame this long can have, and a stored block whose lengths don't fit.
stored = bytes([0, 5, 0, 250, 255]) + b"hello"
for sent, size in (
    (stored + b"\0", 5), (stored, 5), (b"\1" + stored[1:] + b"\0", 5), (b"\6\0", 0), (b"\0", 0), (b"\0", 65535), (b"", 0), (b"", 1),
    (stored[:3] + b"\1" + stored[4:] + b"\0", 5), (stored[:-1], 5), (b"\2", 0), (b"\2\0", 0), (b"\3\0", 0),
):  # fmt: skip
    cases.append(read(sent, size) + read(b"", 0))
for size in range(1, 41):
    cases.append(read(bytes([random.randrange(128) * 2]) + random.randbytes(size - 1), random.randrange(300)))

# ---- Frames that are larger than the window, which has to move in the middle of a block.


def zeros(runs, literals):
    """A block with fixed codes that gives 258 zeros for each run and one for each literal, and then an empty stored one."""
    bits = "010" + "00110000" * literals + ("11000101" + "00000") * runs + "0000000" + "000"
    bits += "0" * (-len(bits) % 8)
    return bytes(int(bits[at : at + 8][::-1], 2) for at in range(0, len(bits), 8))


def stores(given):
    """A stored block of these bytes, after the rest of an empty one."""
    head = b"\0\0\xff\xff\0"
    return head + len(given).to_bytes(2, "little") + (len(given) ^ 0xFFFF).to_bytes(2, "little") + given


# 258 * 632 + 16 zeros and then 16 * 2500 bytes, which are stored where the window has no room for them.
large = zeros(632, 16) + stores(random.randbytes(40000)) + b"\0"
sizes = (258 * 632 + 16) // 16 + 2500
assert (258 * 632 + 16) % 16 == 0
for size in (sizes, sizes - 1, sizes + 1, 4000, 4096):
    cases.append(relay(b"before") + read_large(large, size) + relay(b"before"))
cases.append(read_large(large[:-1], sizes) + reset() + read_large(large[:200], sizes))

print(*(it.hex() or "00" * 5 for it in dict.fromkeys(cases)), sep="\n")
