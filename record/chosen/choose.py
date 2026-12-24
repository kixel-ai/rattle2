#!/usr/bin/env python3
"""choose.py [--all] PACKAGE TEST

Picks the recorded cases that Miri runs of a test which has them from `chosen::lines` or `chosen::made`, and writes them to
tests/miri/TEST.txt in the package's folder, which the test gives to that. They are the cheapest found that reach all the code
which the cases of the present list do, or with --all, which any case does. A new test's first list has the index of each case
that Miri ran before on a line, or just `0` for --all.

Each case runs natively in a process of its own, with rustc's coverage. Miri has the vector registers of SSE2, and none with
`--cfg mir2rs_scalar`, so the same is done for both builds. A region of the code counts once for each function that rustc made of
it, so for each type of a generic one, and once for each build.

Two cases that reach the same code can still differ to Miri, so the smallest and the largest of each kind of case that the
target is from are always in. Then comes the case that adds the most regions for its cost, until none adds any. The cost is
how many instructions it runs natively, which Miri's own time follows."""

import functools
import hashlib
import json
import multiprocessing
import os
import platform
import re
import struct
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
HOST = "x86_64-unknown-linux-gnu"
BUILDS = {"vectors": "", "scalar": "--cfg mir2rs_scalar"}
# This may share the host with others.
LANES = max(1, (os.cpu_count() or 2) // 2)
# One of each of BUILDS, which the processes that measure get by `fork`.
BUILT = []


def output_of(command, **options):
    done = subprocess.run(command, capture_output=True, text=True, **options)
    if done.returncode != 0:
        sys.exit(f"{' '.join(map(str, command))} ended with {done.returncode}:\n{done.stdout[-4000:]}{done.stderr[-4000:]}")
    return done.stdout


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
    """How often each region of a function's code ran, as a function of its counters. This is a record of LLVM's "Coverage Mapping
    Format", https://llvm.org/docs/CoverageMappingFormat.html. `llvm-cov` can say it too, but takes a second for each run."""
    reader = Reader(data)
    files = [reader.next() for _ in range(reader.next())]
    expressions = [(reader.next(), reader.next()) for _ in range(reader.next())]
    regions = []
    for _ in files:
        for _ in range(reader.next()):
            head = reader.next()
            is_code = head & 3 != 0 or head == 0
            if head & 3 == 0 and head & 4 == 0 and head >> 3 not in (0, 2):
                sys.exit(f"a region of kind {head >> 3} is new")
            # The lines and columns, of which the last says that a region is a gap between others.
            is_code &= [reader.next() for _ in range(4)][3] >> 31 == 0
            regions.append(head if is_code else None)
    if reader.at != len(data):
        sys.exit("a function's regions end elsewhere than its record")

    def value(counter, counts):
        kind, index = counter & 3, counter >> 2
        if kind == 0:
            return 0
        if kind == 1:
            return counts[index]
        left, right = (value(it, counts) for it in expressions[index])
        return left - right if kind == 2 else left + right

    return len(regions), lambda counts: [(it, value(head, counts)) for it, head in enumerate(regions) if head is not None]


class Build:
    """The test's program, built one way."""

    def __init__(self, package, test, flags, scratch):
        self.test, self.scratch = test, scratch
        flags = f"-Cinstrument-coverage --cfg mir2rs_choosing {flags}".strip()
        # With a target, Cargo builds no build script with these flags.
        command = ["cargo", "test", "-q", "--no-run", "--tests", "-p", package, "--target", HOST, "--message-format", "json-render-diagnostics"]
        said = output_of(command, cwd=REPO, env=os.environ | {"RUSTFLAGS": flags})
        programs = [json.loads(it).get("executable") for it in said.splitlines() if it.startswith("{")]
        programs = [it for it in programs if it]
        has = [it for it in programs if f"{test}: test" in output_of([it, "--list"], env=self.environment("list")).splitlines()]
        if len(has) != 1:
            sys.exit(f"{len(has)} programs of {package} have a test {test}")
        self.program = has[0]
        section = scratch / "covfun"
        output_of([tool("llvm-objcopy"), f"--dump-section=__llvm_covfun={section}", self.program, scratch / "copy"])
        data, at = section.read_bytes(), 0
        # Of each function, by the hashes of its name and its shape, the number of its first region and how often each ran.
        self.codes, self.regions = {}, 0
        # The first region of each that ran, by its name.
        self.firsts = {}
        while at < len(data):
            name, size, shape, _ = struct.unpack_from("<QIQQ", data, at)
            count, code = code_of(data[at + 28 : at + 28 + size])
            self.codes[name, shape] = self.regions, code
            self.regions += count
            at = (at + 28 + size + 7) & ~7

    def environment(self, name):
        return os.environ | {"LLVM_PROFILE_FILE": str(self.scratch / f"{name}.profraw")}

    def run(self, name, cases, is_checked=False):
        """What the test prints, how many instructions it runs with these cases, and how often each region. With None for them it
        runs none, and prints which there are."""
        environment = self.environment(name)
        environment.pop("MIR2RS_CASES", None)
        if cases is not None:
            environment["MIR2RS_CASES"] = ",".join(map(str, cases))
        raw, merged, spent = (self.scratch / f"{name}.{it}" for it in ("profraw", "profdata", "spent"))
        # Unscaled, as a program that moved to another kind of core would otherwise count twice.
        counting = ["perf", "stat", "--no-scale", "-x,", "-e", "instructions:u", "-o", spent]
        said = output_of([*counting, self.program, self.test, "--exact", "--nocapture"], cwd=REPO, env=environment)
        # A line for each kind of core that the host has.
        instructions = sum(int(it.split(",")[0]) for it in spent.read_text().splitlines() if it[:1].isdigit())
        if instructions == 0:
            sys.exit("perf counted no instructions, which /proc/sys/kernel/perf_event_paranoid may forbid")
        output_of([tool("llvm-profdata"), "merge", "-sparse", raw, "-o", merged])
        counts = self.counts(output_of([tool("llvm-profdata"), "show", "--all-functions", "--counts", merged]))
        if is_checked and counts != self.by_llvm(merged):
            sys.exit("llvm-cov counts other regions than this does, so LLVM's format changed")
        for it in (raw, merged, spent):
            it.unlink()
        return said, instructions, counts

    def counts(self, shown):
        """How often each region ran, by its number, from what `llvm-profdata show` says of the counters."""
        counts = {}
        for it in re.finditer(r"^  (\S+):\n    Hash: 0x(\w+)\n    Counters: (\d+)\n    Function count: (\d+)\n    Block counts: \[(.*)\]$", shown, re.M):
            name, shape, count, first, others = it.groups()
            counters = [int(first), *(int(it) for it in others.split(", ") if it)]
            if len(counters) != int(count):
                sys.exit(f"{name} hasn't {count} counters")
            key = int.from_bytes(hashlib.md5(name.encode()).digest()[:8], "little"), int(shape, 16)
            first, code = self.codes[key]
            self.firsts[name] = first
            counts.update((first + at, ran) for at, ran in code(counters) if ran > 0)
        return counts

    def by_llvm(self, merged):
        """The same, as `llvm-cov` says it."""
        shown = output_of([tool("llvm-cov"), "export", self.program, f"-instr-profile={merged}", "-skip-expansions", "-skip-branches"])
        counts = {}
        for function in json.loads(shown)["data"][0]["functions"]:
            for index, region in enumerate(function["regions"]):
                # The fifth is how often it ran, and the eighth what it is: 0 is code.
                if region[7] == 0 and region[4] > 0:
                    counts[self.firsts[function["name"]] + index] = region[4]
        return counts


def measure(case):
    """The regions that the test reaches with a case in each build, as the bits of a number, and the instructions in the first."""
    return measured(str(case), [case])


def measured(name, cases, is_checked=False):
    regions, instructions = 0, []
    for build in BUILT:
        _, spent, counts = build.run(name, cases, is_checked)
        instructions.append(spent)
        bits = bytearray(build.regions // 8 + 1)
        for it in counts:
            bits[it // 8] |= 1 << it % 8
        regions = regions << 8 * len(bits) | int.from_bytes(bits, "little")
    return regions, instructions[0]


def tool(name, found={}):
    if name not in found:
        root = output_of(["rustc", "--print", "sysroot"], cwd=REPO).strip()
        found[name] = f"{root}/lib/rustlib/{HOST}/bin/{name}"
    return found[name]


def said_by(text):
    """The hash of the recorded files, and of each case the kind and size, a hash of its input, and where its lines start."""
    recorded = [it.split()[1] for it in text.splitlines() if it.startswith("recorded ")]
    if len(recorded) != 1:
        sys.exit(f"the test asked `chosen` for its cases {len(recorded)} times")
    cases = re.findall(r"^case (\d+) (\S*) (\S*):((?: \d+)*)$", text, re.M)
    names = [hashlib.sha256(f"{kind} {given}".encode()).hexdigest()[:16] for _, kind, given, _ in cases]
    return recorded[0], [(kind, int(size)) for size, kind, *_ in cases], names, [starts for *_, starts in cases]


def found_again(rows, names):
    """The cases of the present list, by index. Others may have come before one since, so it is the one with the same input. A
    list that somebody began has only indices."""
    places, lost = {name: index for index, name in reversed([*enumerate(names)])}, []
    found = set()
    for index, *rest in rows:
        name = rest[0] if rest else None
        if name is None and int(index) < len(names):
            found.add(int(index))
        elif name in places:
            found.add(places[name])
        else:
            lost.append(index)
    if lost:
        problem = f"the list's cases {', '.join(lost)} are no longer recorded, so nothing says all that Miri has to reach"
        sys.exit(f"{problem}. Use --all, or make the list only indices of the cases to reach as much as, one on a line")
    return sorted(found)


def ends(cases, tried):
    """The smallest and the largest of each kind of the cases at these indices."""
    kinds = {}
    for index in tried:
        kind, size = cases[index]
        kinds.setdefault(kind, []).append((size, index))
    return {end(of)[1] for of in kinds.values() for end in (min, max)}


def pick(regions, costs, first, before):
    """The cases to run, by index, of those with these regions and costs. The first ones are always in. The rest is the cheaper of
    what adds the most regions for its cost, one after another, and of the cases before if they reach it all."""
    whole = union(regions)

    def pruned(picked):
        for it in sorted(picked - first, key=lambda it: -costs[it]):
            if not regions[it] & ~union(regions[other] for other in picked - {it}):
                picked = picked - {it}
        return picked

    picked, reached = set(first), union(regions[it] for it in first)
    left = dict(enumerate(regions))
    while left := {it: new for it, had in left.items() if (new := had & ~reached)}:
        best = max(left, key=lambda it: (left[it].bit_count() / costs[it], -it))
        picked.add(best)
        reached |= regions[best]
    ways = [pruned(picked)]
    if union(regions[it] for it in before) == whole:
        ways.append(pruned(first | set(before)))
    return sorted(min(ways, key=lambda way: sum(costs[it] for it in way)))


def union(regions):
    return functools.reduce(int.__or__, regions, 0)


def main(package, test, is_all):
    if (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        sys.exit("this runs the x86-64 Linux programs that Miri interprets, so it needs such a host")
    metadata = json.loads(output_of(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=REPO))
    folders = [Path(it["manifest_path"]).parent for it in metadata["packages"] if it["name"] == package]
    if len(folders) != 1:
        sys.exit(f"the workspace has no package {package}")
    path = folders[0] / f"tests/miri/{test}.txt"
    if not path.is_file():
        sys.exit(f"the test has to give `chosen::lines` {path.relative_to(REPO)}, so make that first, with an index on each line")
    rows = [it.split() for it in path.read_text().splitlines() if it[:1].isdigit()]
    with tempfile.TemporaryDirectory() as scratch:
        for name, flags in BUILDS.items():
            (Path(scratch) / name).mkdir()
            BUILT.append(Build(package, test, flags, Path(scratch) / name))
        recorded, cases, names, starts = said_by(BUILT[0].run("none", None)[0])
        least = BUILT[0].run("none", [])[1]
        every = range(len(cases))
        before = [] if is_all else found_again(rows, names)
        with ProcessPoolExecutor(LANES, multiprocessing.get_context("fork")) as lanes:
            found = dict(zip(every, lanes.map(measure, every)))
        # Less what the test runs without a case.
        costs = [max(1, found[it][1] - least) for it in every]
        then, of_all = (union(found[it][0] for it in of) for of in (before, every))
        wanted = of_all if is_all else then
        picked = pick([found[it][0] & wanted for it in every], costs, ends(cases, every if is_all else before), before)
        # Together, as the test runs them.
        reached = measured("picked", picked, is_checked=True)[0]
        if missed := wanted & ~reached:
            sys.exit(f"the picked cases together miss {missed.bit_count()} regions that they reach one by one")
    show = lambda name, of, them: print(f"{name:6} {len(of):5} cases reach {them.bit_count():6} regions in {sum(costs[it] for it in of) / 1e6:9.1f} million instructions")
    show("all", every, of_all)
    if not is_all:
        show("before", before, then)
    show("now", picked, reached)
    command = " ".join(["just miri-cases", *(["--all"] if is_all else []), package, test])
    lines = [f"# `{command}` chose these cases for Miri: the index of each, a hash of its input, and where its lines start."]
    lines += [f"command {command}", f"recorded {recorded}", f"cases {len(cases)}", *(f"{it} {names[it]}{starts[it]}" for it in picked)]
    path.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    words = [it for it in sys.argv[1:] if it != "--all"]
    if len(words) != 2:
        sys.exit(__doc__)
    main(*words, is_all="--all" in sys.argv)
