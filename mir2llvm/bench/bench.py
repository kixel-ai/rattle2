#!/usr/bin/env python3
"""bench.py (run | compile) [--runs N] [--cgus N[,N...]] [--allocator NAME=OBJECT] [CRATE...]

Compares `mir2llvm` with `mir2rs` through `rustc`, and on x86-64 Linux with Rattle's own compiler at -O3, on one program
for each crate, `bench_CRATE`. `just llvm-bench` runs it, with `emit` and `hosted` built for release.

Where Rattle's compiler runs, which is Linux, that program is also one whole of MIR, which `mir2llvm` compiles as `examples/hosted.rs`
does. It crosses to C only for its runtime, as Rattle's own. The other builds of ours call each function through C. No proof covers
the program around the crate, and all builds have to print the same.

`run` counts what a round of the program takes, less what it takes with no rounds: instructions, cycles, wall time and peak
RSS, with the range of all runs. `run.json` also has what no rounds take. `compile` does the same for each step from MIR to an
object, from nothing and after an edit. Hosted builds can be expanded with `MIR2LLVM_BENCH_CGUS=1,4,64` and allocator object
paths in `MIR2LLVM_BENCH_MIMALLOC` and `MIR2LLVM_BENCH_HEAP`. Each file of results says what it is of: the commits, the tools and
what they were given, the host, and the hash of each input."""

import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import threading
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Both parts can run at once, each in its own folder and on its own core.
PART = sys.argv[1] if len(sys.argv) > 1 else ""
OUT = ROOT / ".tmp/mir2llvm-bench" / PART
MAC = sys.platform == "darwin"
X64 = os.uname().machine == "x86_64"
EXAMPLES = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).absolute() / "release/examples"
EMIT = EXAMPLES / "emit"
HOSTED = EXAMPLES / "hosted"
# Each writes what it was given to the file that `LOG` names, and runs the real one.
TOOLS = OUT / "tools"
LOG = "MIR2LLVM_BENCH_LOG"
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


def external_folders():
    """The pinned source checkouts that local benchmark crates may depend on."""
    root = tomllib.loads((ROOT / "snek.toml").read_text())
    cache = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "snek" / "git"
    found = {}
    for name, pin in root.get("external", {}).items():
        path = cache / pin["rev"] / pin["path"]
        if not (path / "snek.toml").is_file():
            raise SystemExit(f"the external {name} is absent at {path}; run `snek fetch --sources`")
        found[name] = path
    return found


# The environment of what this thread runs, if it isn't ours.
LOCAL = threading.local()


def output(*command, **options):
    env = getattr(LOCAL, "env", None)
    done = subprocess.run([str(it) for it in command], capture_output=True, text=True, cwd=ROOT, env=env, **options)
    if done.returncode:
        sys.exit(f"{command}: {done.returncode}\n{done.stdout[-2000:]}{done.stderr[-4000:]}")
    return done.stdout


def logged():
    """Puts a program before each tool on the path that writes down its arguments."""
    shutil.rmtree(TOOLS, ignore_errors=True)
    TOOLS.mkdir(parents=True)
    for name in (
        "clang",
        "llc",
        "llvm-link",
        "opt",
        "llvm-lto2",
        "ld.lld",
        "ld64.lld",
        "rustc",
    ):
        tool = TOOLS / name
        real = shutil.which(name) or sys.exit(f"there is no {name}")
        tool.write_text(f"""#!/bin/sh
[ -z "${{{LOG}:-}}" ] || echo "{name} $*" >>"${LOG}"
exec {real} "$@"
""")
        tool.chmod(0o755)
    if plain := os.environ.get("MIR2LLVM_CLANG"):
        tool = TOOLS / "plain-clang"
        tool.write_text((TOOLS / "clang").read_text().replace(shutil.which("clang"), plain))
        tool.chmod(0o755)
        os.environ["MIR2LLVM_CLANG"] = str(tool)
    os.environ["PATH"] = f"{TOOLS}:{os.environ['PATH']}"


def hashes(paths):
    """The SHA-256 of each file there is."""
    found = {}
    for path in paths:
        if not path:
            continue
        path = Path(path).resolve()
        try:
            name = str(path.relative_to(ROOT))
        except ValueError:
            # Allocator objects normally live in /nix/store, outside the
            # checkout. Keep their content hash while avoiding a path error.
            name = f"external/{path.name}/{hashlib.sha256(str(path).encode()).hexdigest()}"
        found[name] = hashlib.sha256(path.read_bytes()).hexdigest()
    return found


def subject():
    """What all results of this run are of."""
    changed = output("git", "status", "--porcelain", "--untracked-files=no").splitlines()
    if MAC:
        cpu = output("sysctl", "-n", "machdep.cpu.brand_string").strip()
    else:
        found = {it["field"]: it["data"] for it in json.loads(output("lscpu", "-J"))["lscpu"]}
        cpu = found.get("Model name:", "unknown")
    return {
        "commit": output("git", "rev-parse", "HEAD").strip(),
        "changed": changed,
        "rattle": tomllib.loads((ROOT / "snek.toml").read_text())["rattle"]["commit"],
        "llvm": re.search(r"LLVM version (\S+)", output("opt", "--version"))[1],
        "clang": output("clang", "--version").splitlines()[0],
        "rustc": output("rustc", "--version").strip(),
        "cpu": cpu,
        "os": platform.platform(),
    }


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
        watch = [shutil.which("time") or "/usr/bin/time", "-l"]
    else:
        events = [f"{unit}/{it}/u" if unit else f"{it}:u" for it in ("instructions", "cycles")]
        perf = Path(shutil.which("perf")).resolve()
        watch = [
            perf, "stat", "-j", "--log-fd", "2", "-e", ",".join([*events, "task-clock"]), "--",
            shutil.which("time") or "/usr/bin/time", "-f", "MIR2LLVM_RSS=%M",
        ]
    command = [str(it) for it in [*core, *inside, *watch, *command]]
    started = time.monotonic_ns()
    with open(stdin or os.devnull, "rb") as source:
        done = subprocess.run(command, stdin=source, capture_output=True, text=True, cwd=ROOT)
    elapsed = time.monotonic_ns() - started
    if done.returncode:
        sys.exit(f"{command}: {done.returncode}\n{done.stderr[-4000:]}")
    if MAC:
        found = {name: int(it) for it, name in re.findall(r"(\d+)  (instructions retired|cycles elapsed)", done.stderr)}
        # BSD time reports bytes as `N  maximum resident set size`; GNU time
        # reports KiB with the label after the number. Keep the benchmark's
        # RSS unit as bytes on both paths.
        match = re.search(r"maximum resident set size \(kbytes\):\s*(\d+)", done.stderr)
        if match is not None:
            rss = int(match[1]) * 1024
        else:
            match = re.search(r"^\s*(\d+)\s+maximum resident set size\s*$", done.stderr, re.MULTILINE)
            if match is None:
                raise RuntimeError("time did not report maximum resident set size")
            rss = int(match[1])
        return [found["instructions retired"], found["cycles elapsed"], elapsed, rss], done.stdout
    lines = [json.loads(it) for it in done.stderr.splitlines() if it.startswith("{")]
    instructions, cycles, _clock = [float(it["counter-value"]) for it in lines]
    rss = int(re.search(r"MIR2LLVM_RSS=(\d+)", done.stderr)[1]) * 1024
    return [instructions, cycles, elapsed, rss], done.stdout


def many(count, *command, before=None, **options):
    """The fewest counters and wall time, the peak RSS, and the largest wall time."""
    found = []
    for _ in range(count):
        if before:
            before()
        found.append(measure(*command, **options)[0])
    return [min(it[index] for it in found) for index in range(3)] + [
        max(it[3] for it in found),
        max(it[2] for it in found),
    ]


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
    folders.update(external_folders())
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
        words.append(",".join([f"{it.name}=/crates/{it.name}/src/{root}.rt", "core", "std", "arena", *below]))
    build = ["/stdlib/rattle", "build", "--output", "/proofs/rattle", "--unproved", "-O3", "--crate-name", folders[-1].name]
    return sandbox("--proofs-in", folder, *binds), [*build, "--library-crates", ",".join(LIBRARY), *words]


# What snek/src/manifest.rs says of Rattle's own library.
LIBRARY = {
    "core": [],
    "os": ["core"],
    "access": ["core", "os"],
    "global": ["core"],
    "alloc": ["core", "global"],
    "heap": ["core", "access", "os"],
    "std": ["core", "access", "alloc", "global", "heap", "os"],
    "arena": ["core"],
}


def prepare(crate, options=()):
    folder = OUT / crate
    folder.mkdir(parents=True, exist_ok=True)
    source = f"rattle/{crate}"
    exports = output(EMIT, source, "--package", folder).split()
    output(EMIT, source, "--rust", folder / "from-mir2rs")
    target = f"{'mac' if MAC else 'linux'}-{'x64' if X64 else 'arm64'}"
    return folder, [source, "--target", target, *(word for it in exports for word in ("--export", it))]


def package(crate, folder):
    """The MIR of the whole benchmark, as `snek` gives it to `mir2llvm` for a program with no proof."""
    into = folder / "package"
    shutil.rmtree(into, ignore_errors=True)
    folders = sources(crate)
    binds, script = [], []
    library = [f"--library-crates {','.join(LIBRARY)}"]
    known = [f"/stdlib/crates/{it}" for it in ("core", "std", "arena")]
    for it in folders:
        root = "main" if it == folders[-1] else "lib"
        # A crate's name as Rattle has it, which is also its file's.
        own = f"/proofs/{it.name}"
        sees = [f"--interface {path}.rti --codegen-interface {path}.rtc" for path in known]
        words = " ".join([f"--crate-name {it.name}", *library, *sees, f"/crates/{it.name}/src/{root}.rt"])
        script.append(f"/stdlib/rattle interface --output {own}.rti --codegen-output {own}.rtc {words}")
        script.append(f"/stdlib/rattle bodies --output {own}.rtb {words}")
        binds += ["--ro-bind", it, f"/crates/{it.name}"]
        known.append(own)
    program = folders[-1].name
    bodies = [f"/stdlib/crates/{it}.rtb" for it in LIBRARY] + [f"/proofs/{it.name}.rtb" for it in folders]
    tools = "/stdlib"
    if X64:
        # Only the library for ARM64 comes with these two.
        tools = "/tools"
        binds += ["--ro-bind", ROOT / ".tmp/proofs", tools]
    script.append(f"{tools}/join /tmp/all {program} {' '.join(bodies)}")
    script.append(f"{tools}/mirtext program /tmp/all {program}::main os::thread_local::destroy_all >/proofs/program.json")
    output(*sandbox("--proofs-in", into, *binds), "bash", "-euc", "\n".join(script))
    return into / "program.json"


def variants(crate, folder, options, cpu, whole):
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

    def hosted_variants():
        cgus = [int(it) for it in os.environ.get("MIR2LLVM_BENCH_CGUS", "1,4,64").split(",")]
        allocators = ["system"]
        allocators.extend(
            name
            for name in ("mimalloc", "heap")
            if os.environ.get(f"MIR2LLVM_BENCH_{name.upper()}")
        )
        found = {}
        for units in cgus:
            ltos = ["none"] if units == 1 else ["none", "thin"]
            for lto in ltos:
                for allocator in allocators:
                    name = f"`mir2llvm`, whole, {units} CGUs, {lto}, {allocator}{suffix}"

                    def build(units=units, lto=lto, allocator=allocator):
                        into = place(f"mir2llvm, whole {units} {lto} {allocator}{suffix}")
                        words = ["--facts", "all", "--level", "3", "--lto", lto, *( ["--cpu", cpu] if cpu else [])]
                        if allocator != "system":
                            words += ["--allocator", f"{allocator}:{os.environ[f'MIR2LLVM_BENCH_{allocator.upper()}']}"]
                        output(HOSTED, *words, "--program", whole, f"bench_{crate}::main", str(units), into / "bench")
                        # The runtime and what starts the program are in it too.
                        return into / "bench", into / "bench"

                    found[name] = build
        return found

    # What each kind of fact does alone doesn't depend on the processor.
    names = ["none", "all"] if cpu else list(FACTS)
    both = {f"`mir2rs`{suffix}": rust, f"`mir2rs` as C{suffix}": exports}
    both |= {f"`mir2llvm`, {it}{suffix}": lambda it=it: ours(it) for it in names}
    return both | (hosted_variants() if whole else {})


def allocator_inputs():
    """Allocator objects whose bytes affect hosted benchmark outputs."""
    return [
        Path(path)
        for name in ("MIMALLOC", "HEAP")
        if (path := os.environ.get(f"MIR2LLVM_BENCH_{name}"))
    ]


def run(crates, runs):
    rows = []
    for crate in crates:
        folder, options = prepare(crate)
        whole = None if MAC else package(crate, folder)
        source = ROOT / "mir2llvm/src/runtime.c"
        # Nix's `clang` adds a stack protector, which neither compiler here does.
        flags = ["-O2", "-std=c23", "-fPIC", "-ffunction-sections", "-fno-stack-protector"]
        runtime = ["clang", *flags, "-c", source, "-o", folder / "runtime.o"]
        output(*runtime)
        builds = {}
        for cpu in ["", "x86-64-v3"] if X64 else [""]:
            builds |= variants(crate, folder, options, cpu, whole)
        if X64 and not MAC:
            inside, build = with_rattle(crate, folder / "rattle")
            builds["Rattle x86-64-v3"] = lambda: (output(*inside, *build), (folder / "rattle/rattle", None))[1]
        commands = {}

        def make(name):
            log = folder / f"{re.sub(r'\W+', '-', name)}.log"
            log.unlink(missing_ok=True)
            LOCAL.env = os.environ | {LOG: str(log)}
            made = builds[name]()
            commands[name] = log.read_text().splitlines() if log.exists() else []
            if name.startswith("Rattle"):
                # Nothing of ours is on the path inside.
                commands[name].append(" ".join(map(str, [*inside, *build])))
            elif "mir2llvm" in name and "whole" not in name:
                commands[name].append(" ".join(map(str, runtime)))
            return made

        with ThreadPoolExecutor(4) as pool:
            programs = dict(zip(builds, pool.map(make, builds)))
        # The recorded cases, for a program that reads some.
        has_cases = "stdin" in (folder / "bench.rs").read_text()
        cases = folder / "inputs.txt" if has_cases else None
        if has_cases:
            # It gives each input to each function, whichever has it as a case.
            lines = (ROOT / f"rattle/{crate}/mir/cases.txt").read_text().splitlines()
            cases.write_text("".join(f"{it}\n" for it in dict.fromkeys(line.split(" ")[1] for line in lines)))
        inputs = [cases, whole, ROOT / f"rattle/{crate}/mir/rpkg.sha256", source, ROOT / "mir2llvm/src/hosted.c", ROOT / "mir2llvm/src/hosted.h", *allocator_inputs()]
        inputs += sorted((ROOT / f"mir2llvm/bench/bench_{crate}/src").glob("*.rt"))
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
            row = dict(
                crate=crate,
                name=name,
                text=result and text_of(result),
                binary=Path(path).stat().st_size if Path(path).is_file() else None,
                instructions=least[0] / count,
            )
            row |= dict(
                cycles=least[1] / count,
                least=least[2] / count,
                most=most / count,
                rss=max(it[3] for it in found[name]),
            )
            row |= dict(rounds=rounds, startup=empty, commands=commands[name], inputs=hashes(inputs))
            rows.append(row)
            print(show(row), flush=True)
    return rows


def sandbox(*options):
    """Where Rattle runs, and what it compiled. `perf` looks for the processor's counters in /sys."""
    return ["rattle/sandbox.sh", "--offline", "--empty-home", "--ro-bind", "/sys", "/sys", *options]


def show(row):
    if "steps" in row:
        return f"| `{row['crate']}` | {row['name']} | {row['steps']} |"
    size = f"{row['text']:,}" if row["text"] else ""
    binary = f"{row['binary']:,}" if row.get("binary") else ""
    rss = f" | {row['rss'] / (1_000_000 if MAC else 1024):,.0f}" if "rss" in row else ""
    numbers = f"{size} | {binary} | {row['instructions']:,.0f} | {row['cycles']:,.0f} | {row['least']:,.0f}–{row['most']:,.0f}{rss}"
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
        whole = None if MAC else package(crate, folder)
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
                given = [first, *(command for _, command in then)]
                rows.append(cost(crate, f"{name}, {when}" if "debug" in name else name, steps, given, mirs))
        if whole:
            build = [HOSTED, "--facts", "all", "--level", "3", "--program", whole, f"bench_{crate}::main", "1", folder / "timed-whole"]
            rows.append(cost(crate, "mir2llvm -O3, whole and linked", {"all": many(runs, *build)}, [build], [whole, *allocator_inputs()]))
            cgus = [int(it) for it in os.environ.get("MIR2LLVM_BENCH_CGUS", "1,4,64").split(",")]
            allocators = ["system"] + [
                name
                for name in ("mimalloc", "heap")
                if os.environ.get(f"MIR2LLVM_BENCH_{name.upper()}")
            ]
            for units in cgus:
                for lto in (["none"] if units == 1 else ["none", "thin"]):
                    for allocator in allocators:
                        build = [HOSTED, "--facts", "all", "--level", "3", "--lto", lto]
                        if allocator == "system":
                            build += ["--allocator", "system"]
                        else:
                            build += ["--allocator", f"{allocator}:{os.environ[f'MIR2LLVM_BENCH_{allocator.upper()}']}"]
                        build += ["--program", whole, f"bench_{crate}::main", str(units), folder / f"timed-whole-{units}-{lto}-{allocator}"]
                        rows.append(cost(crate, f"mir2llvm -O3, whole {units} CGUs {lto} {allocator}", {"all": many(runs, *build)}, [build], [whole, *allocator_inputs()]))
        if X64 and not MAC:
            inside, build = with_rattle(crate, folder / "rattle")
            rows.append(cost(crate, "Rattle -O3, from source", {"all": many(runs, *build, inside=inside)}, [build], []))
    return rows


def cost(crate, name, steps, commands, inputs):
    """Billions of instructions, wall milliseconds and peak RSS, for each step and together."""
    total = [sum(it) for it in zip(*steps.values())]
    parts = ", ".join(f"{step} {numbers[2] / 1e6:,.0f}" for step, numbers in steps.items())
    rss = max(numbers[3] for numbers in steps.values())
    text = f"{total[0] / 1e9:,.2f} | {total[2] / 1e6:,.0f}–{total[4] / 1e6:,.0f} ms | {rss / (1_000_000 if MAC else 1024):,.0f} RSS | {parts}"
    row = dict(crate=crate, name=name, steps=text, numbers=steps, rss=rss)
    row |= dict(commands=[[str(it) for it in command] for command in commands], inputs=hashes(inputs))
    print(show(row), flush=True)
    return row


def main():
    words = sys.argv[1:]
    runs = 5
    if "--runs" in words:
        at = words.index("--runs")
        runs = int(words[at + 1])
        del words[at : at + 2]
    if "--cgus" in words:
        at = words.index("--cgus")
        os.environ["MIR2LLVM_BENCH_CGUS"] = words[at + 1]
        del words[at : at + 2]
    while "--allocator" in words:
        at = words.index("--allocator")
        name, path = words[at + 1].split("=", 1)
        if name not in ("mimalloc", "heap") or not path:
            sys.exit("--allocator is NAME=OBJECT for mimalloc or heap")
        os.environ[f"MIR2LLVM_BENCH_{name.upper()}"] = path
        del words[at : at + 2]
    if not words or words[0] not in ("run", "compile") or any(it not in CRATES for it in words[1:]):
        sys.exit(__doc__)
    # Benchmark builds read Rattle sources for the whole dependency closure.
    # Populate the pinned external checkouts before resolving that closure.
    subprocess.run([str(ROOT / "rattle/snek.sh"), "fetch", "--sources"], check=True, stdout=subprocess.DEVNULL)
    external_folders()
    OUT.mkdir(parents=True, exist_ok=True)
    of = subject()
    print("\n".join(f"{name}: {it}" for name, it in of.items()), end="\n\n")
    if words[0] == "run":
        logged()
    if X64 and not MAC:
        # `package` runs these, which Rattle compiles.
        for it in ("mirtext", "corpus"):
            output("rattle/sandbox.sh", "--offline", "--proofs", "python3", "-I", "/ours/steps.py", it)
    head = {
        "run": "| Crate | Compiler | Bytes of code | Binary bytes | Instructions | Cycles | ns | Peak RSS |\n|---|---|---:|---:|---:|---:|---:|---:|",
        "compile": "| Crate | Compiler | 10⁹ instructions | CPU ms | Each step |\n|---|---|---:|---:|---|",
    }
    print(head[words[0]])
    rows = {"run": run, "compile": compile_all}[words[0]](words[1:] or list(CRATES), runs)
    (OUT / f"{words[0]}.json").write_text(json.dumps({"subject": of, "rows": rows}, indent=1))


main()
