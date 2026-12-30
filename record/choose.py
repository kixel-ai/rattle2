#!/usr/bin/env python3
"""choose.py CRATES_DIR CRATE PACKAGE ANSWERS FUNCTION...

Picks the cases of CRATES_DIR/CRATE/mir/cases.txt, for `just record`. ANSWERS is a file with what the original answers, with a line
`FUNCTION INPUT ANSWER` for each input, or empty. CRATES_DIR/CRATE/cases.py prints more inputs, or CRATES_DIR/cases.py if the crate has
neither. Each of those is a line `[FUNCTION] INPUT [keep]`: for all functions without a name, and always picked with `keep`.
The FUNCTIONs are those that Rattle's interpreter runs.

A function gets inputs of its own. The candidates are all that anything prints for any function, and the picked ones reach each
region and each side of each branch that all of them do, in the Rust that PACKAGE makes of the crate: with vector registers and
without, and counted once for each type of a generic function. It prefers those that the original answered. Among those it takes
what adds the most for its cost, which is how often all counters went up. Then it adds inputs that run some code another number
of times, up to MOST or until they would cost too much. It says which of them Miri runs, which are as many as it has the time for.
`just mir CRATE` has the interpreter answer the rest.

This needs x86-64 Linux, and a test of each function under its own name that calls `record::replay`."""

import array
import collections
import functools
import hashlib
import json
import multiprocessing
import os
import pickle
import platform
import re
import struct
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
HOST = "x86_64-unknown-linux-gnu"
BUILDS = {"vectors": "--cfg mir2rs_test_sets", "scalar": "--cfg mir2rs_scalar"}
# This may share the host with others.
LANES = int(os.environ.get("LANES", max(1, (os.cpu_count() or 2) // 2)))
# A function has this many cases if its candidates differ enough.
MOST = 48
# Those beyond what reaches all the code cost at most this much together, or this part of what all candidates do.
SPARE, PART = 2_000_000, 1 / 20
# What Miri runs of a function costs at most this much, unless each costs more. That takes it about 90 seconds.
MIRI = 20_000_000


def output_of(command, **options):
    done = subprocess.run(command, capture_output=True, text=True, **options)
    if done.returncode != 0:
        sys.exit(f"{' '.join(map(str, command))} ended with {done.returncode}:\n{done.stdout[-4000:]}{done.stderr[-4000:]}")
    return done.stdout


@functools.cache
def tool(name):
    root = output_of(["rustc", "--print", "sysroot"], cwd=REPO).strip()
    return f"{root}/lib/rustlib/{HOST}/bin/{name}"


# ---- The candidates.


class Candidate:
    def __init__(self, given):
        self.input = given
        # What the original answers.
        self.answer = None
        self.is_kept = False


def candidates(crates_dir, crate, answers, functions):
    """Of each function that has cases, its candidates by their inputs. The original also answers for some that the interpreter
    doesn't run, which only have those."""
    own, everywhere = {it: {} for it in functions}, {}

    def add(function, given, answer=None, is_kept=False):
        it = own.setdefault(function, {}).setdefault(given, Candidate(given))
        it.is_kept |= is_kept
        if answer is not None:
            if it.answer not in (None, answer):
                sys.exit(f"the original answers {function} {given} with {it.answer} and {answer}")
            it.answer = answer

    if answers:
        for line in Path(answers).read_text().splitlines():
            function, given, answer, *keep = line.split(" ")
            if keep not in ([], ["keep"]):
                sys.exit(f"`{line}` isn't an answer")
            add(function, given, answer, bool(keep))
            # What has a name of its own for being too long for the interpreter is for no other.
            if not function.endswith("_long"):
                everywhere[given] = None
    script = crate / "cases.py"
    if script.exists() or not answers:
        script = script if script.exists() else crates_dir / "cases.py"
        for line in output_of([sys.executable, "-I", script], cwd=REPO).splitlines():
            line, is_kept = line.removesuffix(" keep"), line.endswith(" keep")
            function, _, given = line.rpartition(" ")
            if function:
                if function not in functions:
                    sys.exit(f"{script} names {function}, which the interpreter doesn't run")
                add(function, given, is_kept=is_kept)
                continue
            everywhere[given] = None
            for it in functions if is_kept else ():
                add(it, given, is_kept=True)
    for function in functions:
        for given in everywhere:
            add(function, given)
    return {function: [*found.values()] for function, found in own.items()}


# ---- LLVM's coverage.

# How many numbers a process keeps of what it knows, for its memory.
KEPT = 4_000_000
# How many inputs a process measures at once, for the same.
INPUTS = 256
# A number of a part of the code, times this, has room for how often it ran.
ABOUT = 1 << 32


def bucket(count):
    """Counts of one bucket are about the same number of times."""
    return min(count.bit_length(), 12) if count > 3 else count


class Reader:
    """Numbers as LLVM writes them, 7 bits to a byte."""

    def __init__(self, data):
        self.data, self.at = data, 0

    def next(self):
        value = shift = 0
        while True:
            byte = self.data[self.at]
            self.at += 1
            value |= (byte & 127) << shift
            shift += 7
            if byte < 128:
                return value


def code_of(data):
    """The parts of a function's code, and how often each ran as a function of its counters: a region of the code, or one of the two
    sides of a branch. This is a record of LLVM's "Coverage Mapping Format",
    https://llvm.org/docs/CoverageMappingFormat.html. `llvm-cov` can say it too, but takes a second for each run."""
    reader = Reader(data)
    files = [reader.next() for _ in range(reader.next())]
    expressions = [(reader.next(), reader.next()) for _ in range(reader.next())]
    parts, regions, branches = [], 0, 0
    for _ in files:
        for _ in range(reader.next()):
            head = reader.next()
            kind = head >> 3 if head & 7 == 0 else 0
            sides = [reader.next(), reader.next()] if kind == 4 else []
            if kind not in (0, 2, 4):
                sys.exit(f"a region of kind {kind} is new")
            # The lines and columns, of which the last says that a region is a gap between others.
            is_gap = [reader.next() for _ in range(4)][3] >> 31 != 0
            if kind == 4:
                # Neither side has a counter where rustc knows that nothing runs it, and `llvm-cov` leaves that out.
                if not any(sides):
                    continue
                parts += [(("branch", branches, side), it) for side, it in enumerate(sides)]
                branches += 1
            else:
                if head & 7 != 4 and kind == 0 and not is_gap:
                    parts.append((("region", regions, 0), head))
                regions += 1
    if reader.at != len(data):
        sys.exit("a function's regions end elsewhere than its record")

    def value(counter, counts):
        kind, index = counter & 3, counter >> 2
        if kind == 0:
            return 0
        if kind == 1:
            return counts.get(index, 0)
        left, right = (value(it, counts) for it in expressions[index])
        return left - right if kind == 2 else left + right

    return [it[0] for it in parts], lambda counts: [value(head, counts) for _, head in parts]


def sections(path):
    """Where each section of a program is in memory, and its bytes."""
    data = Path(path).read_bytes()
    table, size, count, names = (*struct.unpack_from("<Q", data, 40), *struct.unpack_from("<HHH", data, 58))
    heads = [struct.unpack_from("<IIQQQQ", data, table + size * it) for it in range(count)]
    texts = heads[names][4]
    found = {}
    for name, kind, _, address, offset, length in heads:
        name = data[texts + name : data.index(b"\0", texts + name)].decode()
        found[name] = address, length, data[offset : offset + length] if kind != 8 else b""
    return found


class Build:
    """The package's tests, built one way."""

    def __init__(self, package, name, flags):
        flags = f"-Cinstrument-coverage -Zcoverage-options=branch --cfg mir2rs_choosing {flags}".strip()
        # With a target, Cargo builds no build script with these flags. LLVM's branches are still unstable in rustc.
        # By its manifest, as a crate from elsewhere can have the same name.
        manifest = REPO / "generated" / package / "Cargo.toml"
        command = ["cargo", "test", "-q", "--no-run", "--tests", "--manifest-path", manifest, "--target", HOST, "--message-format", "json-render-diagnostics"]
        # Each in a folder of its own, as Cargo has one build at a time in one.
        folder = REPO / ".tmp/record" / name
        said = output_of(command, cwd=REPO, env=os.environ | {"RUSTFLAGS": flags, "RUSTC_BOOTSTRAP": "1", "CARGO_TARGET_DIR": str(folder)})
        programs = [json.loads(it).get("executable") for it in said.splitlines() if it.startswith("{")]
        self.tests, self.shapes = {}, {}
        for it in filter(None, programs):
            listed = output_of([it, "--list"], env=os.environ | {"LLVM_PROFILE_FILE": "/dev/null"})
            for test in re.findall(r"^(\S+): test$", listed, re.M):
                self.tests.setdefault(test, []).append(it)

    def program(self, function):
        """The program with the test of a function, and what is known of its code."""
        found = self.tests.get(function, [])
        if len(found) != 1:
            sys.exit(f"{len(found)} programs have a test {function}, which `record::agree!` makes")
        if found[0] not in self.shapes:
            self.shapes[found[0]] = Shape(found[0])
        return self.shapes[found[0]]


class Shape:
    """Which counters a program has, and what they say."""

    # As LLVM's InstrProfData.inc has it: hashes of the name and the shape, where the counters are from here, and how many. The
    # rest is nothing here.
    RECORD = struct.Struct("<QQQ32xI12x")

    def __init__(self, path):
        self.path = path
        found = sections(path)
        codes = {}
        _, _, data = found["__llvm_covfun"]
        at = 0
        while at < len(data):
            name, size, shape, _ = struct.unpack_from("<QIQQ", data, at)
            codes[name, shape] = data[at + 28 : at + 28 + size]
            at = (at + 28 + size + 7) & ~7
        start, length, _ = found["__llvm_prf_cnts"]
        # Of each counter, the function that has it and its place there.
        self.owners, self.functions, self.parts = [None] * (length // 8), [], []
        base, _, data = found["__llvm_prf_data"]
        for at in range(0, len(data), self.RECORD.size):
            name, shape, offset, count = self.RECORD.unpack_from(data, at)
            first = (base + at + offset - start) % 2**64
            if first % 8 != 0 or first // 8 + count > len(self.owners):
                sys.exit("LLVM's record of a function changed")
            if (name, shape) not in codes:
                continue
            for it in range(count):
                self.owners[first // 8 + it] = len(self.functions), it
            parts, code = code_of(codes[name, shape])
            self.functions.append((len(self.parts), code))
            self.parts += [(name, *it) for it in parts]
        self.known, self.kept = {}, 0

    def ran(self, counts, about=bucket):
        """Each part of the code that ran, and about how often, as one number."""
        own = {}
        for at, count in counts.items():
            if owner := self.owners[at]:
                own.setdefault(owner[0], {})[owner[1]] = count
        found = array.array("Q")
        for index, counters in own.items():
            key = index, about, tuple(sorted(counters.items()))
            if key not in self.known:
                if self.kept > KEPT:
                    self.known, self.kept = {}, 0
                first, code = self.functions[index]
                self.known[key] = array.array("Q", [(first + at) * ABOUT + about(it) for at, it in enumerate(code(counters)) if it > 0])
                self.kept += len(self.known[key]) + len(counters)
            found += self.known[key]
        return found

    def check(self, function, given, scratch):
        """Fails unless `llvm-cov` counts the same for one input."""
        raw, merged, counts, inputs = (scratch / f"checked.{it}" for it in ("profraw", "profdata", "counts", "inputs"))
        # The test adds to it.
        counts.unlink(missing_ok=True)
        inputs.write_text(f"0 {given}\n")
        environment = os.environ | {"RECORD_CHECKS": "1", "LLVM_PROFILE_FILE": str(raw), "RECORD_INPUTS": str(inputs), "RECORD_COUNTS": str(counts)}
        output_of([self.path, function, "--exact"], cwd=REPO, env=environment)
        output_of([tool("llvm-profdata"), "merge", "-sparse", raw, "-o", merged])
        shown = output_of([tool("llvm-cov"), "export", self.path, f"-instr-profile={merged}", "-skip-expansions"])
        theirs, names = {}, {}
        for it in json.loads(shown)["data"][0]["functions"]:
            name = names.setdefault(it["name"], int.from_bytes(hashlib.md5(it["name"].encode()).digest()[:8], "little"))
            # The fifth is how often it ran, and the eighth what it is: 0 is code.
            theirs |= {(name, "region", at, 0): region[4] for at, region in enumerate(it["regions"]) if region[7] == 0 and region[4] > 0}
            theirs |= {(name, "branch", at, side): branch[4 + side] for at, branch in enumerate(it["branches"]) for side in range(2) if branch[4 + side] > 0}
        # What runs after the input is in the profile too, and only in `record`.
        ours = self.ran(read_counts(counts)[0], lambda it: min(it, ABOUT - 1))
        ours = {self.parts[it // ABOUT]: it % ABOUT for it in ours}
        if not ours or any(theirs.get(part, 0) < count for part, count in ours.items()):
            differs = [(part, count, theirs.get(part)) for part, count in ours.items() if theirs.get(part, 0) < count]
            sys.exit(f"llvm-cov counts other regions than this does, so LLVM's format changed: {differs[:5]}")
        return len(ours), len(theirs)


def read_counts(path):
    """How often each counter went up, by the number of the input. One that ran twice has the sum."""
    data, at, found = Path(path).read_bytes(), 0, {}
    pair = struct.Struct("<IQ")
    while at < len(data):
        number, count = struct.unpack_from("<II", data, at)
        own = found.setdefault(number, {})
        end = at + 8 + count * pair.size
        for it, up in pair.iter_unpack(data[at + 8 : end]):
            own[it] = own.get(it, 0) + up
        at = end
    return found


def measure(shape, function, inputs, scratch):
    """For each of these inputs, by its number, what ran how often, and what that cost."""
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        given, counts = Path(folder) / "inputs", Path(folder) / "counts"
        given.write_text("".join(f"{number} {it}\n" for number, it in inputs))
        environment = os.environ | {"LLVM_PROFILE_FILE": "/dev/null", "RECORD_INPUTS": str(given), "RECORD_COUNTS": str(counts)}
        output_of([shape.path, function, "--exact"], cwd=REPO, env=environment)
        found = read_counts(counts)
        if len(found) != len(inputs):
            sys.exit(f"the test {function} ran {len(found)} of {len(inputs)} inputs")
        return {number: (shape.ran(it), sum(it.values())) for number, it in found.items()}


# ---- What is picked.


def union(parts):
    return functools.reduce(int.__or__, parts, 0)


def pick(found, reached, often, costs):
    """The numbers of the candidates to take, by the parts that each reaches and how often, as the bits of numbers."""
    every = range(len(found))
    whole = union(reached)
    answered = [it for it in every if found[it].answer is not None]
    first = {it for it in every if found[it].is_kept}
    # Two that reach the same code can still differ, so the shortest and the longest are in.
    spare = max(SPARE, sum(costs) * PART)
    cheap = [it for it in answered or every if costs[it] <= spare / 8]
    if cheap:
        size = lambda it: (len(found[it].input), found[it].input)
        first |= {min(cheap, key=size), max(cheap, key=size)}
    picked = set(first)

    def cover(pool, parts, wanted, is_enough=lambda: False):
        had = union(parts[it] for it in picked)
        left = {it: parts[it] & wanted for it in pool if it not in picked}
        while not is_enough() and (left := {it: new for it, own in left.items() if (new := own & ~had)}):
            best = max(left, key=lambda it: (left[it].bit_count() / costs[it], -it))
            picked.add(best)
            had |= parts[best]

    # Those that the original answered as far as they go, and then any.
    cover(answered, reached, whole)
    cover(every, reached, whole)
    for it in sorted(picked - first, key=lambda it: (found[it].answer is not None, -costs[it])):
        if not reached[it] & ~union(reached[other] for other in picked - {it}):
            picked.remove(it)
    spent = sum(costs[it] for it in picked)
    is_enough = lambda: len(picked) >= MOST or sum(costs[it] for it in picked) - spent > spare
    small = lambda pool: [it for it in pool if costs[it] <= spare / 8]
    for pool in (answered, every):
        cover(small(pool), often, -1, is_enough)
    if union(reached[it] for it in picked) != whole:
        sys.exit("the picked cases reach less than all do")
    # Those that Miri runs: what adds the most for its cost, as far as its time goes.
    shown, had, spent = set(), 0, 0
    while left := {it: new for it in picked if spent + costs[it] <= MIRI and (new := reached[it] & ~had)}:
        best = max(left, key=lambda it: (left[it].bit_count() / costs[it], -it))
        shown.add(best)
        had |= reached[best]
        spent += costs[best]
    if not shown:
        shown = {min(picked, key=lambda it: (costs[it], it))}
        had, spent = (union(of[it] for it in shown) for of in (reached, costs))
    order = sorted(picked, key=lambda it: (len(found[it].input), found[it].input))
    return order, whole, shown, had, spent


# Of each program, for the processes that measure, which get it by `fork`.
SHAPES = {}


def lane(work):
    """Measures some of a function's candidates. What they did is large, so it goes to a file."""
    function, name, inputs, scratch = work
    done = measure(SHAPES[function, name], function, inputs, scratch)
    path = scratch / f"{function}.{name}.{inputs[0][0]}"
    path.write_bytes(pickle.dumps(done))
    return path


def choose(work):
    """Picks a function's cases, by what each candidate did in each build."""
    function, found, files = work
    costs = [0] * len(found)
    # The parts that each candidate reaches, and those with how often, as the bits of a number.
    reached, often = [0] * len(found), [0] * len(found)
    code, counts = {}, {}
    for name, path in files:
        build = [*BUILDS].index(name) << 60
        for it, (ran, cost) in pickle.loads(path.read_bytes()).items():
            costs[it] += cost
            for masks, bits, parts in ((reached, code, (part // ABOUT for part in ran)), (often, counts, ran)):
                places = [bits.setdefault(build | part, len(bits)) for part in parts]
                own = bytearray(len(bits) // 8 + 1)
                for at in places:
                    own[at >> 3] |= 1 << (at & 7)
                masks[it] |= int.from_bytes(own, "little")
        path.unlink()
    picked, whole, shown, had, least = pick(found, reached, often, [max(1, it) for it in costs])
    spent = sum(costs[it] for it in picked)
    # Nor has Miri the time for these.
    is_long = function.endswith("_long")
    lines = [(f"{function} {found[it].input}", found[it].answer, it in shown and not is_long) for it in picked]
    said = f"{function:18} {len(picked):4} of {len(found):5} cases reach {whole.bit_count():6} parts for {spent / 1e6:7.2f} million, and Miri's {len(shown):2} reach {had.bit_count() / max(1, whole.bit_count()):4.0%} for {least / 1e6:5.2f}"
    return lines, said


def main(crates_dir, crate, package, answers, functions):
    if (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        sys.exit("this runs x86-64 Linux programs, so it needs such a host")
    crates_dir = REPO / crates_dir
    crate = crates_dir / crate
    found = candidates(crates_dir, crate, answers, functions)
    recorded = crate / "mir/cases.txt"
    # The tests of a new crate include it.
    recorded.parent.mkdir(exist_ok=True)
    # A new crate has no cases yet, but its generated interpreter test includes
    # the file. Give that build an empty, sibling-hashed file without leaving a
    # partial MIR edit behind. `proof::committed` intentionally rejects an
    # unlisted sibling, so touching only cases.txt is no longer sufficient.
    hash_path = recorded.parent / "rpkg.sha256"
    old_cases = recorded.read_bytes() if recorded.exists() else None
    old_hashes = hash_path.read_bytes() if hash_path.exists() else None
    temporary_hash = old_hashes is not None and old_cases is None
    if old_cases is None:
        recorded.write_bytes(b"")
    if temporary_hash:
        lines = old_hashes.splitlines(keepends=True)
        digest = hashlib.sha256(old_cases or b"").hexdigest().encode()
        listed = False
        for index, line in enumerate(lines):
            if line.rstrip(b"\r\n").endswith(b"  cases.txt"):
                lines[index] = digest + b"  cases.txt\n"
                listed = True
                break
        if not listed:
            lines.append(digest + b"  cases.txt\n")
        hash_path.write_bytes(b"".join(lines))
    try:
        with ThreadPoolExecutor(len(BUILDS)) as each:
            builds = dict(zip(BUILDS, each.map(lambda it: Build(package, *it), BUILDS.items())))
        folder = REPO / ".tmp"
        folder.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=folder) as scratch:
            scratch = Path(scratch)
            for name, build in builds.items():
                for function in found:
                    SHAPES[function, name] = build.program(function)
                function, own = next((it, own) for it, own in found.items() if own)
                SHAPES[function, name].check(function, own[0].input, scratch)
            work = []
            for function, own in found.items():
                inputs = [(number, it.input) for number, it in enumerate(own)]
                size = min(INPUTS, max(8, len(inputs) // LANES + 1))
                # Next to each other they often cost about the same, so each part has some of all.
                parts = range(max(1, -(-len(inputs) // size)))
                work += [(function, name, inputs[it :: len(parts)], scratch) for name in BUILDS for it in parts]
            with ProcessPoolExecutor(LANES, multiprocessing.get_context("fork")) as lanes:
                files, choices = {}, {}
                left = collections.Counter(it[0] for it in work)
                for (function, name, *_), path in zip(work, lanes.map(lane, work)):
                    files.setdefault(function, []).append((name, path))
                    left[function] -= 1
                    if left[function] == 0:
                        choices[function] = lanes.submit(choose, (function, found[function], files.pop(function)))
                chosen = [choices[it].result() for it in found]
    except BaseException:
        if old_cases is None:
            recorded.unlink(missing_ok=True)
        if temporary_hash:
            hash_path.write_bytes(old_hashes)
        raise
    for _, said in chosen:
        print(said)
    # What the interpreter answered before, so that a run which picks the same changes nothing.
    old = {}
    before = old_cases.decode() if old_cases is not None else ""
    for line in before.splitlines():
        case, answer = line.split(" ")[:2], line.split(" ")[2:]
        if answer and answer[0] != "miri" and "oracle" not in answer[1:]:
            old[" ".join(case)] = answer[0]
    text = ""
    for case, answer, is_shown in (it for lines, _ in chosen for it in lines):
        parts = [case, f"{answer} oracle" if answer is not None else old.get(case), "miri" if is_shown else None]
        text += " ".join(it for it in parts if it is not None) + "\n"
    if text and before == text:
        print(f"{crate} has the same cases as before")
        if temporary_hash:
            hash_path.write_bytes(old_hashes)
        return
    new_cases = text.encode()
    recorded.write_bytes(new_cases)
    # The selected cases are not proven until `just mir` reruns Rattle and
    # rewrites the package hash. Restore the temporary entry for a new crate
    # and leave an existing hash untouched, so every unproved edit remains
    # rejected by proof::committed.
    if temporary_hash:
        hash_path.write_bytes(old_hashes)
    print(f"{crate} has new cases. Run `just mir {Path(crate).name}`")


if __name__ == "__main__":
    if len(sys.argv) < 6:
        sys.exit(__doc__)
    main(*sys.argv[1:5], sys.argv[5:])
