#!/usr/bin/env python3
"""bench.py (run | compile) [--runs N] [CRATE...]

Compares `mir2llvm` with `mir2rs` through `rustc`, and on x86-64 Linux with Rattle's own compiler at -O3, on one program
for each crate, `bench_CRATE`. `just llvm-bench` runs it, with `emit` built for release.

`run` counts what a round of the program takes, less what it takes with no rounds: instructions and cycles, which a busy
host changes little, and the time of the processor, with the range of all runs. `compile` does the same for each step from
MIR to an object, from nothing and after an edit."""

import json
import os
import re
import resource
import shutil
import subprocess
import sys
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Both parts can run at once, each in its own folder and on its own core.
PART = sys.argv[1] if len(sys.argv) > 1 else ""
OUT = ROOT / ".tmp/mir2llvm-bench" / PART
MAC = sys.platform == "darwin"
X64 = os.uname().machine == "x86_64"
EMIT = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release/examples/emit"
# About as many rounds as take 0.1 seconds, and what the program gets.
CRATES = {
    "spike": ["200"],
    "varint": ["1000"],
    "wire_simd": ["20000", "20000"],
    "h264_transform": ["100000"],
    "moq_wire": ["1"],
    "moq_track": ["30"],
}
FACTS = {
    "none": ["--facts", "none"],
    "wraps": ["--facts", "wraps"],
    "casts": ["--facts", "casts"],
    "values": ["--facts", "values"],
    "all": ["--facts", "all"],
}


def output(*command, **options):
    done = subprocess.run([str(it) for it in command], capture_output=True, text=True, cwd=ROOT, **options)
    if done.returncode:
        sys.exit(f"{command}: {done.returncode}\n{done.stdout[-2000:]}{done.stderr[-4000:]}")
    return done.stdout


def pinned():
    """One of the fast cores, as those of a hybrid processor count apart."""
    fast = Path("/sys/devices/cpu_core/cpus")
    if MAC:
        return [], ""
    if fast.exists():
        last = int(re.split("[-,]", fast.read_text().strip())[-1])
        return ["taskset", "-c", str(last - (PART == "compile"))], "cpu_core"
    return ["taskset", "-c", "1"], ""


def measure(*command, stdin=None, inside=()):
    """Instructions, cycles and nanoseconds of the processor that a command took, with all that it started, but not what it is
    inside of."""
    core, unit = pinned()
    if MAC:
        watch = ["/usr/bin/time", "-l"]
    else:
        events = [f"{unit}/{it}/u" if unit else f"{it}:u" for it in ("instructions", "cycles")]
        perf = Path(shutil.which("perf")).resolve()
        watch = [perf, "stat", "-j", "--log-fd", "2", "-e", ",".join([*events, "task-clock"]), "--"]
    command = [str(it) for it in [*core, *inside, *watch, *command]]
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    with open(stdin or os.devnull, "rb") as source:
        done = subprocess.run(command, stdin=source, capture_output=True, text=True, cwd=ROOT)
    if done.returncode:
        sys.exit(f"{command}: {done.returncode}\n{done.stderr[-4000:]}")
    if MAC:
        found = {name: int(it) for it, name in re.findall(r"(\d+)  (instructions retired|cycles elapsed)", done.stderr)}
        # What `time` prints of this is in hundredths of a second.
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        clock = after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime
        return [found["instructions retired"], found["cycles elapsed"], clock * 1e9], done.stdout
    lines = [json.loads(it) for it in done.stderr.splitlines() if it.startswith("{")]
    instructions, cycles, clock = [float(it["counter-value"]) for it in lines]
    return [instructions, cycles, clock * 1e6], done.stdout


def many(count, *command, before=None, **options):
    """The fewest of each number, and the most nanoseconds."""
    found = []
    for _ in range(count):
        if before:
            before()
        found.append(measure(*command, **options)[0])
    return [min(it) for it in zip(*found)] + [max(it[2] for it in found)]


def object_of(folder, name, options, level="3"):
    """Compiles our module to an object, whose functions the linker can drop, as `rustc`'s."""
    module, code, result = (folder / f"{name}.{it}" for it in ("ll", "bc", "o"))
    module.write_text(output(EMIT, *options))
    output("opt", f"-passes=default<O{level}>", module, "-o", code)
    output("llc", f"-O{level}", "-filetype=obj", "-relocation-model=pic", "-function-sections", "-data-sections", code, "-o", result)
    return result


def rustc(source, name, *options):
    command = ["rustc", "--edition=2024", "-Copt-level=3", "-Ccodegen-units=1", "-Awarnings", f"--crate-name={name}", source]
    output(*command, *options)


def text_of(path):
    """The bytes of its code."""
    lines = output("llvm-size", "-A", path).splitlines()
    return sum(int(it.split()[1]) for it in lines if it.startswith((".text", "__text")))


def crates_below(crate, program_deps=False):
    """The folders of a crate and all that it uses, those first."""
    folders = {it.parent.name: it.parent for it in ROOT.glob("rattle/**/snek.toml")}
    seen = []

    def visit(name, include_program_deps=False):
        if name not in seen:
            manifest = tomllib.loads((folders[name] / "snek.toml").read_text())
            for it in manifest.get("deps", []):
                visit(it)
            if include_program_deps:
                for it in manifest.get("program-deps", []):
                    visit(it)
            seen.append(name)

    visit(crate, program_deps)
    return [folders[it] for it in seen]


def sources(crate):
    """The folders that Rattle's own compiler gets. The benchmark uses a program as a library."""
    folders = crates_below(crate, program_deps=True)
    if (folders[-1] / "src/main.rt").exists():
        copy = OUT / "library" / crate
        shutil.rmtree(copy, ignore_errors=True)
        shutil.copytree(folders[-1], copy)
        text = (copy / "src/main.rt").read_text()
        (copy / "src/lib.rt").write_text(re.sub(r"(?m)^fn main\(\)", "fn unused_main()", text))
        (copy / "src/main.rt").unlink()
        folders[-1] = copy
    return [*folders, ROOT / f"mir2llvm/bench/bench_{crate}"]


def with_rattle(crate, folder):
    """What compiles the benchmark by Rattle itself, without its proofs, and the sandbox for that."""
    folders = sources(crate)
    binds, words = [], []
    for name, below in LIBRARY.items():
        words.append(",".join([f"{name}=/stdlib/crates/{name}.rti", *below]))
    for it in folders:
        root = "main" if it == folders[-1] else "lib"
        below = [name.name for name in crates_below(it.name, program_deps=it.name == crate)[:-1]] if it != folders[-1] else [i.name for i in folders[:-1]]
        binds += ["--ro-bind", it, f"/crates/{it.name}"]
        words.append(",".join([f"{it.name}=/crates/{it.name}/src/{root}.rt", "core", "std", *below]))
    build = ["/stdlib/rattle", "build", "--output", "/proofs/rattle", "--unproved", "-O3", "--crate-name", folders[-1].name]
    return sandbox("--proofs-in", folder, *binds), [*build, "--library-crates", ",".join(LIBRARY), *words]


# What snek/src/manifest.rs says of Rattle's own library.
LIBRARY = {
    "core": [],
    "os": ["core"],
    "access": ["core", "os"],
    "heap": ["core", "access", "os"],
    "global": ["core"],
    "alloc": ["core", "global"],
    "std": ["core", "access", "alloc", "global", "heap", "os"],
}


def prepare(crate, options=()):
    folder = OUT / crate
    folder.mkdir(parents=True, exist_ok=True)
    source = f"rattle/{crate}"
    exports = output(EMIT, source, "--package", folder).split()
    output(EMIT, source, "--rust", folder / "from-mir2rs")
    target = f"{'mac' if MAC else 'linux'}-{'x64' if X64 else 'arm64'}"
    return folder, [source, "--target", target, *(word for it in exports for word in ("--export", it))]


def variants(crate, folder, options, cpu):
    """What builds each of ours and of `mir2rs`'s, and gives its program and the object of the C functions."""
    suffix = f" {cpu}" if cpu else ""
    target = [f"-Ctarget-cpu={cpu}"] if cpu else []

    def place(name):
        into = folder / re.sub(r"\W+", "-", name + suffix)
        into.mkdir(exist_ok=True)
        return into

    def rust():
        into = place("mir2rs")
        rustc(folder / "from-mir2rs/lib.rs", crate, "--crate-type=rlib", f"-o{into}/lib{crate}.rlib", *target)
        rustc(folder / "bench.rs", "bench", "--crate-type=bin", f"-L{into}", f"--extern={crate}", f"-o{into}/bench", *target)
        return into / "bench", None

    # The rest makes the same calls of C, so that only what is behind them differs.
    def calls(into, *extra):
        rustc(folder / "src/lib.rs", crate, "--crate-type=rlib", f"-o{into}/lib{crate}.rlib", *target)
        rustc(into / "bench.rs", "bench", "--crate-type=bin", f"-L{into}", f"--extern={crate}", f"-o{into}/bench", *target, *extra)
        return into / "bench"

    def exports():
        into = place("mir2rs as C")
        rustc(folder / "from-mir2rs/c.rs", "exports", "--crate-type=rlib", f"-o{into}/libexports.rlib", *target)
        text = (folder / "bench.rs").read_text()
        (into / "bench.rs").write_text(text.replace("\nuse ", "\nextern crate exports as _;\nuse ", 1))
        return calls(into), into / "libexports.rlib"

    def ours(name):
        into = place(name)
        result = object_of(into, "ours", [*options, *FACTS[name], *(["--cpu", cpu] if cpu else [])])
        shutil.copy(folder / "bench.rs", into)
        return calls(into, *(f"-Clink-arg={it}" for it in (result, folder / "runtime.o", "-lm"))), result

    # What each kind of fact does alone doesn't depend on the processor.
    names = ["none", "all"] if cpu else list(FACTS)
    both = {f"`mir2rs`{suffix}": rust, f"`mir2rs` as C{suffix}": exports}
    return both | {f"`mir2llvm`, {it}{suffix}": lambda it=it: ours(it) for it in names}


def run(crates, runs):
    rows = []
    for crate in crates:
        folder, options = prepare(crate)
        source = ROOT / "mir2llvm/src/runtime.c"
        # Nix's `clang` adds a stack protector, which neither compiler here does.
        flags = ["-O2", "-std=c23", "-fPIC", "-ffunction-sections", "-fno-stack-protector"]
        output("clang", *flags, "-c", source, "-o", folder / "runtime.o")
        builds = {}
        for cpu in ["", "x86-64-v3"] if X64 else [""]:
            builds |= variants(crate, folder, options, cpu)
        if X64 and not MAC:
            inside, build = with_rattle(crate, folder / "rattle")
            builds["Rattle x86-64-v3"] = lambda: (output(*inside, *build), (folder / "rattle/rattle", None))[1]
        with ThreadPoolExecutor(4) as pool:
            programs = dict(zip(builds, pool.map(lambda it: it(), builds.values())))
        # The recorded cases, for a program that reads some.
        has_cases = "stdin" in (folder / "bench.rs").read_text()
        cases = folder / "inputs.txt" if has_cases else None
        if has_cases:
            # It gives each input to each function, whichever has it as a case.
            rows = (ROOT / f"rattle/{crate}/mir/cases.txt").read_text().splitlines()
            cases.write_text("".join(f"{it}\n" for it in dict.fromkeys(row.split(" ")[1] for row in rows)))
        rounds = CRATES[crate]
        answers = {}
        inside = {name: () for name in programs}
        if "Rattle x86-64-v3" in programs:
            path, _ = programs["Rattle x86-64-v3"]
            inside["Rattle x86-64-v3"] = sandbox("--ro-bind", path, "/program")
            programs["Rattle x86-64-v3"] = "/program", None
        # In turns, so that what else the host does meets all of them.
        found = {name: [] for name in programs}
        for _ in range(runs):
            for name, (path, _) in programs.items():
                numbers, answers[name] = measure(path, *rounds, stdin=cases, inside=inside[name])
                found[name].append(numbers)
        if len(set(answers.values())) != 1 or "0\n" in answers.values():
            sys.exit(f"{crate}: {answers}")
        for name, (path, result) in programs.items():
            empty = many(2, path, *("0" for _ in rounds), stdin=cases, inside=inside[name])
            least = [min(it) - less for it, less in zip(zip(*found[name]), empty)]
            most = max(it[2] for it in found[name]) - empty[2]
            count = int(rounds[0])
            row = dict(crate=crate, name=name, text=result and text_of(result), instructions=least[0] / count)
            rows.append(row | dict(cycles=least[1] / count, least=least[2] / count, most=most / count))
            print(show(rows[-1]), flush=True)
    return rows


def sandbox(*options):
    """Where Rattle runs, and what it compiled. `perf` looks for the processor's counters in /sys."""
    return ["rattle/sandbox.sh", "--offline", "--empty-home", "--ro-bind", "/sys", "/sys", *options]


def show(row):
    if "steps" in row:
        return f"| `{row['crate']}` | {row['name']} | {row['steps']} |"
    size = f"{row['text']:,}" if row["text"] else ""
    numbers = f"{size} | {row['instructions']:,.0f} | {row['cycles']:,.0f} | {row['least']:,.0f}–{row['most']:,.0f}"
    return f"| `{row['crate']}` | {row['name']} | {numbers} |"


def edited(text):
    """The MIR after an edit: a comparison in the middle of it has another limit."""
    limits = list(re.finditer(r"(?<= = )([gl][et] usize _\d+, )(\d+)(?=:usize)", text))
    found = limits[len(limits) // 2]
    return f"{text[:found.start()]}{found[1]}{int(found[2]) + 1}{text[found.end():]}"


def compile_all(crates, runs):
    rows = []
    for crate in crates:
        folder, options = prepare(crate)
        mirs = [folder / "first.mir", folder / "edited.mir"]
        mirs[0].write_text(output("rattle/snek.sh", "inspect", "mir", crate))
        mirs[1].write_text(edited(mirs[0].read_text()))
        module, code, result = (folder / f"timed.{it}" for it in ("ll", "bc", "o"))
        rust = folder / "timed"
        rust.mkdir(exist_ok=True)
        cache = folder / "incremental"
        source = [rust / "c.rs", "--edition=2024", "-Awarnings", "--crate-type=rlib", f"--crate-name={crate}_c", f"-o{result}"]
        release = ["rustc", *source, "-Copt-level=3"]
        debug = ["rustc", *source, "-Cdebuginfo=2", f"-Cincremental={cache}"]
        translate = ["sh", "-c", 'out=$1; shift; exec "$@" >"$out"', "sh", module, EMIT, *options, "--facts", "all", "--mir"]
        to_rust = [EMIT, options[0], "--rust", rust, "--mir"]
        llc = ["llc", "-filetype=obj", "-relocation-model=pic", "-o", result]
        optimize = [("opt", ["opt", "-passes=default<O3>", module, "-o", code]), ("llc", [*llc, "-O3", code])]

        def forget():
            shutil.rmtree(cache, ignore_errors=True)

        for name, first, then in [
            ("mir2llvm -O3", translate, optimize),
            ("mir2llvm -O0", translate, [("llc", [*llc, "-O0", module])]),
            ("mir2rs, release", to_rust, [("rustc", release)]),
            ("mir2rs, debug", to_rust, [("rustc", debug)]),
        ]:
            for when, mir in zip(("from nothing", "after an edit"), mirs):
                if when == "after an edit" and "debug" not in name:
                    continue  # Nothing of the last time is used, so it is the same work.
                steps = {"translate": many(runs, *first, mir)}
                for step, command in then:
                    if "debug" not in name:
                        steps[step] = many(runs, *command)
                    elif when == "from nothing":
                        steps[step] = many(runs, *command, before=forget)
                    else:

                        def back():
                            output(*to_rust, mirs[0])
                            output(*debug)
                            output(*to_rust, mirs[1])

                        steps[step] = many(runs, *command, before=back)
                rows.append(cost(crate, f"{name}, {when}" if "debug" in name else name, steps))
        if X64 and not MAC:
            inside, build = with_rattle(crate, folder / "rattle")
            rows.append(cost(crate, "Rattle -O3, from source", {"all": many(runs, *build, inside=inside)}))
    return rows


def cost(crate, name, steps):
    """Billions of instructions and milliseconds of the processor, for each step and together."""
    total = [sum(it) for it in zip(*steps.values())]
    parts = ", ".join(f"{step} {numbers[2] / 1e6:,.0f}" for step, numbers in steps.items())
    text = f"{total[0] / 1e9:,.2f} | {total[2] / 1e6:,.0f}–{total[3] / 1e6:,.0f} | {parts}"
    row = dict(crate=crate, name=name, steps=text, numbers=steps)
    print(show(row), flush=True)
    return row


def main():
    words = sys.argv[1:]
    runs = 5
    if "--runs" in words:
        at = words.index("--runs")
        runs = int(words[at + 1])
        del words[at : at + 2]
    if not words or words[0] not in ("run", "compile") or any(it not in CRATES for it in words[1:]):
        sys.exit(__doc__)
    OUT.mkdir(parents=True, exist_ok=True)
    head = {
        "run": "| Crate | Compiler | Bytes of code | Instructions | Cycles | ns |\n|---|---|---:|---:|---:|---:|",
        "compile": "| Crate | Compiler | 10⁹ instructions | CPU ms | Each step |\n|---|---|---:|---:|---|",
    }
    print(head[words[0]])
    rows = {"run": run, "compile": compile_all}[words[0]](words[1:] or list(CRATES), runs)
    (OUT / f"{words[0]}.json").write_text(json.dumps(rows, indent=1))


main()
