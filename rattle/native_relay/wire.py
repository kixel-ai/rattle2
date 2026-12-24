"""What a peer of `native_relay` reads and writes, written apart from the relay's own code. See shard/src/wire.rt."""

import asyncio
import struct

STREAM, PART, REQUEST, ANSWER, PORT, STOP = range(6)


def varint(value):
    """moq-lite-07's varint: as many leading ones as there are more bytes."""
    for more in range(8):
        if more != 6 and value < 1 << 7 * (more + 1):
            mark = 0xFF00 >> more & 0xFF
            body = value.to_bytes(more + 1, "big")
            return bytes([mark | body[0]]) + body[1:]
    return b"\xff" + value.to_bytes(8, "big")


def read_varint(data, at=0):
    first = data[at]
    more = 0
    while more < 8 and first & 0x80 >> more:
        more += 1
    value = first & (0x7F >> more) if more < 7 else 0
    return int.from_bytes(bytes([value]) + data[at + 1 : at + 1 + more], "big"), at + 1 + more


def text(value):
    return varint(len(value)) + value.encode()


def message(kind, body):
    return varint(kind) + varint(len(body)) + body


def record(kind, body):
    return struct.pack(">IB", len(body) + 1, kind) + body


def start(path, identity, epoch=1):
    claim = varint(0) + varint(0) + bytes([0, 128]) + varint(0)
    return record(STREAM, varint(3) + message(0, varint(0) + varint(0) + text(path) + text(identity) + b"\0" + varint(epoch) + claim))


def end(announce, lost=False):
    return record(STREAM, varint(3) + message(1, varint(announce) + bytes([lost])))


def subscribe(id, path, identity, track, is_datagrams=False):
    body = varint(id) + text(path) + text(identity) + b"\0" + varint(0) + text(track)
    if is_datagrams:
        return record(REQUEST, message(9, body + b"\x80"))
    return record(REQUEST, message(2, body + bytes([1, 128, 0, 0, 0, 0])))


def group(id, key, frames, frame=0, is_last=True):
    return record(STREAM if is_last else PART, varint(0) + message_body(varint(id) + varint(key) + varint(frame)) + frames)


def message_body(body):
    return varint(len(body)) + body


def datagram(id, timestamp, payload):
    return b"\0" + varint(id) + varint(timestamp) + payload


def read_datagram(data):
    assert data[0] == 0
    id, at = read_varint(data, 1)
    timestamp, at = read_varint(data, at)
    return id, timestamp, data[at:]


def read_text(data, at):
    size, at = read_varint(data, at)
    return data[at : at + size].decode(), at + size


class Peer(asyncio.DatagramProtocol):
    """One connection. Groups go to `groups`, by the subscription, and the ends of subscriptions to `ended`."""

    def __init__(self):
        self.groups, self.answers, self.datagrams, self.wanted = {}, {}, {}, {}
        self.news = asyncio.Condition()
        self.relay_port = None
        self.is_closed = False
        self.on_group = None

    @classmethod
    async def connect(cls, port, reads=True, limit=2**16):
        self = cls()
        self.reader, self.writer = await asyncio.open_connection("127.0.0.1", port, limit=limit)
        self.task = asyncio.create_task(self.run()) if reads else None
        return self

    async def udp(self):
        self.transport, _ = await asyncio.get_running_loop().create_datagram_endpoint(lambda: self, local_addr=("127.0.0.1", 0))
        self.writer.write(record(PORT, struct.pack(">H", self.transport.get_extra_info("sockname")[1])))
        await self.until(lambda: self.relay_port)

    def send_datagram(self, data):
        self.transport.sendto(data, ("127.0.0.1", self.relay_port))

    def datagram_received(self, data, _):
        id, timestamp, payload = read_datagram(data)
        self.datagrams.setdefault(id, []).append((timestamp, payload))
        self.tell()

    def tell(self):
        async def tell():
            async with self.news:
                self.news.notify_all()

        asyncio.get_running_loop().create_task(tell())

    async def until(self, holds, seconds=20):
        async with self.news:
            await asyncio.wait_for(self.news.wait_for(holds), seconds)

    async def take(self):
        (size,) = struct.unpack(">I", await self.reader.readexactly(4))
        self.record(await self.reader.readexactly(size))

    async def run(self):
        try:
            while True:
                await self.take()
        except (asyncio.IncompleteReadError, ConnectionError):
            self.is_closed = True
            self.tell()

    def record(self, data):
        kind, body = data[0], data[1:]
        if kind == STREAM:
            assert body[0] == 0
            size, at = read_varint(body, 1)
            stop = at + size
            id, at = read_varint(body, at)
            key, at = read_varint(body, at)
            frame, at = read_varint(body, at)
            assert at == stop and frame == 0, "a group's header"
            self.groups.setdefault(id, []).append((key, body[at:]))
            if self.on_group:
                self.on_group(id, key, body[at:])
        elif kind == ANSWER:
            id, at = read_varint(body)
            self.answers.setdefault(id, []).append(body[at:])
        elif kind == PORT:
            (self.relay_port,) = struct.unpack(">H", body)
        elif kind == REQUEST:
            control, at = read_varint(body)
            assert control in (2, 9)
            size, at = read_varint(body, at)
            assert at + size == len(body)
            id, at = read_varint(body, at)
            path, at = read_text(body, at)
            identity, at = read_text(body, at)
            assert body[at : at + 2] == b"\0\0"
            track, at = read_text(body, at + 2)
            self.wanted[path, identity, track, control == 9] = id
        else:
            raise AssertionError(f"the relay sent a record of kind {kind}")
        self.tell()

    async def subscribe(self, id, path, identity, track, is_datagrams=False):
        self.writer.write(subscribe(id, path, identity, track, is_datagrams))
        await self.until(lambda: self.answers.get(id))
        return self.answers[id][0] != b""

    async def publishes(self, *name):
        """The relay's Subscribe ID for a track of this peer."""
        await self.until(lambda: name in self.wanted)
        return self.wanted[name]

    async def close(self):
        self.writer.close()
        if self.task:
            await self.task
