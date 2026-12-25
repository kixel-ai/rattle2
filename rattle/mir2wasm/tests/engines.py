"""Runs a module in wasmtime or in Node's V8. An argument is an `i64` unless it says otherwise, and a result is unsigned.

Both are the programs themselves, so this needs none of their bindings. An engine answers many cases at once: `answers` calls
a function with the engine and a case, and gives what each returned, or its `Trap`."""

import json
import struct
import subprocess
import tempfile
from dataclasses import dataclass
from pathlib import Path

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


class Invalid(Exception):
    """The engine doesn't take the module at all."""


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

    def call(self, name, *arguments, result="i64"):
        """What a function with one result gives. `call_all` takes the types of several."""
        [it] = self.call_all(name, [result], *arguments)
        return it


class Pending(Exception):
    """A case needs what the next run of its script prints."""


# What a script has besides the module `m`. It marks what is asked by an `i64`, and prints each answer as words of `i32`.
HELPER = """(module $helper
  (import "m" "memory" (memory 0))
  (import "spectest" "print_i64" (func $mark (param i64)))
  (import "spectest" "print_i32" (func $print (param i32)))
  (func (export "mark") (param i64) (call $mark (local.get 0)))
  (func (export "size") (result i32) (memory.size))
  (func (export "grow") (param i32) (result i32) (memory.grow (local.get 0)))
  (func (export "read") (param $at i32) (param $words i32)
    (loop $next
      (call $print (i32.load (local.get $at)))
      (local.set $at (i32.add (local.get $at) (i32.const 4)))
      (local.set $words (i32.sub (local.get $words) (i32.const 1)))
      (br_if $next (local.get $words)))))"""


# The mark of what an earlier run has asked.
REPLAYED = -1


def text(data):
    return "".join(f"\\{it:02x}" for it in data)


class Wasmtime(Engine):
    """Writes a script for `wasmtime wast`. An argument can depend on what an earlier call gave, so it runs one script up to the
    first answer that each case needs, one up to the second, and so on."""

    PAGES = 16

    def __init__(self, module):
        self.module = module
        self.start = self.PAGES * PAGE

    def answers(self, answer, cases):
        known = [[] for _ in cases]
        results = {}
        while len(results) < len(cases):
            self.pages = self.PAGES
            # The case of each question that has no answer yet.
            self.asked = []
            self.wrappers = {}
            self.script = [
                f'(module $m binary "{text(self.module)}")',
                '(register "m" $m)',
                HELPER,
                f'(assert_return (invoke $helper "size") (i32.const {self.PAGES}))',
            ]
            for index, case in enumerate(cases):
                if index in results:
                    continue
                self.case, self.replies, self.writes = index, iter(known[index]), []
                try:
                    results[index] = answer(self, case)
                except Trap as trap:
                    results[index] = trap
                except Pending:
                    pass
            if self.asked:
                for index, reply in zip(self.asked, self.run(), strict=True):
                    known[index].append(reply)
        return [results[it] for it in range(len(cases))]

    def run(self):
        """The words of each answer, of which one that trapped has none."""
        with tempfile.NamedTemporaryFile("w", suffix=".wast") as file:
            file.write("\n".join(self.script))
            file.flush()
            done = subprocess.run(["wasmtime", "wast", file.name], capture_output=True, text=True)
        if done.returncode != 0:
            # The module is on the first line, and the rest is ours.
            if f"{file.name}:1\n" in done.stderr:
                raise Invalid(done.stderr.strip().splitlines()[-1].strip())
            raise SystemExit(f"wasmtime didn't run the script: {done.stderr[-2000:]}")
        replies = []
        for line in done.stdout.splitlines():
            value, kind = line.split(": ")
            if kind == "i64":
                words = []
                if int(value) != REPLAYED:
                    assert int(value) == len(replies)
                    replies.append(words)
            else:
                assert kind == "i32"
                words.append(int(value) % (1 << 32))
        assert len(replies) == len(self.asked)
        return replies

    def ask(self, question):
        reply = next(self.replies, None)
        if self.writes:
            self.script.append(f'(module (import "m" "memory" (memory 0)) {"".join(self.writes)})')
            self.writes = []
        # What was asked before still happens, for what it does to memory.
        mark = len(self.asked) if reply is None else REPLAYED
        self.script += [f'(invoke $helper "mark" (i64.const {mark}))', question]
        if reply is None:
            self.asked.append(self.case)
            raise Pending
        if not reply:
            raise Trap("no answer")
        return reply

    def size(self):
        return self.pages * PAGE

    def grow(self, pages):
        self.script.append(f'(assert_return (invoke $helper "grow" (i32.const {pages})) (i32.const {self.pages}))')
        self.pages += pages

    def write(self, at, data):
        self.writes.append(f'(data (i32.const {at}) "{text(data)}")')

    def read(self, at, count):
        assert count % 4 == 0
        if count == 0:
            return b""
        words = self.ask(f'(invoke $helper "read" (i32.const {at}) (i32.const {count // 4}))')
        return struct.pack(f"<{len(words)}I", *words)

    def wrapper(self, name, types, results):
        """A module that calls the function, and prints what it gives."""
        if (name, types) not in self.wrappers:
            self.wrappers[name, types] = f"$call{len(self.wrappers)}"
            real = " ".join(types)
            # A float comes as its bits, or its text would have to say which NaN it is.
            params = " ".join("i32" if it == "f32" else it for it in types)
            gets = (f"(local.get {index})" for index in range(len(types)))
            gets = " ".join(f"(f32.reinterpret_i32 {get})" if it == "f32" else get for it, get in zip(types, gets))
            body = f"(call $function {gets}) "
            body += " ".join(f"(local.set $it{index})" for index in reversed(range(len(results))))
            for index, it in enumerate(results):
                get = f"(local.get $it{index})"
                match it:
                    case "i64":
                        body += f" (call $print (i32.wrap_i64 {get}))"
                        body += f" (call $print (i32.wrap_i64 (i64.shr_u {get} (i64.const 32))))"
                    case "i32":
                        body += f" (call $print {get})"
                    case "f32":
                        body += f" (call $print (i32.reinterpret_f32 {get}))"
            self.script.append(
                f'(module {self.wrappers[name, types]} (import "spectest" "print_i32" (func $print (param i32)))'
                f' (import "m" "{name}" (func $function (param {real}) (result {" ".join(results)})))'
                f' (func (export "call") (param {params}) {" ".join(f"(local $it{index} {it})" for index, it in enumerate(results))} {body}))'
            )
        return self.wrappers[name, types]

    def call_all(self, name, results, *arguments):
        types, values = [], []
        for it in arguments:
            match it:
                case F32(value):
                    kind, word = "f32", "i32"
                case I32(value):
                    kind = word = "i32"
                case value:
                    kind = word = "i64"
            types.append(kind)
            values.append(f"({word}.const {value})")
        wrapper = self.wrapper(name, tuple(types), results)
        words = iter(self.ask(f'(invoke {wrapper} "call" {" ".join(values)})'))
        return [next(words) + (next(words) << 32 if it == "i64" else 0) for it in results]


class Node(Engine):
    def __init__(self, module):
        self.module = module

    def answers(self, answer, cases):
        script = Path(__file__).with_name("node.mjs")
        with subprocess.Popen(["node", script], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as self.process:
            try:
                self.start = self.ask("load", self.module.hex())
            except Trap as trap:
                self.process.stdin.close()
                raise Invalid(str(trap)) from None
            results = []
            for case in cases:
                try:
                    results.append(answer(self, case))
                except Trap as trap:
                    results.append(trap)
            self.process.stdin.close()
        return results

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

    def call_all(self, name, results, *arguments):
        def word(it):
            match it:
                case F32(bits):
                    return ["f32", bits]
                case I32(value):
                    return ["i32", value]
                case _:
                    return ["i64", str(it)]

        answer = self.ask("call", name, results, *map(word, arguments))
        return [int(it) for it in answer]


def invalid(modules):
    """Which of these V8 says aren't valid, by their indices."""
    script = Path(__file__).with_name("node.mjs")
    lines = "".join(json.dumps(["validate", it.hex()]) + "\n" for it in modules)
    done = subprocess.run(["node", script], input=lines, stdout=subprocess.PIPE, text=True, check=True)
    answers = [json.loads(it)["value"] for it in done.stdout.splitlines()]
    assert len(answers) == len(modules)
    return [index for index, is_valid in enumerate(answers) if is_valid is not True]


ENGINES = [Wasmtime, Node]
