"""How a crate is built and tested for a target, and what it is made of.

The text of this file is in the key of every pass of gate.py, as anything here can decide what passes. So an edit makes every
host test all crates again. What only decides which crates are tested, or keeps the passes, belongs in gate.py."""

import atexit
import dataclasses
import fcntl
import hashlib
import json
import os
import platform
import re
import resource
import shutil
import signal
import subprocess
import tempfile
import threading
import tomllib
import xml.etree.ElementTree
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TESTS = "mir2rs/tests"
NEXTEST = ".config/nextest.toml"
CPUS = os.process_cpu_count() or 1
# Tests that run at once. Most have threads of their own.
LANES = max(2, CPUS // 8)
# What a test program may use, in seconds of CPU. With a mistake in `mir2rs` a loop may never end, and all of them together
# would keep the host busy until someone looks. The most that one uses is 40, for the runtime on armv7 in QEMU.
MOST_CPU = 200
# A Mac says `arm64`.
IS_ARM_LINUX = platform.machine() == "aarch64"

# Their tests are in other languages.
BINDINGS = {"rattle2-spike"}
# What the tests of `mir2rs` itself read of the crates, some of it while they run.
READ_BY_MIR2RS = {
    "rattle/boundary/mir/interface.txt",
    "rattle/slab/mir/interface.txt",
    "rattle/slab/mir/program.sha256",
    "rattle/slab/snek.toml",
}
# `loom` switches stacks, which AddressSanitizer takes for an overflow on ARM64 Linux, and not on a Mac. This is a model without
# our code.
SKIPPED = {("asan", "fanout", "wakes")} if IS_ARM_LINUX else set()


@dataclass(frozen=True)
class Target:
    """How the crates are built and run."""

    cargo: str = "cargo"
    arguments: tuple = ()
    triple: str | None = None
    environment: dict = field(default_factory=dict)
    runner: str | None = None
    # What `cargo test` builds of each crate.
    select: tuple = ("--tests",)
    # Which target of a crate's `snek.toml` says that it is tested here. A crate of which no `snek.toml` speaks is tested
    # everywhere, or with `is_chosen` nowhere.
    listed: str = "host"
    is_chosen: bool = False
    without: frozenset = frozenset(BINDINGS)
    has_docs: bool = False
    # Also those of the runtime's own tests that have this in their name.
    runtime: str | None = None
    is_only_built: bool = False
    # Also checks that it refuses this crate.
    refuses: str | None = None
    # The tests run in Miri, each in a process of its own. That takes minutes, so it runs only when asked for.
    is_miri: bool = False
    # Only these crates.
    only: tuple = ()

    def settings(self):
        """All that says how a crate is built and run there, for the keys of its passes, and not which crates are."""
        chosen = {"listed", "is_chosen", "without", "refuses", "only"}
        parts = {it: value for it, value in dataclasses.asdict(self).items() if it not in chosen}
        return json.dumps(parts, sort_keys=True)

    @property
    def goal(self):
        return "size" if self.environment.get("CARGO_PROFILE_DEV_OPT_LEVEL") == "z" else "speed"


class Failure(Exception):
    """Something that isn't the answer of a test, such as a build that couldn't run."""


# ---- Processes

# Each with the signal that ends it.
RUNNING = {}
# A signal may come while the main thread has it.
RUNNING_LOCK = threading.RLock()


def execute(command, environment=None, folder=REPO, split=False, ends_with=signal.SIGKILL):
    """Runs a command, and gives its status and what it printed, or with `split` its stdout and stderr."""
    with RUNNING_LOCK:
        process = subprocess.Popen(
            [str(it) for it in command],
            cwd=folder,
            env=os.environ | (environment or {}),
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE if split else subprocess.STDOUT,
            text=True,
            errors="replace",
            # So that `stop` also reaches what it starts.
            start_new_session=True,
        )
        RUNNING[process] = ends_with
    try:
        output, errors = process.communicate()
    finally:
        with RUNNING_LOCK:
            del RUNNING[process]
    return (process.returncode, output, errors) if split else (process.returncode, output)


def output_of(*command):
    status, output, errors = execute(command, split=True)
    if status != 0:
        raise Failure(f"{' '.join(map(str, command))}: {errors}")
    return output


def stop(*_):
    with RUNNING_LOCK:
        for process, ends_with in RUNNING.items():
            try:
                os.killpg(process.pid, ends_with)
            except ProcessLookupError:
                pass
        # Nothing starts anymore, as this keeps the lock.
        for process in RUNNING:
            process.wait()
        remove_scratch()
        os._exit(143)


SCRATCH = []


def remove_scratch():
    while SCRATCH:
        shutil.rmtree(SCRATCH.pop(), ignore_errors=True)


def scratch():
    """A folder on the checkout's own disk, and never in /tmp, which all agents share. It is gone when we are."""
    parent = REPO / ".tmp/ci"
    parent.mkdir(parents=True, exist_ok=True)
    # Whoever holds this makes or removes one.
    turn = os.open(parent, os.O_RDONLY)
    fcntl.flock(turn, fcntl.LOCK_EX)
    # One that was killed leaves its own, without its lock.
    for old in parent.iterdir():
        lock = os.open(old, os.O_RDONLY)
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            shutil.rmtree(old, ignore_errors=True)
        except BlockingIOError:
            pass
        os.close(lock)
    folder = Path(tempfile.mkdtemp(dir=parent))
    SCRATCH.append(folder)
    # It is ours until we end.
    fcntl.flock(os.open(folder, os.O_RDONLY), fcntl.LOCK_EX)
    os.close(turn)
    atexit.register(remove_scratch)
    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    (folder / "tmp").mkdir()
    # All of our Cargos and what they start take their turns from one jobserver, so there are never more jobs than CPUs.
    jobs = folder / "jobs"
    os.mkfifo(jobs)
    scratch.jobs = os.open(jobs, os.O_RDWR)
    os.write(scratch.jobs, b"+" * CPUS)
    os.environ |= {
        "TMPDIR": str(folder / "tmp"),
        "MAKEFLAGS": f"-j --jobserver-auth=fifo:{jobs}",
        # mbx would stop looking for a crate in its cache that keeps changing, as with each planted mistake.
        "MBX_LEARNED_INCREMENTAL": "false",
        # On a Mac, AddressSanitizer looks for leaks only when asked to.
        "ASAN_OPTIONS": ":".join(filter(None, ["detect_leaks=1", os.environ.get("ASAN_OPTIONS")])),
    }
    # Some tests abort on purpose, and QEMU would leave a core file of that.
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    return folder


# ---- What a crate is made of


def sha(*parts):
    digest = hashlib.sha256()
    for part in parts:
        data = part if isinstance(part, bytes) else str(part).encode()
        digest.update(len(data).to_bytes(8) + data)
    return digest.hexdigest()


class Workspace:
    """Our crates, and all that their tests read."""

    def __init__(self):
        self.metadata = json.loads(output_of("cargo", "metadata", "--format-version=1", "--locked"))
        self.packages = {it["id"]: it for it in self.metadata["packages"]}
        self.nodes = {it["id"]: it for it in self.metadata["resolve"]["nodes"]}
        self.members = {self.packages[it]["name"]: it for it in self.metadata["workspace_members"]}
        listed = output_of("git", "ls-files", "-z", "--cached", "--others", "--exclude-standard").split("\0")
        self.files = sorted(it for it in set(listed) if it and (REPO / it).is_file())
        self.stamps = {}
        self.hashes = {}
        # The folder in rattle/ of each generated crate, by the name of its package.
        self.programs = {}
        for file in self.files:
            if file.startswith("rattle/") and file.endswith("/snek.toml") and (rs := tomllib.loads((REPO / file).read_text()).get("rs")):
                folder = os.path.dirname(file)
                self.programs[rs.get("package", os.path.basename(folder))] = folder

    def folder(self, name):
        return str(Path(self.packages[self.members[name]]["manifest_path"]).parent.relative_to(REPO))

    def is_generated(self, name):
        return name in self.programs

    def generated(self):
        return sorted(it for it in self.members if self.is_generated(it))

    def closure(self, name):
        """The names of our crates below this one, itself first, and the others' IDs with their features."""
        own, others, found = [], [], set()
        waiting = [(self.members[name], True)]
        while waiting:
            id, is_first = waiting.pop()
            if id in found:
                continue
            found.add(id)
            package = self.packages[id]
            if package["name"] == "mir2rs" and not is_first:
                # What it writes stands for it.
                continue
            if id in self.members.values():
                own.append(package["name"])
            else:
                others.append(f"{id} {sorted(self.nodes[id]['features'])}")
            for dependency in self.nodes[id]["deps"]:
                if is_first or any(it["kind"] != "dev" for it in dependency["dep_kinds"]):
                    waiting.append((dependency["pkg"], False))
        return own, sorted(others)

    def inputs(self, name):
        """The files that a crate and its tests are made of, but for the Rust that `mir2rs` writes."""
        found = set(READ_BY_MIR2RS) if name == "mir2rs" else set()
        for crate in self.closure(name)[0]:
            folder = self.folder(crate)
            parts = ["benches"] if crate == name else ["benches", "examples", "tests"]
            unread = tuple(f"{folder}/{it}/" for it in parts)
            found |= {
                it for it in self.files if it.startswith(f"{folder}/") and not it.startswith(unread) and not it.endswith((".sh", ".py"))
            }
            if crate == "record":
                # Its source for both languages.
                found.add("rattle/record/src/calls.rt")
            if self.is_generated(crate):
                found |= self.recorded(crate)
                # These are between what it writes and what a build has.
                found |= {"generated/build.rs", "generated/lib.rs", "mir2rs/Cargo.toml", "mir2rs/src/config.rs", "rattle-ir/src/proof.rs"}
                if f"{folder}/tests/said/mod.rs" in found:
                    # What the tests of several crates share.
                    found.add("generated/sorted.rs")
        return sorted(found - {f"{TESTS}/planted.txt"})

    def recorded(self, crate):
        """The inputs and answers in rattle/ that its tests may read. `check_read` finds those that this misses."""
        folder = self.programs[crate]
        mir = f"{folder}/mir"
        translated = {"interface.txt", "program.sha256", "shown.mir", "sources.sha256"}
        return {
            it
            for it in self.files
            if (it.startswith(f"{mir}/") and os.path.basename(it) not in translated)
            or (os.path.dirname(it) == folder and it.endswith((".txt", ".s16le")))
            or it in (f"{folder}/src/{file}.rt" for file in ("calls", "cases", "leases"))
        }

    def hash(self, file):
        if file not in self.hashes:
            self.stamps[file] = self.stamp(file)
            self.hashes[file] = sha((REPO / file).read_bytes())
        return self.hashes[file]

    def stamp(self, file):
        found = (REPO / file).stat()
        return found.st_mtime_ns, found.st_size, found.st_ino

    def is_unchanged(self):
        """Whether no file changed since we read it, or a pass would be recorded for another one's inputs."""
        try:
            return all(self.stamp(file) == it for file, it in self.stamps.items())
        except OSError:
            return False

    def check_read(self, name, built):
        """Fails if rustc read a file of ours for a crate that `inputs` doesn't have."""
        known, own = set(self.inputs(name)), set(self.closure(name)[0])
        for (crate, is_test), made in built.made.items():
            if crate in own and (crate == name or not is_test) and (missed := set().union(*map(files_read, made)) - known):
                raise Failure(f"{name} reads {sorted(missed)}, which gate.py's `inputs` doesn't have")


class Translator:
    """`mir2rs` itself, as Cargo builds it here, or with the mistakes of planted.py."""

    def __init__(self, workspace, folder, features=()):
        self.workspace = workspace
        for file in workspace.files:
            # The MIR itself isn't here, but its hash is.
            if file.startswith(("mir2rs/", "rattle-ir/", "snek/")) or "/mir/" in file or file.endswith("snek.toml"):
                workspace.stamps.setdefault(file, workspace.stamp(file))
        target = folder / f"translator{'-'.join(['', *features])}"
        command = ["cargo", "build", "--release", "-p", "snek", "--target-dir", target]
        status, output = execute(command + [f"--features=mir2rs/{it}" for it in features])
        if status != 0:
            raise Failure(f"snek doesn't build:\n{output}")
        self.program = target / "release/snek"
        self.folder = target / "written"
        self.documented = set()

    def digest(self, crate, goal, mistake=""):
        """The hash of the Rust that it writes for this crate, or of why it refuses to."""
        folder = self.folder / crate / goal / (mistake or "right")
        folder.mkdir(parents=True)
        program = self.workspace.programs[crate].removeprefix("rattle/")
        command = [self.program, "rs", "emit", program, "--out", folder, *(["--size"] if goal == "size" else [])]
        status, output = execute(command, {"MIR2RS_PLANTED": mistake} if mistake else {})
        if status != 0:
            if not output.startswith("error: ") or is_out_of_room(output):
                raise Failure(f"mir2rs didn't run: {output}")
            if not mistake:
                raise Failure(output)
            return sha(output)
        parts = []
        for file in sorted(folder.iterdir()):
            text = file.read_text()
            parts += [file.name, text]
            if EXAMPLE.search(text):
                self.documented.add(crate)
        shutil.rmtree(folder)
        return sha(*parts)


def is_out_of_room(output):
    """Whether something failed that no test is about, such as a full disk."""
    return re.search(
        r"No space left on device|Disk quota exceeded|Cannot allocate memory|Too many open files|Resource temporarily unavailable"
        r"|Input/output error|Read-only file system|signal: 9, SIGKILL|out of memory",
        output,
    )


# ---- Cargo


@dataclass
class Built:
    """What Cargo made of some crates."""

    is_whole: bool
    # The tests of each crate, by name.
    tests: dict = field(default_factory=dict)
    # rustc's errors in each crate.
    errors: dict = field(default_factory=dict)
    # What rustc made of each, and of its tests.
    made: dict = field(default_factory=dict)
    printed: str = ""


def spec(name):
    # Rust's `rangemap`, which ours is compared with, has the same name.
    return f"-p{name}@0.0.0" if name == "rangemap" else f"-p{name}"


def build(workspace, target, folder, names, select, extra=(), environment=None, keeps_going=False):
    """Has Cargo build these crates' tests, or only the crates. With `keeps_going`, an error in one stops no other, which
    `cargo test` can't do, and `cargo build` can't build the tests of a library."""
    if target.is_only_built:
        command = [target.cargo, "build"]
    elif keeps_going:
        command = [target.cargo, "build", "--keep-going", *select]
    else:
        command = [target.cargo, "test", "--no-run", *select]
    command += [*target.arguments, "--message-format=json", "--target-dir", folder, *extra, *map(spec, names)]
    if target.triple:
        command += ["--target", target.triple]
    status, output, errors = execute(command, target.environment | (environment or {}), split=True)
    built = Built(is_whole=status == 0, printed=errors)
    ours = {id: name for name, id in workspace.members.items()}
    for line in output.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        name = ours.get(message.get("package_id"))
        if name is None or "custom-build" in message.get("target", {}).get("kind", []):
            continue
        if message["reason"] == "compiler-message" and message["message"]["level"].startswith("error"):
            built.errors[name] = built.errors.get(name, "") + message["message"]["rendered"]
        elif message["reason"] == "compiler-artifact":
            is_test = message["profile"]["test"]
            # `cargo build` leaves Cargo's own lists instead, which also have what build scripts read. `debug` checks those crates.
            if not target.is_only_built and (is_test or "bin" not in message["target"]["kind"]):
                built.made.setdefault((name, is_test), []).append(message["filenames"])
            if message["executable"] and message["profile"]["test"]:
                built.tests.setdefault(name, {})[message["target"]["name"]] = message["executable"]
    if status != 0 and is_out_of_room(errors):
        raise Failure(f"Cargo couldn't build:\n{errors[-4000:]}")
    return built


def files_read(made):
    """Our files that rustc read to make this, from the list that it leaves beside it."""
    lists = set()
    for path in map(Path, made):
        stem = path.name.removeprefix("lib").split(".")[0]
        lists |= {path.with_name(f"{stem}.d"), path.with_name(f"lib{stem}.d")}
    lists = [it for it in lists if it.is_file()]
    if not lists:
        raise Failure(f"rustc left no list of what it read for {made}")
    found = set()
    for path in lists:
        for line in path.read_text().splitlines():
            if line.startswith("#") or ": " not in line:
                continue
            for file in re.split(r"(?<!\\) ", line.split(": ", 1)[1]):
                file = REPO / file.replace("\\ ", " ")
                if file.is_relative_to(REPO) and not file.is_relative_to(REPO / ".tmp"):
                    found.add(str(Path(os.path.normpath(file)).relative_to(REPO)))
    if not found:
        raise Failure(f"rustc's list for {made} has none of our files")
    return found


def limited(*command):
    """The command, with `MOST_CPU` for each of its processes."""
    # Only the soft limit, as the hard one sends SIGKILL, which is also what a host without memory does.
    return ["sh", "-c", f'ulimit -S -t {MOST_CPU} && exec "$@"', "sh", *command]


def run_test(workspace, target, name, program, arguments=(), environment=None):
    """Runs a test as `cargo test` does, and gives its status and output."""
    folder = REPO / workspace.folder(name)
    variables = {"CARGO_MANIFEST_DIR": str(folder), "CARGO": shutil.which("cargo") or "cargo"}
    if target.runner:
        variables["RATTLE2_EMULATOR"] = target.runner
    command = [target.runner, program] if target.runner else [program]
    status, output = execute(limited(*command, *arguments), variables | (environment or {}), folder)
    if status < 0:
        output += f"\nsignal: {-status}, {signal.Signals(-status).name}\n"
        if -status == signal.SIGXCPU:
            output += f"It used {MOST_CPU} seconds of CPU, so one of its loops may never end\n"
    return status, output


# rustdoc takes any fenced or indented text in a comment for a test.
EXAMPLE = re.compile(r"(?m)^\s*//[/!]( {5,}|\t| *```| *~~~)")


def has_docs(workspace, translator, name):
    """Whether rustdoc may find a test in the crate's comments."""
    folder = f"{workspace.folder(name)}/src/"
    texts = ((REPO / it).read_text() for it in workspace.files if it.startswith(folder) and it.endswith(".rs"))
    return name in translator.documented or any(map(EXAMPLE.search, texts))


def runtime(workspace):
    """The files that the runtime's own tests are about. The translator is in the same library, and no test in it."""
    ours = [it for it in workspace.files if it.startswith("mir2rs/src/")]
    own = [it for it in ours if it.startswith("mir2rs/src/test/") or os.path.basename(it) in ("rt.rs", "simd.rs", "test.rs")]
    for file in ours:
        text = (REPO / file).read_text()
        if file not in own and "#[test]" in text:
            raise Failure(f"{file} has a test, which has to be in src/test.rs")
        if file in own and (others := set(re.findall(r"\bcrate::(\w+|\{)", text)) - {"rt", "simd"}):
            raise Failure(f"{file} uses {sorted(others)}, so the runtime's tests don't only test the runtime")
    return [*own, "mir2rs/Cargo.toml", "mir2rs/src/lib.rs"]


def interpret(target, folder, names):
    """Runs the tests of these crates in Miri, and gives how many of each passed, the crates where one failed, and the output.
    Miri has one core for a program, so nextest starts one for each test."""
    # Its report goes to the target folder of the checkout, which other runs share, unless its own file says otherwise.
    config, report = folder / "nextest.toml", folder / "nextest"
    config.write_text(f"{(REPO / NEXTEST).read_text()}\n[store]\ndir = {json.dumps(str(report))}\n")
    command = [target.cargo, "nextest", "run", "--config-file", config]
    command += ["--no-fail-fast", "--status-level=fail", "--final-status-level=fail"]
    command += [*target.select, "--target", target.triple, "--target-dir", folder, *map(spec, names)]
    # nextest has its tests in process groups of their own, and ends them when it is asked to end.
    status, output = execute(command, target.environment, ends_with=signal.SIGTERM)
    # 100 says that a test failed.
    report /= "default-miri/junit.xml"
    if status not in (0, 100) or not report.is_file():
        raise Failure(f"nextest ended with {status}:\n{output[-20000:]}")
    counts, failed = {}, set()
    for suite in xml.etree.ElementTree.parse(report).getroot().iter("testsuite"):
        name = suite.get("name").split("::")[0]
        bad = sum(int(suite.get(it)) for it in ("errors", "failures"))
        counts[name] = counts.get(name, 0) + int(suite.get("tests")) - int(suite.get("skipped")) - bad
        if bad:
            failed.add(name)
    if bool(status) != bool(failed) or counts.keys() - set(names):
        raise Failure(f"nextest ended with {status}, but its report has {sorted(failed)} failed of {sorted(counts)}:\n{output[-20000:]}")
    return counts, failed, output


def attempt(kind, target, workspace, translator, folder, missing):
    """Builds and tests these crates there, and gives those that passed, how many tests of each did, and what is wrong with the
    others. `mir2rs` is its runtime, and `no NAME` is that the target refuses that crate."""
    problems, passed, counts = [], [], {}
    # For Miri also `mir2rs`, as nextest builds all that it runs at once, and with others Cargo may choose other features.
    refused = f"no {target.refuses}"
    crates = [it for it in missing if it != refused and (it != "mir2rs" or target.is_miri)]
    jobs, checks = [], []
    if crates:
        built = build(workspace, target, folder / kind, crates, target.select)
        if not built.is_whole:
            problems.append("".join(built.errors.values()) or built.printed)
            crates = []
        checks = [(name, built) for name in crates if name != "mir2rs"]
        for name in crates:
            jobs += [(name, test, path, ()) for test, path in built.tests.get(name, {}).items() if (kind, name, test) not in SKIPPED]
    if "mir2rs" in missing and not target.is_miri:
        built = build(workspace, target, folder / kind, ["mir2rs"], ("--lib",))
        if not built.is_whole:
            problems.append(built.errors.get("mir2rs") or built.printed)
        jobs += [
            ("mir2rs", test, path, (target.runtime,) if target.runtime else ()) for test, path in built.tests.get("mir2rs", {}).items()
        ]
        crates += ["mir2rs"] if built.is_whole else []

    failed = set()
    if target.is_miri:
        jobs = []
        if crates:
            counts, failed, output = interpret(target, folder / kind, crates)
            problems += [output] if failed else []
    with ThreadPoolExecutor(LANES) as pool:
        results = pool.map(lambda it: run_test(workspace, target, it[0], it[2], it[3]), jobs)
        for (name, test, *_), (status, output) in zip(jobs, results):
            counts[name] = counts.get(name, 0) + sum(map(int, re.findall(r"(?m)^test result: ok\. (\d+) passed", output)))
            if status != 0:
                failed.add(name)
                problems.append(f"{name}'s {test} failed with {status}:\n{output[-20000:]}")
    # Miri's rustc reads a test only when that runs.
    for name, built in checks:
        workspace.check_read(name, built)
    documented = [it for it in crates if it != "mir2rs" and target.has_docs and has_docs(workspace, translator, it)]
    if documented:
        command = [target.cargo, "test", "--doc", *target.arguments, "--target-dir", folder / kind, *map(spec, documented)]
        status, output = execute(limited(*command), target.environment)
        if status != 0:
            failed |= set(documented)
            problems.append(output)
    for name in crates:
        if name in failed:
            continue
        if not target.is_only_built and name not in BINDINGS and not counts.get(name):
            problems.append(f"{name} has no test that ran")
            continue
        passed.append(name)
    if refused in missing:
        status, output = execute(
            [target.cargo, "build", spec(target.refuses), "--target", target.triple, "--target-dir", folder / kind], target.environment
        )
        if status == 0:
            problems.append(f"{target.refuses} builds for {target.triple}")
        elif f"Rattle proved `{target.refuses}` only for x86_64-linux, which has 64 bits" not in output:
            problems.append(output)
        else:
            passed.append(refused)
    return passed, counts, problems
