"""Runs a module in wasmtime or in Node's V8. An argument is an `i64` unless it says otherwise, and a result is unsigned."""

import json
import struct
import subprocess
from dataclasses import dataclass
from pathlib import Path

import wasmtime

PAGE = 0x10000


@dataclass(frozen=True)
class I32:
    value: int


@dataclass(frozen=True)
class F32:
    """Given by its bits, since Python's floats have 64."""

    bits: int


class Trap(Exception):
    """The module stopped, as at an access that is out of bounds."""


class Engine:
    # Where the module's own memory ends, and the host's starts.
    start = 0

    def place(self, *buffers):
        """Copies these to the end of memory, and gives where each is. A read past the last one traps."""
        room = sum(len(it) + 4 for it in buffers)
        missing = self.start + room - self.size()
        if missing > 0:
            self.grow((missing + PAGE - 1) // PAGE)
        at, places = self.size(), []
        for it in reversed(buffers):
            at -= len(it)
            # Floats are aligned, unlike bytes, whose buffers can have any length.
            at -= at % 4 if len(it) % 4 == 0 else 0
            if it:
                self.write(at, it)
            places.insert(0, at)
        return places


class Wasmtime(Engine):
    def __init__(self, module):
        engine = wasmtime.Engine()
        self.store = wasmtime.Store(engine)
        self.exports = wasmtime.Instance(self.store, wasmtime.Module(engine, module), []).exports(self.store)
        self.memory = self.exports["memory"]
        self.start = self.size()

    def size(self):
        return self.memory.data_len(self.store)

    def grow(self, pages):
        self.memory.grow(self.store, pages)

    def write(self, at, data):
        self.memory.write(self.store, data, at)

    def read(self, at, count):
        return bytes(self.memory.read(self.store, at, at + count))

    def call(self, name, *arguments):
        def value(it):
            match it:
                case F32(bits):
                    return struct.unpack("<f", struct.pack("<I", bits))[0]
                case I32(value):
                    return struct.unpack("<i", struct.pack("<I", value))[0]
                case _:
                    return struct.unpack("<q", struct.pack("<Q", it))[0]

        function = self.exports[name]
        try:
            result = function(self.store, *map(value, arguments))
        except (wasmtime.Trap, wasmtime.WasmtimeError) as error:
            raise Trap(str(error)) from None
        if result is None:
            return None
        is_wide = function.type(self.store).results[0] == wasmtime.ValType.i64()
        return result % (1 << (64 if is_wide else 32))

    def close(self):
        pass


class Node(Engine):
    def __init__(self, module):
        script = Path(__file__).with_name("node.mjs")
        self.process = subprocess.Popen(["node", script], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.start = self.ask("load", module.hex())

    def ask(self, *words):
        self.process.stdin.write(json.dumps(words) + "\n")
        self.process.stdin.flush()
        answer = json.loads(self.process.stdout.readline())
        if "trap" in answer:
            raise Trap(answer["trap"])
        return answer["value"]

    def size(self):
        return self.ask("size")

    def grow(self, pages):
        self.ask("grow", pages)

    def write(self, at, data):
        self.ask("write", at, data.hex())

    def read(self, at, count):
        return bytes.fromhex(self.ask("read", at, count))

    def call(self, name, *arguments):
        def word(it):
            match it:
                case F32(bits):
                    return ["f32", bits]
                case I32(value):
                    return ["i32", value]
                case _:
                    return ["i64", str(it)]

        result = self.ask("call", name, *map(word, arguments))
        return None if result is None else int(result)

    def close(self):
        self.process.stdin.close()
        self.process.wait()


ENGINES = [Wasmtime, Node]
