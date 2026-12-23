"""steps.py stdlib | prove [--executable | --library | --tests | [--unproved] [--foreign | --image [--axiom PATH]...]] CRATE... | trial [--only PREFIX]... CRATE... | mirtext | corpus

Runs in the sandbox, and does with Rattle's command line what Rattle's own Bazel rules do (bazel/proofs.bzl).

  stdlib   checks the logic and proves the standard library, from Rattle's source in this folder, into /stdlib
  prove    proves the crates at /crates/CRATE with /stdlib, into /proofs. Each can use those before it. If the last one
           has a src/main.rt (it may have a src/lib.rt too), it gets a verdict, which writes the MIR that it covers to /proofs/CRATE.mir. With
           --executable, a second verdict writes /proofs/CRATE. With --library, its src/main.rt is left out. With --tests, the last one is a library, which is
           proved with its #[test] functions, and they run. With --unproved, it only compiles the program, into
           /proofs/CRATE-unproved, and proves nothing.
           If a crate calls foreign code, that takes two runs. With --foreign, it proves the crates, and writes what the
           foreign code is linked with into /proofs/CRATE.foreign: imports.o, and SHIMS.rs for each crate that calls Rust.
           With --image, /image is that link's result, and the verdict writes /proofs/CRATE for it, given the axioms. It
           lists those in /proofs/CRATE.axioms. With --unproved too, the last crate may be a library with exports, and
           /proofs/CRATE-unproved is the image with it
  trial    looks for open goals in the last crate alone, with AnTT's cache of the last trial, and proves nothing. With
           --only, just in the functions whose names start so, and not in those that they call. All that it writes stays
           in /trials, which nothing else reads
  mirtext  compiles /ours/mirtext, which no proof covers, into /proofs/mirtext
  corpus   compiles /ours/corpus/join and Rattle's own tests/random, which no proof covers either, into /proofs/join and
           /proofs/random_program

Modeled on scripts/prove of https://github.com/omnet-systems/rattle-http (MIT).
"""

import functools
import hashlib
import os
import re
import shutil
import subprocess
import sys
import threading
import time
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

STDLIB = Path("/stdlib")
PROOFS = Path("/proofs")
# What verdicts wrote, by what they were made from. Only one that covers the last run's crates is in /proofs too.
VERDICTS = PROOFS / "verdicts"
# The proofs of this checkout, for a job with a folder of its own to start from.
SEED = Path("/seed")
TRIALS = Path("/trials")
# What the system's linker made of a program's foreign code.
IMAGE = Path("/image")
# How much stack that code can count on. A TLS handshake needs more than the 100 KiB that it gets by default.
FOREIGN_STACK = ["--foreign-stack", str(1 << 20)]
RATTLE = STDLIB / "rattle"
# The environment and the threads that Rattle's Bazel rules give a proof.
TUNING = "glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000"
THREADS = "12"
# How many steps may run at once. The standard library's largest theorem takes 8 GB.
STEPS = 5
CALL_TABLE = Path("/tmp/call-table")
# What the interface and contracts steps write that a crate above reads, as strace shows, in its steps up to its typing.
SHARED = ["rti", "rtc", "contracts", "contracts.below", "contracts.layouts"]
# What a crate's own steps write, which is no verdict.
OWN = [*SHARED, "contracts.records", "rtb", "rtg", "expansion", "theorem", "typing"]


@dataclass(eq=False)
class Crate:
    name: str
    source: Path
    # The path of what its steps write, without the extension.
    out: Path
    deps: list["Crate"]
    is_library: bool = False
    depth: int | None = None
    const_eval: bool = False
    keeps_tests: bool = False
    unproved: list[str] = field(default_factory=list)

    # A crate with both roots is a library for those after it and for its tests, and a program by itself.
    is_below: bool = False

    @property
    def is_program(self):
        has_library = (self.source / "src/lib.rt").exists()
        return (self.source / "src/main.rt").exists() and not (self.is_below and has_library)

    @property
    def root(self):
        return self.source / ("src/main.rt" if self.is_program else "src/lib.rt")

    def file(self, extension):
        return f"{self.out}.{extension}"

    def below(self):
        """All crates below it, each after its dependencies."""
        found = {}
        for dep in self.deps:
            found |= dict.fromkeys([*dep.below(), dep])
        return list(found)


def standard_library(source):
    """The crates with their attributes, as library/*/BUILD.bazel gives them."""
    crates = {}

    def add(name, deps, **attributes):
        deps = [crates[it] for it in deps.split()]
        crates[name] = Crate(name, source / name, STDLIB / "crates" / name, deps, is_library=True, **attributes)

    unproved = ["any-outline-unproved", "mem-unproved", "object-unproved", "slice-disjoint-unproved"]
    add("core", "", depth=2, unproved=unproved)
    add("os", "core", depth=1)
    add("access", "core os", depth=0)
    add("heap", "core access os", depth=4, const_eval=True)
    add("global", "core")
    add("alloc", "core global", depth=6, const_eval=True, unproved=["alloc-unproved", "object-unproved", "vec-unproved"])
    unproved = ["error-unproved", "object-unproved", "rc-object-counts-unproved", "string-unproved"]
    unproved += ["sync-arc-object-counts-unproved"]
    add("std", "core access alloc global heap os", depth=9, const_eval=True, unproved=unproved)
    return crates


class Processes:
    """The steps that run now, so that a failure can end those that have become useless."""

    def __init__(self):
        self.lock = threading.Lock()
        self.running = set()
        self.is_over = False

    def run(self, command):
        """Its status, and what it prints, or None if it was ended."""
        with self.lock:
            if self.is_over:
                return None
            process = subprocess.Popen(command, env=os.environ | {"GLIBC_TUNABLES": TUNING}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            self.running.add(process)
        printed = process.communicate()[0]
        with self.lock:
            self.running.remove(process)
            return None if self.is_over else (process.returncode, printed)

    def end(self):
        with self.lock:
            self.is_over = True
            for process in self.running:
                process.kill()


PROCESSES = Processes()


def rattle(step, output, *words):
    start = time.monotonic()
    done = PROCESSES.run([str(it) for it in [RATTLE, step, "--output", output, *words]])
    if done is None:
        sys.exit(1)
    status, printed = done
    name = Path(output).name
    line = f"{time.monotonic() - start:7.1f} s  {name}" if status == 0 else f"error: the {step} step of {name} failed"
    # In one piece, since others run beside it.
    sys.stderr.buffer.write(printed + line.encode() + b"\n")
    sys.stderr.flush()
    if status != 0:
        sys.exit(1)


def proof(step, output, *words):
    """A step that uses AnTT, which trusts the cache beside its output. AnTT has accepted false statements because of a
    stale one (docs/THREAT_MODEL.md), so none of these ever starts with one. Only a trial does, which proves nothing."""
    shutil.rmtree(f"{output}.cache", ignore_errors=True)
    if os.path.lexists(f"{output}.cache"):
        sys.exit(f"error: can't delete {output}.cache")
    rattle(step, output, "--threads", THREADS, *words)


def each(option, files):
    return [word for file in files for word in (option, file)]


def logic_words(name):
    """The options for a logic: its libraries, each after those that it imports, and AnTT's results for them."""
    hashes = STDLIB / f"{name}.hashes"
    names = [line.split()[0] for line in hashes.read_text().splitlines()]
    return ["--logic-hashes", hashes, *each("--logic", [f"{it}={STDLIB}/logic/{it}/src" for it in names])]


def antt_files(crate, folder):
    return sorted((crate.source / folder).glob("**/*.antt"))


def specs(crate):
    """What the contracts step reads, by the names that Rattle's rules give it."""
    files = [(it.relative_to(crate.source / "specs"), it) for it in antt_files(crate, "specs")]
    files += [("Lemmas" / it.relative_to(crate.source / "lemmas"), it) for it in antt_files(crate, "lemmas")]
    # These proofs give the members of impls.
    impls = [it for it in antt_files(crate, "proofs") if it.relative_to(crate.source / "proofs").parts[0].removesuffix(".antt") == "Impls"]
    files += [(".." / it.relative_to(crate.source), it) for it in impls]
    return [f"{name}={file}" for name, file in files]


def names(crate, library):
    library = [it.name for it in library]
    tests = ["--tests"] if crate.keeps_tests else []
    return ["--crate-name", crate.name, *(["--library-crates", ",".join(library)] if library else []), *tests]


def sources(crate):
    """What its steps compile, after the options."""
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    return [*interfaces, *each("--codegen-interface", [it.file("rtc") for it in crate.deps]), crate.root]


def named(crate):
    return names(crate, [crate] if crate.is_library else [])


def logic():
    return ["--checked-logic", STDLIB / "checked_logic", *logic_words("logic")]


def common(crate):
    """The options of the steps that read its contracts."""
    depth = [] if crate.depth is None else ["--max-type-depth", crate.depth]
    library_below = [it for it in crate.below() if it.is_library]
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    layouts = each("--codegen-interface", [it.file("rtc") for it in crate.deps]) if crate.const_eval else []
    contracts = each("--contracts", [it.file("contracts") for it in dict.fromkeys(library_below + crate.deps)])
    # Rattle needn't track what it reads, since any change runs all of the crate's steps again.
    return [*logic(), *depth, *interfaces, *layouts, *contracts, "--untracked"]


def proofs(crate):
    files = [f"{it.relative_to(crate.source / 'proofs')}={it}" for it in antt_files(crate, "proofs")]
    return [*each("--unproved-module", crate.unproved), *each("--antt", files)]


def share(crate, pool):
    """Compiles a crate, and writes what those above it read."""
    source = sources(crate)
    compiled = [
        pool.submit(rattle, "interface", crate.file("rti"), *named(crate), "--codegen-output", crate.file("rtc"), *source),
        pool.submit(rattle, "bodies", crate.file("rtb"), *named(crate), "--export-output", crate.file("rtg"), *source),
    ]
    if crate.is_program:
        # The items that macros write, which `mirtext interface` reads.
        compiled.append(pool.submit(rattle, "expand", crate.file("expansion"), *named(crate), *source))
    else:
        library = [it for it in [*crate.below(), crate] if it.is_library]
        proof("contracts", crate.file("contracts"), *names(crate, library), *common(crate), *each("--antt", specs(crate)), crate.root)
    for it in compiled:
        it.result()


def prove(crate, pool):
    """Compiles and proves a crate, and returns once others can use it. Its theorem may take longer, in the Future."""
    sliced = ["--sliced"] if crate.is_library else []

    def theorem():
        if crate.is_program:
            # Its theorem checks its contracts, and its verdict its types.
            proof("theorem", crate.file("theorem"), *named(crate), *common(crate), *proofs(crate), *each("--spec", specs(crate)), crate.root)
            return
        own_contracts = ["--contracts", crate.file("contracts")]
        proof("theorem", crate.file("theorem"), *named(crate), *common(crate), *own_contracts, *proofs(crate), *sliced, crate.root)
        below = each("--contracts", [it.file("contracts") for it in crate.below()])
        proof("typing", crate.file("typing"), *named(crate), *logic(), *below, crate.file("theorem"), *sliced)

    share(crate, pool)
    return pool.submit(theorem)


def verdict(program, output, *options):
    crates = [*program.below(), program]
    # A verdict checks the types of what it takes from the standard library, and of the program.
    theorems = [it.file("theorem" if it.is_library or it is program else "typing") for it in crates]
    logic = ["--checked-logic", STDLIB / "checked_linux_logic", *logic_words("linux_logic")]
    bodies = each("--bodies", [it.file("rtb") for it in crates])
    proof("verdict", output, *names(program, []), *logic, *options, *bodies, *theorems)


def hash_of(file):
    """The hash of a file, which it computes only once until the file changes."""
    stat = os.stat(file)
    return hash_of_version(file, stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_ctime_ns)


@functools.cache
def hash_of_version(file, *version):
    with open(file, "rb") as opened:
        return hashlib.file_digest(opened, "sha256").hexdigest()


def key_of(files, *words):
    """Names all that some outputs are made from, with the compiler itself, since another may take its place at /stdlib."""
    key = hashlib.sha256(repr((hash_of(RATTLE), *words)).encode())
    for file in [Path(__file__), Path("/ours/pin.sh"), *files]:
        key.update(f"\0{file}\0{hash_of(file)}".encode())
    return key.hexdigest()


def key_of_crate(crate):
    """Names all that a crate's own steps read, which is nothing of the bodies or proofs of the crates below it."""
    read = sorted(it for it in crate.source.glob("**/*") if it.is_file())
    read += [it.file(end) for it in crate.below() if not it.is_library for end in SHARED]
    return key_of(read, *(["program"] if crate.is_program else []))


def remove(folder, name):
    """Deletes the outputs of this name, their key first."""
    for old in [folder / f"{name}.key", folder / name, *folder.glob(f"{name}.*")]:
        if old.is_dir() and not old.is_symlink():
            shutil.rmtree(old)
        else:
            old.unlink(missing_ok=True)


def is_made(folder, name, key):
    record = folder / f"{name}.key"
    if not record.exists() or record.read_text() != key:
        return False
    print(f" cached    {name}", file=sys.stderr)
    return True


def copy_seed(name, key):
    """Copies the outputs of this name, made from the same, if this checkout's proofs have them, and returns
    whether it did. Another job may replace them meanwhile. It deletes the key first, and writes another one last, so then
    the key isn't the same file."""
    record = SEED / f"{name}.key"
    try:
        before = record.stat()
        if record.read_text() != key:
            return False
        for file in [f"{name}.{end}" for end in OWN]:
            if (SEED / file).exists():
                shutil.copyfile(SEED / file, PROOFS / file)
        after = record.stat()
    except FileNotFoundError:
        return False
    if (before.st_ino, before.st_mtime_ns) != (after.st_ino, after.st_mtime_ns):
        return False
    (PROOFS / record.name).write_text(key)
    return is_made(PROOFS, name, key)


def once(folder, name, key, make):
    """Makes the outputs of this name, unless they are there and made from the same. If that fails, they have no key."""
    if is_made(folder, name, key):
        return
    remove(folder, name)
    make()
    (folder / f"{name}.key").write_text(key)


def build_unproved(crates, known):
    """Compiles the crates with no proofs."""
    program = crates[-1]
    if not program.is_program:
        sys.exit(f"error: {program.name} is not a program")

    def make():
        library = [f"{it.name}={it.file('rti')}" for it in known.values()]
        own = [f"{it.name}={it.root}" for it in crates]
        inputs = [",".join([word, *(dep.name for dep in it.deps)]) for word, it in zip(library + own, [*known.values(), *crates])]
        rattle("build", program.out, "--unproved", "-O3", "--crate-name", program.name, "--library-crates", ",".join(known), *inputs)

    read = sorted(it for crate in crates for it in crate.source.glob("**/*") if it.is_file())
    once(PROOFS, program.out.name, key_of(read), make)


def prove_harness(crate, harness, pool):
    """Proves Rattle's own program that runs one of the crate's tests, and lists them."""
    (harness.source / "src").mkdir(parents=True)
    shutil.copyfile("bazel/harness/plain.rt", harness.source / "src/main.rt")
    shutil.copyfile("bazel/harness/protocol.rt", harness.source / "src/protocol.rt")
    prove(harness, pool).result()
    verdict(harness, harness.out)
    rattle("test-list", harness.file("test-list"), *names(crate, []), *sources(crate))


def run_tests(crate, harness):
    # The second program is for tests with `io` clauses, which we don't support. An empty one fails them.
    Path("/tmp/no-io-harness").touch()
    command = ["bash", "bazel/run_tests.sh", harness.out, "/tmp/no-io-harness", harness.file("test-list")]
    if subprocess.run(command).returncode != 0:
        sys.exit(f"error: the tests of {crate.name} failed")


def crates_in(folder, names, suffix="", has_tests=False, is_library=False):
    """The standard library, and the crates at /crates with these names, each of which can use all before it. Their outputs
    go to the folder. The last one's have this suffix, so nothing without a proof has the name of what has one. With
    `is_library`, it is what a crate after it would use."""
    known = standard_library(Path("/none"))
    crates = []
    for name in names:
        is_last = len(crates) == len(names) - 1
        out = folder / (name + (suffix if is_last else ""))
        crate = Crate(name, Path("/crates") / name, out, [known["core"], known["std"], *crates], const_eval=True)
        crate.keeps_tests = is_last and has_tests
        crate.is_below = crate.keeps_tests or is_library or not is_last
        if name in known or not re.fullmatch(r"[a-z_][a-z0-9_]*", name) or name in [it.name for it in crates]:
            sys.exit(f"error: {name} is not a new name for a crate")
        if not crate.root.exists():
            sys.exit(f"error: {name} has neither src/lib.rt nor src/main.rt")
        if crates and crates[-1].is_program:
            sys.exit(f"error: {crates[-1].name} is a program, so it has to be the last crate")
        if crate.keeps_tests and crate.is_program:
            sys.exit(f"error: {name} is a program, and --tests needs a library")
        crates.append(crate)
    if not crates:
        sys.exit(__doc__)
    return known, crates


def prove_all(crates, pool):
    """Proves the crates that have changed, or whose dependencies' contracts or interfaces have. Each starts once those are
    there, but gets a key only after all below it are proved."""
    running = deque()

    def settle(waits):
        while running and (waits or running[0][2].done()):
            crate, key, proved = running.popleft()
            try:
                proved.result()
                if key_of_crate(crate) != key:
                    sys.exit(f"error: {crate.name} changed while it was proved, so run this again")
            except BaseException:
                # Nothing above it can get a key now.
                running.clear()
                pool.shutdown(wait=False, cancel_futures=True)
                PROCESSES.end()
                raise
            Path(crate.file("key")).write_text(key)

    try:
        for crate in crates:
            settle(waits=False)
            key = key_of_crate(crate)
            if is_made(PROOFS, crate.out.name, key):
                continue
            remove(PROOFS, crate.out.name)
            if not copy_seed(crate.out.name, key):
                running.append((crate, key, prove(crate, pool)))
    finally:
        # Also after an error in a crate, since those below it needn't be proved again.
        settle(waits=True)


def judge(crates, has_executable, pool):
    """Gives a program whose crates are all proved its verdict, for the MIR and for the executable."""
    program = crates[-1]
    read = [it.file(end) for it in crates[:-1] for end in ("rtb", "typing")] + [program.file("rtb"), program.file("theorem")]
    # Each output's place in VERDICTS and in /proofs, and the options.
    outputs = [(f"{program.name}.mir", program.file("mir"), ["--mir"])]
    if has_executable:
        outputs.append((f"{program.name}.run", program.out, []))
    made = []
    for name, _, options in outputs:
        make = functools.partial(verdict, program, VERDICTS / name, *options)
        made.append(pool.submit(once, VERDICTS, name, key_of(read, name), make))
    for it in made:
        it.result()
    for name, place, _ in outputs:
        os.link(VERDICTS / name, place)


def test(crates, pool):
    """Proves the harness for the tests of the last crate, once all are proved, and runs them."""
    crate = crates[-1]
    harness = Crate(f"{crate.name}_harness", Path("/tmp/harness"), VERDICTS / f"{crate.name}.harness", [*crate.deps, crate], const_eval=True)
    read = sorted(it for it in crate.source.glob("**/*") if it.is_file())
    read += [it.file(end) for it in crates for end in [*SHARED, "rtb", "typing"]]
    once(VERDICTS, harness.out.name, key_of(read), lambda: prove_harness(crate, harness, pool))
    run_tests(crate, harness)


def write_foreign(crates, known, is_unproved, pool):
    """Writes what the foreign code is linked with: the names that the crates import, and the Rust that calls Rust."""
    last = crates[-1]
    folder = Path(f"{last.out}.foreign")
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    if is_unproved:
        for crate in crates:
            interface = pool.submit(rattle, "interface", crate.file("rti"), *named(crate), "--codegen-output", crate.file("rtc"), *sources(crate))
            rattle("bodies", crate.file("rtb"), *named(crate), "--export-output", crate.file("rtg"), *sources(crate))
            interface.result()
        bodies = [it.file("rtb") for it in [last, *known.values(), *crates[:-1]]]
        rattle("object", folder / "program.o", *names(last, known.values()), "-O3", "--whole-program", *bodies)
        rattle("imports", folder / "imports.o", *names(last, []), folder / "program.o")
    else:
        objects = []
        for crate in crates:
            objects.append(folder / f"{crate.name}.o")
            exports = [it.file("rtg") for it in crate.below()]
            rattle("object", objects[-1], *names(crate, known.values()), crate.file("rtb"), *exports)
        rattle("imports", folder / "imports.o", *names(last, []), *objects)
    for crate in crates:
        rattle("shims", folder / f"{crate.name}.rs", *named(crate), *sources(crate))


def link_image(crates, axioms, is_unproved):
    """Adds the program to its image, with a verdict that takes these axioms, or with none."""
    last = crates[-1]
    if is_unproved:
        rattle("link", last.out, "--unproved", *names(last, []), "--image", IMAGE, *FOREIGN_STACK, f"{last.out}.foreign/program.o")
        return
    verdict(last, last.out, "-O3", "--image", IMAGE, *FOREIGN_STACK, *each("--axiom", axioms))


def prove_crates(words, pool):
    words, options, axioms, crate_names = deque(words), set(), [], []
    while words:
        word = words.popleft()
        if word == "--axiom" and words:
            axioms.append(words.popleft())
        elif word.startswith("--"):
            options.add(word)
        else:
            crate_names.append(word)
    has_executable, has_tests, is_unproved = (it in options for it in ("--executable", "--tests", "--unproved"))
    is_foreign, has_image = "--foreign" in options, "--image" in options
    allowed = [{it} for it in ("--executable", "--library", "--tests", "--unproved", "--foreign", "--image")]
    allowed += [set(), {"--unproved", "--foreign"}, {"--unproved", "--image"}]
    if options not in allowed or (axioms and options != {"--image"}):
        sys.exit(__doc__)
    suffix = "-tests" if has_tests else "-unproved" if is_unproved else ""
    known, crates = crates_in(PROOFS, crate_names, suffix, has_tests, "--library" in options)
    if is_unproved and is_foreign:
        write_foreign(crates, known, True, pool)
        return
    if is_unproved and has_image:
        link_image(crates, [], True)
        return
    if is_unproved:
        build_unproved(crates, known)
        return
    VERDICTS.mkdir(exist_ok=True)
    program = crates[-1] if crates[-1].is_program else None
    if program:
        # They come back once this run has proved all that they rest on, so none is there after an error.
        for old in (Path(program.file("mir")), program.out, Path(program.file("axioms"))):
            old.unlink(missing_ok=True)
    prove_all(crates, pool)
    if is_foreign:
        write_foreign(crates, known, False, pool)
    elif has_image:
        link_image(crates, axioms, False)
    elif program:
        judge(crates, has_executable, pool)
    if has_tests:
        test(crates, pool)


def try_crate(words, pool):
    """Runs the last crate's theorem step as a trial, like Rattle's bazel/dev.bzl."""
    words, only, names = deque(words), [], []
    while words:
        word = words.popleft()
        if word == "--only" and words:
            only.append(words.popleft())
        elif word.startswith("--"):
            sys.exit(__doc__)
        else:
            names.append(word)
    known, crates = crates_in(TRIALS, names)

    # AnTT's caches are only for one logic.
    logic_now, record = f"{hash_of(RATTLE)}\n{(STDLIB / 'logic.hashes').read_text()}", TRIALS / "logic"
    if not record.exists() or record.read_text() != logic_now:
        for old in TRIALS.iterdir():
            shutil.rmtree(old) if old.is_dir() and not old.is_symlink() else old.unlink()
        record.write_text(logic_now)

    *below, crate = crates
    for it in below:
        # Nothing proves these. It isn't named like the key of a proof.
        inputs, key = Path(it.file("inputs")), key_of_crate(it)
        if inputs.exists() and inputs.read_text() == key:
            continue
        inputs.unlink(missing_ok=True)
        share(it, pool)
        inputs.write_text(key)

    records = each("--records", [it.file("contracts.records") for it in [*known.values(), *below]])
    chosen = [*each("--only", only), *(["--no-callees"] if only else [])]
    # Without `proof`, since it keeps the cache.
    rattle("theorem", crate.file("trial"), "--threads", THREADS, "--trial", *named(crate), *common(crate), *records, *chosen, *proofs(crate), *each("--spec", specs(crate)), crate.root)
    where = f"the functions of {crate.name} that start with {' or '.join(only)}, and it left out those that they call" if only else crate.name
    print(f"trial: no open goals in {where}. A trial proves nothing, here or in the crates below. Only `just prove` does.", file=sys.stderr)


def add_library(name, folder):
    """Copies a library of the logic into the bundle, and returns its line in the list of hashes."""
    source = STDLIB / "logic" / name / "src"
    shutil.copytree(folder / "src", source)
    files = sorted(str(it.relative_to(source)) for it in source.glob("**/*.antt"))
    return subprocess.run(["bash", "bazel/hash_library.sh", name, source, *files], check=True, capture_output=True, text=True).stdout


def libraries(rule):
    """The names and folders of a rule in bazel/BUILD.bazel. bootstrap/steps.sh has them at these places too."""
    places = {
        "antt:std": "antt/lib",
        "antt:native": "antt/lib/native",
        "antt:text": "antt/lib/native-text",
        "antt:reals": "antt/lib/reals",
        "logic/linux/table": CALL_TABLE,
    }
    text = Path("bazel/BUILD.bazel").read_text()
    [block] = re.findall(rf'^    name = "{rule}",\n(.*?)^\)', text, re.M | re.S)
    found = re.findall(r'"//([^"]*)": "([^"]*)"', block)
    return [(name, Path(places.get(label, label.replace("antt:", "antt/port/")))) for label, name in found]


def copy_licenses():
    for folder, name in {"..": "", ".": "rattle", "../antt": "antt"}.items():
        to = STDLIB / "licenses" / name
        to.mkdir()
        for file in ["LICENSE", "NOTICE", "NOTICE.md"]:
            if (Path(folder) / file).exists():
                shutil.copyfile(Path(folder) / file, to / file)
    # The call table is from the model of x86.
    shutil.copyfile(CALL_TABLE / "HEADERS", STDLIB / "licenses/call-table")


def check_logic():
    """Checks the logic that crates are proved with, and returns the hashes of its libraries."""
    subprocess.run(["bash", "-euo", "pipefail", "-c", f"source bootstrap/steps.sh; write_call_table {CALL_TABLE}/src"], check=True)
    hashes = "".join(add_library(*it) for rule in ("compiler_logic", "stated_logic", "logic") for it in libraries(rule))
    (STDLIB / "logic.hashes").write_text(hashes)
    rattle("logic", STDLIB / "checked_logic", "--crate-name", "checked_logic", "--threads", THREADS, *logic_words("logic"))
    return hashes


def make_stdlib(pool):
    (STDLIB / "crates").mkdir()
    hashes = check_logic()
    copy_licenses()

    (STDLIB / "linux_logic.hashes").write_text(hashes + "".join(add_library(*it) for it in libraries("linux_logic")))
    checked, linux = STDLIB / "checked_logic", STDLIB / "checked_linux_logic"
    # The output is AnTT's cache, so with a copy of the first this checks only the library that is new.
    shutil.copytree(checked, linux)
    rattle("logic", linux, "--crate-name", "checked_linux_logic", "--threads", "1", *logic_words("linux_logic"))

    for proved in [prove(it, pool) for it in standard_library(Path("library")).values()]:
        proved.result()


def make_on_compiler(name, root):
    """Compiles a program that uses the compiler's own crates."""
    labels = ["codegen", "object"]
    labels = [f"compiler/backend/{it}" for it in labels] + [f"compiler/{it}" for it in ("base", "encoding", "interpreter", "limits", "mir", "resolve", "syntax", "types")] + ["compiler/backend/bodies:mir_library", "compiler/cli/header:file_header"]
    script = """
        source bootstrap/steps.sh
        for label; do crates "$label"; done | awk '!seen[$0]++' | while read -r crate; do
            echo "$(name "$crate") $(root "$crate")" $(for dep in $(dependencies "$crate"); do name "$dep"; done)
        done"""
    listed = subprocess.run(["bash", "-euo", "pipefail", "-c", script, "bash", *labels, "library/std"], check=True, capture_output=True, text=True)
    crates = []
    for line in listed.stdout.splitlines():
        crate, *rest = line.split(" ")
        if crate == "table_listings":
            rest[0] = str(STDLIB / "listings.rt")
        crates.append(f"{crate}={','.join(it for it in rest if it)}")
    uses = [re.split("[/:]", it)[-1] for it in labels]
    crates.append(f"{name}={root},core,std,{','.join(uses)}")
    library = ",".join(standard_library(Path("library")))
    rattle("build", PROOFS / name, "--unproved", "--crate-name", name, "--library-crates", library, *crates)


def make_random_program():
    library = standard_library(Path("library"))
    crates = [",".join([f"{it.name}={it.root}", *(dep.name for dep in it.deps)]) for it in library.values()]
    crates.append("random_program=tests/random/src/main.rt,core,access,std")
    rattle("build", PROOFS / "random_program", "--unproved", "--crate-name", "random_program", "--library-crates", ",".join(library), *crates)


def main():
    with ThreadPoolExecutor(STEPS) as pool:
        run(pool)


def run(pool):
    match sys.argv[1:]:
        case ["stdlib"]:
            make_stdlib(pool)
        case ["prove", *words] if words:
            prove_crates(words, pool)
        case ["trial", *words] if words:
            try_crate(words, pool)
        case ["mirtext"]:
            read = sorted(Path("/ours/mirtext").glob("**/*.rt"))
            once(PROOFS, "mirtext", key_of(read), lambda: make_on_compiler("mirtext", "/ours/mirtext/src/main.rt"))
        case ["corpus"]:
            root = Path("/ours/corpus/join/src/main.rt")
            once(PROOFS, "join", key_of([root]), lambda: make_on_compiler("join", root))
            once(PROOFS, "random_program", key_of([]), make_random_program)
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
