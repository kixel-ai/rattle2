#!/usr/bin/env python3
"""random_modules.py [COUNT] [SEED], or random_modules.py --planted

Compares `specs/Run.antt` with wasmtime and V8. It makes random modules that are valid and always end, runs each in both
engines, and has AnTT compute the same from the definition: that this code has the bytes that the engines got, and that it
gives what they gave, or traps where they did. With --planted, it checks that this notices wrong definitions."""

import json
import random
import re
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copytree

OURS = Path(__file__).resolve().parent
RATTLE = OURS.parents[1]
sys.path.insert(0, str(RATTLE / "mir2wasm/tests"))
sys.dont_write_bytecode = True

from engines import text  # noqa: E402

PAGE = 0x10000
WIDTH = {"i32": 32, "i64": 64, "f32": 32, "f64": 64}
CODES = {"i32": 0x7F, "i64": 0x7E, "f32": 0x7D, "f64": 0x7C}
NAN = {"f32": 0x7FC00000, "f64": 0x7FF8000000000000}
# What each operator takes and gives, by its byte.
BINARY = [
    *((it, "i32", "i32") for it in range(0x46, 0x50)),
    *((it, "i64", "i32") for it in range(0x51, 0x5B)),
    *((it, "f32", "i32") for it in range(0x5B, 0x61)),
    *((it, "f64", "i32") for it in range(0x61, 0x67)),
    *((it, "i32", "i32") for it in range(0x6A, 0x79)),
    *((it, "i64", "i64") for it in range(0x7C, 0x8B)),
    # The rest of the arithmetic on floats has no definition.
    *((it, "f32", "f32") for it in range(0x92, 0x96)),
    *((it, "f64", "f64") for it in range(0xA0, 0xA4)),
]
UNARY = [(0x45, "i32", "i32"), (0xA7, "i64", "i32"), (0xAC, "i32", "i64"), (0xAD, "i32", "i64")]
LOADS = {0x28: ("i32", 4), 0x29: ("i64", 8), 0x2A: ("f32", 4), 0x2B: ("f64", 8), 0x2C: ("i32", 1), 0x2D: ("i32", 1), 0x2E: ("i32", 2), 0x2F: ("i32", 2)}
STORES = {0x36: ("i32", 4), 0x37: ("i64", 8), 0x38: ("f32", 4), 0x39: ("f64", 8), 0x3A: ("i32", 1), 0x3B: ("i32", 2)}
ALIGN = {1: 0, 2: 1, 4: 2, 8: 3}
# The words that code mostly accesses, and those where a function leaves its variables.
WINDOWS = [0, 8, 16, 24, PAGE - 16, PAGE - 8]
LEFT = [64 + 8 * it for it in range(16)]
SEEN = [*WINDOWS, *LEFT]


def unsigned(n):
    out = []
    while n >= 128:
        out.append(n % 128 + 128)
        n //= 128
    return [*out, n]


def signed(n):
    out = []
    while not -64 <= n < 64:
        out.append(n % 128 + 128)
        n >>= 7
    return [*out, n % 128]


def as_signed(bits, width):
    return bits - (1 << width) if bits >> (width - 1) else bits


def interesting(source, kind):
    """Bits that are near an edge more often than chance."""
    width = WIDTH[kind]
    if kind[0] == "f":
        one = {"f32": 0x3F800000, "f64": 0x3FF0000000000000}[kind]
        infinity = {"f32": 0x7F800000, "f64": 0x7FF0000000000000}[kind]
        pick = source.choice([0, 1, one, one + 1, infinity, infinity - 1, NAN[kind], None, None, None])
        bits = source.getrandbits(width - 1) if pick is None else pick
        return bits | source.getrandbits(1) << (width - 1)
    match source.randrange(4):
        case 0:
            return source.choice([0, 1, 2, 7, 31, 32, 63, 64, 127, 128, 255, 256, 0x7FFF, 0x8000, 0xFFFF]) % (1 << width)
        case 1:
            return ((1 << (width - 1)) + source.randrange(-2, 3)) % (1 << width)
        case 2:
            return (1 << width) - 1 - source.randrange(4)
    return source.getrandbits(width)


class Function:
    """Makes the code of a function, as pairs of what AnTT and an engine read."""

    def __init__(self, source, params, results, callees, is_called=True):
        self.source, self.params, self.results, self.callees = source, params, results, callees
        self.is_called = is_called
        self.locals = [*params, *(source.choice(["i32", "i64", "f32", "f64"]) for _ in range(source.randrange(2, 6)))]
        self.used = set()
        self.code = self.body()

    def local(self, kind):
        """One of this type, which it adds if there is none."""
        found = [index for index, it in enumerate(self.locals) if it == kind]
        return self.source.choice(found) if found else self.add(kind)

    def add(self, kind):
        self.locals.append(kind)
        return len(self.locals) - 1

    def plain(self, name, *words, bytes):
        self.used.add(bytes[0])
        term = name if not words else f"{name} {' '.join(words)}"
        return [(term, bytes)]

    def get(self, index):
        return self.plain("LocalGet", str(index), bytes=[0x20, *unsigned(index)])

    def set(self, index):
        return self.plain("LocalSet", str(index), bytes=[0x21, *unsigned(index)])

    def const(self, kind, bits):
        if kind[0] == "f":
            return self.plain(f"Const{kind.upper()}", str(bits), bytes=[{"f32": 0x43, "f64": 0x44}[kind], *bits.to_bytes(WIDTH[kind] // 8, "little")])
        value = as_signed(bits, WIDTH[kind])
        term = f"(pos {value})" if value >= 0 else f"(negsuc {-value - 1})"
        return self.plain(f"Const{kind.upper()}", term, bytes=[{"i32": 0x41, "i64": 0x42}[kind], *signed(value)])

    def numeric(self, opcode):
        return self.plain("Numeric", str(opcode), bytes=[opcode])

    def nested(self, name, *bodies):
        """A construct, whose bytes each engine reads flat."""
        opening = {"InBlock": 0x02, "InLoop": 0x03, "InIf": 0x04}[name]
        self.used.add(opening)
        parts = [[opening, 0x40]]
        for index, body in enumerate(bodies):
            parts += [[0x05]] * (index > 0) + [[it for _, bytes in body for it in bytes]]
        return [(nested(name, *bodies), [it for part in [*parts, [0x0B]] for it in part])]

    def address(self, count, depth):
        """Mostly inside of the windows, and sometimes past the end of memory. Gives the offset too."""
        window = self.source.choice(WINDOWS)
        at = window + self.source.randrange(0, 9 - count)
        if self.source.randrange(30) == 0:
            at = PAGE - self.source.randrange(0, count + 1)
        offset = self.source.randrange(0, at + 1) if self.source.randrange(2) else 0
        if self.source.randrange(100) == 0:
            offset = 0xFFFFFFFF - self.source.randrange(3)
        return self.const("i32", at - offset if offset <= at else at), offset

    def value(self, kind, depth):
        """Code that puts a value of this type on the stack."""
        source = self.source
        choice = source.randrange(8) if depth > 0 else source.randrange(2)
        if choice == 0:
            return self.const(kind, interesting(source, kind))
        if choice == 1:
            return self.get(self.local(kind))
        if choice == 2:
            opcode = source.choice([opcode for opcode, (it, _) in LOADS.items() if it == kind])
            _, count = LOADS[opcode]
            address, offset = self.address(count, depth)
            return address + self.plain("Load", str(opcode), str(offset), bytes=[opcode, ALIGN[count], *unsigned(offset)])
        if choice == 3 and kind == "i32":
            return self.plain("GlobalGet", bytes=[0x23, 0x00])
        if choice == 4 and (callees := [index for index, it in enumerate(self.callees) if it.results == [kind]]):
            return self.call(source.choice(callees), depth)
        if choice == 5 and (rows := [it for it in UNARY if it[2] == kind]):
            opcode, takes, _ = source.choice(rows)
            return self.value(takes, depth - 1) + self.numeric(opcode)
        opcode, takes, gives = source.choice([it for it in BINARY if it[2] == kind])
        left = self.value(takes, depth - 1)
        # Comparisons differ most where both are equal.
        right = left if source.randrange(6) == 0 else self.value(takes, depth - 1)
        code = left + right + self.numeric(opcode)
        if gives[0] == "f":
            # Which NaN it is differs from engine to engine, so this makes them one.
            local = self.add(gives)
            differs = {"f32": 0x5C, "f64": 0x62}[gives]
            code += self.set(local) + self.get(local) + self.get(local) + self.numeric(differs)
            code += self.nested("InIf", self.const(gives, NAN[gives]) + self.set(local), []) + self.get(local)
        return code

    def call(self, index, depth):
        code = [it for kind in self.callees[index].params for it in self.value(kind, min(depth - 1, 1))]
        return code + self.plain("Call", str(index), bytes=[0x10, *unsigned(index)])

    def statement(self, depth, labels):
        """`labels` has whether each construct that this is in, from the innermost out, may be jumped to."""
        source = self.source
        choice = source.randrange(16) if depth > 0 else source.randrange(6)
        targets = [index for index, may in enumerate(labels) if may]
        if choice < 3:
            # It leaves the counters of the loops around it alone.
            kind = source.choice([it for it in self.locals if it in WIDTH])
            return self.value(kind, 2) + self.set(self.local(kind))
        if choice < 5:
            opcode = source.choice(list(STORES))
            kind, count = STORES[opcode]
            address, offset = self.address(count, depth)
            return address + self.value(kind, 2) + self.plain("Store", str(opcode), str(offset), bytes=[opcode, ALIGN[count], *unsigned(offset)])
        if choice == 5:
            if source.randrange(2):
                return self.value("i32", 1) + self.plain("GlobalSet", bytes=[0x24, 0x00])
            return self.value(source.choice(list(WIDTH)), 1) + self.plain("Drop", bytes=[0x1A])
        if choice == 6:
            return self.nested("InBlock", self.statements(depth - 1, [True, *labels]))
        if choice in (7, 14, 15):
            return self.loop(depth, labels)
        if choice < 10:
            condition = self.value("i32", 2)
            sides = [self.statements(depth - 1, [True, *labels]) for _ in range(2)]
            return condition + self.nested("InIf", *sides)
        if choice in (10, 12, 13) and targets:
            to = source.choice(targets)
            return self.value("i32", 1) + self.plain("BranchIf", str(to), bytes=[0x0D, *unsigned(to)])
        if choice == 11 and self.callees:
            index = source.randrange(len(self.callees))
            code = self.call(index, 1)
            # The last result is on top.
            for kind in reversed(self.callees[index].results):
                code += self.set(self.local(kind))
            return code
        return []

    def loop(self, depth, labels):
        """It counts its turns, so that it ends whatever else jumps to its start."""
        counter = self.add("i32")
        turns = self.source.randrange(1, 5)
        start = self.const("i32", turns) + self.set(counter)
        # It leaves the block around it once there are no more turns.
        counts = self.get(counter) + self.numeric(0x45) + self.plain("BranchIf", "1", bytes=[0x0D, 0x01])
        counts += self.get(counter) + self.const("i32", 1) + self.numeric(0x6B) + self.set(counter)
        self.locals[counter] = "counter"
        body = self.statements(depth - 1, [True, True, *labels])
        self.locals[counter] = "i32"
        if self.source.randrange(3):
            body = body + self.leaving([True, True, *labels], 0)
        return start + self.nested("InBlock", self.nested("InLoop", counts + body))

    def leaving(self, labels, to=None):
        """What nothing may follow."""
        targets = [index for index, may in enumerate(labels) if may]
        if to is None and targets and self.source.randrange(2):
            to = self.source.choice(targets)
        if to is not None:
            return self.plain("Branch", str(to), bytes=[0x0C, *unsigned(to)])
        if self.source.randrange(12) == 0:
            return self.plain("Unreachable", bytes=[0x00])
        return self.returning()

    def returning(self):
        """After it has left its variables where both sides see them."""
        code = []
        for index, (kind, at) in enumerate(zip(self.locals, LEFT)):
            if kind in WIDTH:
                opcode = {"i32": 0x36, "i64": 0x37, "f32": 0x38, "f64": 0x39}[kind]
                code += self.const("i32", at) + self.get(index) + self.plain("Store", str(opcode), "0", bytes=[opcode, ALIGN[WIDTH[kind] // 8], 0])
        return code + [it for kind in self.results for it in self.value(kind, 2)] + self.plain("Return", bytes=[0x0F])

    def statements(self, depth, labels):
        code = [it for _ in range(self.source.randrange(1, 4)) for it in self.statement(depth, labels)]
        return code

    def body(self):
        code = [] if self.is_called else [it for at in WINDOWS for it in self.fill(at)]
        code += [it for _ in range(self.source.randrange(2, 5)) for it in self.statement(3, [])]
        return code + self.returning()

    def fill(self, at):
        return self.const("i32", at) + self.const("i64", self.source.getrandbits(64)) + self.plain("Store", str(0x37), "0", bytes=[0x37, 3, 0])

    def bytes(self):
        own = self.locals[len(self.params) :]
        declared = [it for kind in own for it in (1, CODES[kind])]
        body = [*unsigned(len(own)), *declared, *(it for _, bytes in self.code for it in bytes), 0x0B]
        return [*unsigned(len(body)), *body]


def nested(name, *bodies):
    """A construct as AnTT has it."""
    return f"({name} {' '.join(sequence(it) for it in bodies)})"


def sequence(code):
    """The instructions between two constructs are one list."""
    parts, plain = [], []
    for term, _ in code:
        if term.startswith("("):
            parts += [f"(Plain [ {', '.join(plain)} ])"] * bool(plain) + [term]
            plain = []
        else:
            plain.append(term)
    text = f"(Plain [ {', '.join(plain)} ])" if plain else "(Plain [])"
    for part in reversed(parts):
        text = f"(Then {part} {text})"
    return text


def vector(items):
    return [*unsigned(len(items)), *(it for item in items for it in item)]


class Module:
    def __init__(self, source):
        self.functions = []
        for _ in range(source.randrange(0, 3)):
            params = [source.choice(list(WIDTH)) for _ in range(source.randrange(0, 4))]
            results = [source.choice(list(WIDTH)) for _ in range(source.choice([0, 1, 1, 2, 3]))]
            self.functions.append(Function(source, params, results, list(self.functions)))
        self.functions.append(Function(source, ["i64", "i64", "i32"], ["i64"], list(self.functions), is_called=False))
        self.arguments = [interesting(source, it) for it in self.functions[-1].params]
        self.used = set().union(*(it.used for it in self.functions))

    def bytes(self):
        """With `f`, the last function, and `memory`."""
        types = [[0x60, *vector([[CODES[p]] for p in it.params]), *vector([[CODES[p]] for p in it.results])] for it in self.functions]
        count = len(self.functions)
        sections = {
            1: vector(types),
            3: vector([unsigned(it) for it in range(count)]),
            5: [1, 0, 1],
            6: [1, 0x7F, 1, 0x41, 0, 0x0B],
            7: vector([[6, *b"memory", 2, 0], [1, *b"f", 0, *unsigned(count - 1)], [1, *b"g", 3, 0]]),
            10: vector([it.bytes() for it in self.functions]),
        }
        return bytes([0, 0x61, 0x73, 0x6D, 1, 0, 0, 0] + [it for id, part in sections.items() for it in [id, *unsigned(len(part)), *part]])

    def terms(self, index, answer):
        """What AnTT checks."""
        kinds = lambda them: "[" + ", ".join(f" {it.upper()}" for it in them).strip(",") + " ]" if them else "[]"
        lines = []
        for at, it in enumerate(self.functions):
            code = [byte for _, part in it.code for byte in part]
            lines += [
                f"code-{index}-{at} : Code",
                f"code-{index}-{at} = {sequence(it.code)}",
                "",
                f"bytes-{index}-{at} : encode_all (flatten code-{index}-{at}) ≡ [ {', '.join(map(str, code))} ]",
                f"unfolding code-{index}-{at}",
                f"bytes-{index}-{at} = refl",
                "",
            ]
        signatures = ", ".join(
            f"record {{ params = {kinds(it.params)}; results = {kinds(it.results)} }}" for it in self.functions
        )
        functions = ", ".join(
            f"record {{ locals = {kinds(it.locals[len(it.params) :])}; code = code-{index}-{at} }}" for at, it in enumerate(self.functions)
        )
        first, second, third = self.arguments
        last = len(self.functions) - 1
        lines += [
            f"gives-{index} : seen (invoke [ {signatures} ] [ {functions} ] 12 {last} [ i64 {first}, i64 {second}, i32 {third} ] before)",
            f"  ≡ [ {', '.join(map(str, answer))} ]" if answer else "  ≡ []",
            "unfolding seen before " + " ".join(f"code-{index}-{at}" for at in range(last + 1)),
            f"gives-{index} = refl",
            "",
        ]
        return lines


HEADER = """-- Written by tests/random_modules.py.

from Prim.Native.Nat use suc, zero, ℕ
from Rattle.wasm.specs.Instr use encode_all, flatten
from Rattle.wasm.specs.Run use Ended, World, gives, i32, i64, invoke, raw, read
from Rattle.wasm.types use
    Branch, BranchIf, Call, ConstF32, ConstF64, ConstI32, ConstI64, Drop, F32, F64, GlobalGet, GlobalSet, I32, I64,
    InBlock, InIf, InLoop, Load, LocalGet, LocalSet, Numeric, Plain, Return, Store, Then, Unreachable, code-Code as Code
from RattleIntegers.Integer use negsuc, pos
from std.List use List, [], map, ◌++◌, ◌∷◌
from std.Path use refl, ◌≡◌

before : World
before = record { global = 0; memory = λ _. 0; size = 65536; nans = λ _. 0 }

-- The result, the global and the windows, or nothing if it trapped.
seen : Ended → List ℕ
seen (gives results world) =
    map raw results ++ world.global ∷ map (λ at. read 8 world.memory at) [ WINDOWS ]
seen _ = []

"""


def in_wasmtime(modules):
    script = ['(module $print (import "spectest" "print_i64" (func $p (param i64))) (func (export "p") (param i64) (call $p (local.get 0))))']
    script.append('(register "print" $print)')
    for index, it in enumerate(modules):
        first, second, third = it.arguments
        reads = " ".join(f"(call $p (i64.load (i32.const {at})))" for at in SEEN)
        script += [
            f'(module $m{index} binary "{text(it.bytes())}")',
            f'(register "m{index}" $m{index})',
            f'(module (import "print" "p" (func $p (param i64))) (import "m{index}" "f" (func $f (param i64 i64 i32) (result i64)))'
            f' (import "m{index}" "memory" (memory 1)) (import "m{index}" "g" (global $g (mut i32)))'
            f' (func (export "mark") (call $p (i64.const -1)) (call $p (i64.const {index})))'
            f' (func (export "run") (local $it i64) (local.set $it (call $f (i64.const {first}) (i64.const {second}) (i32.const {third})))'
            f" (call $p (i64.const -2)) (call $p (local.get $it)) (call $p (i64.extend_i32_u (global.get $g))) {reads}))",
            '(invoke "mark")',
            '(invoke "run")',
        ]
    with tempfile.NamedTemporaryFile("w", suffix=".wast") as file:
        file.write("\n".join(script))
        file.flush()
        done = subprocess.run(["wasmtime", "wast", file.name], capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"wasmtime didn't run the script: {done.stderr[-2000:]}")
    words = [int(it) for it in re.findall(r"^(-?\d+): i64$", done.stdout, re.M)]
    answers, at = [], 0
    for index in range(len(modules)):
        assert words[at : at + 2] == [-1, index], (index, words[at : at + 4])
        at += 2
        if at < len(words) and words[at] == -2:
            answers.append([it % (1 << 64) for it in words[at + 1 : at + 3 + len(SEEN)]])
            at += 3 + len(SEEN)
        else:
            answers.append([])
    return answers


NODE = """
import { createInterface } from "node:readline";
for await (const line of createInterface({ input: process.stdin })) {
  const { module, first, second, third, windows } = JSON.parse(line);
  const { exports } = new WebAssembly.Instance(new WebAssembly.Module(Buffer.from(module, "hex")));
  let answer = [];
  try {
    const it = exports.f(BigInt(first), BigInt(second), third);
    const view = new DataView(exports.memory.buffer);
    answer = [BigInt.asUintN(64, it), exports.g.value >>> 0, ...windows.map((at) => view.getBigUint64(at, true))].map(String);
  } catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) throw error;
  }
  process.stdout.write(`${JSON.stringify(answer)}\\n`);
}
"""


def in_v8(modules):
    lines = []
    for it in modules:
        first, second, third = it.arguments
        lines.append(json.dumps({"module": it.bytes().hex(), "first": str(first), "second": str(second), "third": third, "windows": SEEN}))
    done = subprocess.run(["node", "--input-type=module", "-e", NODE], input="\n".join(lines), capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"V8 didn't run them: {done.stderr[-2000:]}")
    return [[int(word) for word in json.loads(it)] for it in done.stdout.splitlines()]


def in_antt(modules, answers, change=lambda text: text):
    """What AnTT says of the cases that the definition gets wrong, after a change to it."""
    (RATTLE.parent / ".tmp").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=RATTLE.parent / ".tmp", prefix="wasm-random.") as root:
        crate = Path(root) / "wasm"
        for part in ("src", "specs", "proofs"):
            copytree(RATTLE / "wasm" / part, crate / part)
        definition = crate / "specs/Run.antt"
        definition.write_text(change(definition.read_text()))
        lines = [HEADER.replace("WINDOWS", ", ".join(map(str, SEEN)))]
        for index, (it, answer) in enumerate(zip(modules, answers)):
            lines += it.terms(index, answer)
        (crate / "proofs/Random.antt").write_text("\n".join(lines))
        library = crate / "proofs/Lib.antt"
        library.write_text(library.read_text().replace("pub mod ", "pub mod Random\npub mod ", 1))
        command = [RATTLE / "snek.sh", "check", "--raw", "--only", "leb", crate]
        done = subprocess.run(command, capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr


def checked(count, seed):
    """Modules, and what both engines say of them."""
    source = random.Random(seed)
    modules = [Module(source) for _ in range(count)]
    with ThreadPoolExecutor(2) as pool:
        wasmtime, v8 = pool.submit(in_wasmtime, modules), pool.submit(in_v8, modules)
        answers = wasmtime.result()
        for index, (ours, theirs) in enumerate(zip(answers, v8.result(), strict=True)):
            if ours != theirs:
                sys.exit(f"the engines differ on module {index}: {ours} and {theirs}\n{modules[index].bytes().hex()}")
    return modules, answers


PLANTED = [
    # What an instruction computes.
    ("shl a b = some (a * 2 ^ (b % width) % 2 ^ width)", "shl a b = some (a * 2 ^ b % 2 ^ width)"),
    ("compares _ lt_u a b = ltb a b", "compares _ lt_u a b = leb a b"),
    ("push (i64 (bits_of 64 (as_signed 32 a))) machine", "push (i64 a) machine"),
    ("binary operator a b others)", "binary operator b a others)"),
    # Memory.
    ("cond (leb (at + count) rest.world.size) (push", "cond (leb at rest.world.size) (push"),
    ("(2 , λ n. i32 (bits_of 32 (as_signed 16 n)))", "(2 , i32)"),
    # Jumps and calls.
    ("leave outer (jumps zero machine) = goes (record machine { stack = outer })", "leave outer (jumps zero machine) = jumps zero machine"),
    ("suc less ↦ jumps less after ]", "suc less ↦ goes (record after { stack = outer }) ]"),
    ("(calls function (reverse (take count machine.stack)) machine.world)", "(calls function (take count machine.stack) machine.world)"),
    ("gives (reverse (take count machine.stack)) machine.world", "gives (take count machine.stack) machine.world"),
]


def planted():
    """Has AnTT compare copies of the definition, each with an error."""
    modules, answers = checked(200, 1)
    text = (RATTLE / "wasm/specs/Run.antt").read_text()
    for old, _ in PLANTED:
        if text.count(old) != 1:
            sys.exit(f"specs/Run.antt doesn't have this exactly once, so update PLANTED:\n{old}")
    with ThreadPoolExecutor(4) as pool:
        runs = [pool.submit(in_antt, modules, answers, lambda text, it=it: text.replace(*it)) for it in PLANTED]
        failures = []
        for (_, new), run in zip(PLANTED, runs):
            status, printed = run.result()
            if status == 0 or "proofs/Random.antt" not in printed:
                failures.append(f"nothing sees this error, or it is no definition: {new}\n{printed[:2000]}")
            else:
                print(f"seen: {new}")
    if failures:
        sys.exit("\n".join(failures))


def main():
    if sys.argv[1:] == ["--planted"]:
        return planted()
    count, seed = (int(it) for it in [*sys.argv[1:], *["300", "1"][len(sys.argv) - 1 :]])
    modules, answers = checked(count, seed)
    status, printed = in_antt(modules, answers)
    trapped = sum(not it for it in answers)
    uses = Counter(byte for it in modules for byte in it.used)
    print(f"{count} modules, of which {trapped} trap, with {len(uses)} different instructions")
    if status != 0:
        sys.exit(f"specs/Run.antt differs:\n{printed[:4000]}")
    print("specs/Run.antt gives the same as wasmtime and V8")


if __name__ == "__main__":
    main()
