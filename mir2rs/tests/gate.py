#!/usr/bin/env python3
"""gate.py [TARGET...]

Builds and tests the crates in generated/ and those that use them, for each of these targets, or for all that this host runs
but Miri's, which `just miri` runs.

A crate that passed before with the same inputs isn't built again. Its inputs are the Rust that `mir2rs` writes for it, and
not `mir2rs` or the MIR, so neither an edit of another crate nor one of `mir2rs` that changes no Rust runs it again. A pass
is a file in ~/.cache/rattle2-ci, which all checkouts of a host share. RATTLE2_NO_CACHE=1 takes and records none."""

import atexit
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
import sys
import tempfile
import threading
import time
import tomllib
import xml.etree.ElementTree
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from functools import cached_property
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
UNUSED_FOR = 30 * 24 * 60 * 60
# A Mac says `arm64`.
IS_ARM_LINUX = platform.machine() == "aarch64"

# These have tests that no generated crate is in, which `quest.toml` runs by themselves.
TOOLS = {"migrate", "mir2rs", "parity", "rattle-native", "snek"}
# Their tests are in other languages.
BINDINGS = {"rattle2-spike"}
# Rattle proved it only for x86-64, and `mir2rs` refuses it on 32 bits.
WIDE = "spike"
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

    @property
    def goal(self):
        return "size" if self.environment.get("CARGO_PROFILE_DEV_OPT_LEVEL") == "z" else "speed"


def optimized(level):
    return {"CARGO_PROFILE_DEV_OPT_LEVEL": level, "CARGO_PROFILE_TEST_OPT_LEVEL": level}


# Rust has all that these targets link with, so they need no C compiler.
def linker(triple):
    return {f"CARGO_TARGET_{triple.upper().replace('-', '_')}_LINKER": "rust-lld"}


ARMV7 = "armv7-unknown-linux-musleabihf"
NEON = "aarch64-unknown-linux-musl"
# What Miri interprets, on any host. It lacks NEON's shifts, so an ARM host's own target would fail.
INTERPRETED = "x86_64-unknown-linux-gnu"
TARGETS = {
    "debug": Target(without=frozenset(), has_docs=True),
    "release": Target(arguments=("--release",), has_docs=True),
    # Also for leaks.
    "asan": Target(cargo=f"{TESTS}/asan.sh", listed="asan"),
    # For what threads share.
    "tsan": Target(
        cargo=f"{TESTS}/tsan.sh",
        select=("--lib", "--test", "threads"),
        listed="tsan",
        is_chosen=True,
    ),
    # Built for size, as a page does, so this also runs what `mir2rs` writes for that. The debug checks stay.
    "wasm32": Target(
        triple="wasm32-wasip1",
        environment=optimized("z"),
        runner="wasmtime",
        listed="wasm32",
        without=frozenset(BINDINGS | {"stand-ins"}),
        refuses=WIDE,
    ),
    "web": Target(
        triple="wasm32-unknown-unknown",
        environment=optimized("z"),
        listed="wasm32",
        is_only_built=True,
    ),
    # A 32-bit machine that aligns a `u128` to 8 bytes, where Rattle has 16. QEMU takes a minute longer without
    # optimizations. The debug checks stay.
    "armv7": Target(
        triple=ARMV7,
        environment=optimized("2") | linker(ARMV7),
        runner="qemu-arm",
        listed="armv7",
        without=frozenset(BINDINGS | {"stand-ins"}),
        runtime="",
        refuses=WIDE,
    ),
    "armv7-gnu": Target(
        triple="armv7-unknown-linux-gnueabihf",
        listed="armv7",
        is_only_built=True,
    ),
    # Each set of vector registers that `mir2rs/src/simd.rs` has. `debug` has SSE2 on x86-64, and NEON on aarch64.
    "scalar": Target(environment=optimized("2") | {"RUSTFLAGS": "--cfg mir2rs_scalar"}, listed="simd", is_chosen=True, runtime="simd"),
    "avx2": Target(environment=optimized("2") | {"RUSTFLAGS": "-Ctarget-feature=+avx2"}, listed="simd", is_chosen=True, runtime="simd"),
    "simd128": Target(
        triple="wasm32-wasip1",
        environment=optimized("2") | {"RUSTFLAGS": "-Ctarget-feature=+simd128"},
        runner="wasmtime",
        listed="simd",
        is_chosen=True,
        runtime="simd",
    ),
    "neon": Target(
        triple=NEON,
        environment=optimized("2") | linker(NEON),
        runner=None if IS_ARM_LINUX else "qemu-aarch64",
        listed="simd",
        is_chosen=True,
        runtime="simd",
    ),
    # For undefined behavior that no other target sees, and for leaks.
    "miri": Target(cargo=f"{TESTS}/miri.sh", triple=INTERPRETED, without=frozenset(), runtime="", is_miri=True),
    # That has the vector registers of SSE2. This is the loops that a target without any gets.
    "miri-scalar": Target(
        cargo=f"{TESTS}/miri.sh",
        triple=INTERPRETED,
        environment={"RUSTFLAGS": "--cfg mir2rs_scalar"},
        select=("--test", "interpreter"),
        only=("h264_transform", "wire_simd"),
        is_miri=True,
    ),
}

# Those that this host can't run, and why.
FOREIGN = {}
if platform.machine() != "x86_64":
    FOREIGN["avx2"] = "it needs an x86-64 CPU"
if platform.system() != "Linux":
    FOREIGN |= dict.fromkeys(["armv7", "neon"], "QEMU runs Linux programs only on Linux")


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

    def listed(self, target):
        """The crates that a `snek.toml` has this target for."""
        command = ["rattle/snek.sh", "rs", "packages", target.listed, *(["--build"] if target.is_only_built else [])]
        return {it.split("@")[0] for it in output_of(*command).splitlines()}

    def tested(self, target):
        """The crates to test there."""
        if target.only:
            return sorted(target.only)
        if target.is_chosen:
            return sorted(self.listed(target))
        return sorted(set(self.members) - TOOLS - target.without - (self.listed(TARGETS["debug"]) - self.listed(target)))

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
            if self.is_generated(crate):
                found |= self.recorded(crate)
                # These are between what it writes and what a build has.
                found |= {"generated/build.rs", "generated/lib.rs", "mir2rs/Cargo.toml", "mir2rs/src/config.rs"}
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
            or it in (f"{folder}/src/cases.rt", f"{folder}/src/leases.rt")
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
        for (crate, is_test), files in built.read.items():
            if crate in own and (crate == name or not is_test) and (missed := files - known):
                raise Failure(f"{name} reads {sorted(missed)}, which gate.py's `inputs` doesn't have")


class Translator:
    """`mir2rs` itself, as Cargo builds it here, or with the mistakes of planted.py."""

    def __init__(self, workspace, folder, features=()):
        self.workspace = workspace
        for file in workspace.files:
            # The MIR itself isn't here, but its hash is.
            if file.startswith(("mir2rs/", "snek/")) or "/mir/" in file or file.endswith("snek.toml"):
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


# ---- Passes


def of_miri():
    """Miri's version, which has the commit of its rustc and `core` too, and what says how it runs the tests."""
    script = f"{TESTS}/miri.sh"
    # Once, or each target would build that `core`.
    output_of(script, "setup", "--target", INTERPRETED)
    asked = [output_of(script, *it) for it in [("--version",), ("nextest", "--version")]]
    return [*asked, *((REPO / it).read_bytes() for it in [script, NEXTEST])]


class Passes:
    """What passed before, by the hash of all that it depends on."""

    def __init__(self, miri=()):
        cache = os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache"
        self.folder = Path(cache) / "rattle2-ci"
        self.is_off = bool(os.environ.get("RATTLE2_NO_CACHE"))
        self.host = self.of_host()
        # What `of_miri` gives, where a target needs it.
        self.miri = miri

    def of_host(self):
        """The tools, and each setting that Cargo and rustc read from the environment and outside the repository."""
        parts = [platform.machine(), output_of("rustc", "-vV")]
        for tool in ["rustc", "cc", "ld", "wasmtime", "qemu-arm", "qemu-aarch64"]:
            parts.append(os.path.realpath(shutil.which(tool) or ""))
        read = re.compile(
            r"(RUST|MIRI|NEXTEST|CARGO_(ENCODED|PROFILE|BUILD|TARGET|UNSTABLE)_|CC|CFLAGS|LDFLAGS|NIX_(CFLAGS|LDFLAGS)|(ASAN|TSAN|LSAN)_OPTIONS)"
        )
        ignored = {"CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_JOBS", "RUST_BACKTRACE"}
        settings = sorted((name, value) for name, value in os.environ.items() if read.match(name) and name not in ignored)
        # Nix's dev shell has the checkout's own path in some, and every checkout shares these passes.
        parts += [f"{name}={value.replace(str(REPO), '.')}" for name, value in settings]
        homes = [Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")]
        for folder in homes + [it / ".cargo" for it in [REPO, *REPO.parents]]:
            if (config := folder / "config.toml").is_file():
                parts.append(config.read_bytes())
        # A new member changes none of the others, and Cargo's own answers say what it resolved.
        manifest = tomllib.loads((REPO / "Cargo.toml").read_text())
        del manifest["workspace"]["members"], manifest["workspace"]["dependencies"]
        parts.append(json.dumps(manifest, sort_keys=True))
        parts += [(REPO / TESTS / it).read_bytes() for it in ["gate.py", "asan.sh", "tsan.sh"]]
        return sha(*parts)

    def key(self, workspace, name, digests, *parts):
        """`digests` has that of the Rust of each generated crate below this one."""
        own, others = workspace.closure(name)
        files = [part for file in workspace.inputs(name) for part in (file, workspace.hash(file))]
        written = [part for it in own if it in digests for part in (it, digests[it])]
        return sha(self.host, name, *parts, "|", *others, "|", *files, "|", *written)

    def has(self, key):
        path = self.folder / key
        if self.is_off or not path.exists():
            return False
        try:
            os.utime(path)
        except OSError:
            pass
        return True

    def record(self, key, what):
        if self.is_off:
            return
        self.folder.mkdir(parents=True, exist_ok=True)
        # The name is the key, so whoever writes it writes the same.
        (self.folder / key).write_text(f"{what}\n")

    def forget(self):
        """Removes what nobody asked for in a month."""
        if self.folder.is_dir():
            for path in self.folder.iterdir():
                try:
                    if time.time() - path.stat().st_mtime > UNUSED_FOR:
                        path.unlink()
                except FileNotFoundError:
                    pass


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

    @cached_property
    def read(self):
        """Our files that rustc read for each, and for its tests. In Miri it reads a test only when that runs."""
        return {it: set().union(*map(files_read, made)) for it, made in self.made.items()}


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


# ---- The gate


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


def gate(kind, workspace, translator, passes, folder):
    """Tests what didn't pass before, prints what it did, and says whether all is well."""
    target = TARGETS[kind]
    names = workspace.tested(target)
    digests = translator.digests[target.goal]
    # What the target is needs no place in them, as `Passes` has the text of this file.
    tools = passes.miri if target.is_miri else ()
    keys = {it: passes.key(workspace, it, digests, kind, *tools) for it in names}
    if target.runtime is not None:
        files = [part for it in runtime(workspace) for part in (it, workspace.hash(it))]
        keys["mir2rs"] = sha(passes.host, "mir2rs", kind, *tools, "|", *files)
    if target.refuses:
        # Its build ends in `build.rs`, before there is any Rust.
        written = translator.digests["speed"][target.refuses]
        keys[f"no {target.refuses}"] = passes.key(workspace, target.refuses, {target.refuses: written}, kind, "refused")
    missing = [it for it in keys if not passes.has(keys[it])]
    if not missing:
        print(f"{kind}: all {len(keys)} passed before", flush=True)
        return True

    problems, passed, counts = [], [], {}
    # For Miri also `mir2rs`, as nextest builds all that it runs at once, and with others Cargo may choose other features.
    crates = [it for it in missing if it in names or target.is_miri]
    jobs, checks = [], []
    if crates:
        built = build(workspace, target, folder / kind, crates, target.select)
        if not built.is_whole:
            problems.append("".join(built.errors.values()) or built.printed)
            crates = []
        checks = [(name, built) for name in crates if name in names]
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
    if (refused := f"no {target.refuses}") in missing:
        status, output = execute(
            [target.cargo, "build", spec(target.refuses), "--target", target.triple, "--target-dir", folder / kind], target.environment
        )
        if status == 0:
            problems.append(f"{target.refuses} builds for {target.triple}")
        elif f"Rattle proved `{target.refuses}` only for x86_64-linux, which has 64 bits" not in output:
            problems.append(output)
        else:
            passed.append(refused)

    if workspace.is_unchanged():
        for name in passed:
            passes.record(keys[name], f"{kind} {name}")
    elif passed:
        print(f"{kind}: a file changed meanwhile, so none of these passes count for a later run", flush=True)
    if problems:
        print(f"{kind}: FAILED\n" + "\n".join(problems), flush=True)
        return False
    did = "built" if target.is_only_built else f"{sum(counts.values())} tests of"
    print(f"{kind}: {did} {', '.join(passed)}. {len(keys) - len(missing)} others passed before", flush=True)
    return True


def digests_of(translator, goals):
    """What it writes for each crate, for each of these goals."""
    pairs = [(goal, crate) for goal in goals for crate in translator.workspace.generated()]
    with ThreadPoolExecutor(CPUS) as pool:
        found = list(pool.map(lambda it: translator.digest(it[1], it[0]), pairs))
    result = {goal: {} for goal in goals}
    for (goal, crate), digest in zip(pairs, found):
        result[goal][crate] = digest
    return result


def main(kinds):
    if set(kinds) - set(TARGETS):
        sys.exit(f"{__doc__}\n\nThe targets are {', '.join(TARGETS)}.")
    if not kinds:
        gated = [name for name, target in TARGETS.items() if not target.is_miri]
        kinds = [it for it in gated if it not in FOREIGN]
        skipped = "".join(f"\n  {name}: {why}" for name, why in FOREIGN.items())
        print(f"{len(FOREIGN)} of {len(gated)} targets are skipped on this host{skipped}", flush=True)
    # Before there is a `scratch`, as Cargo would take the `core` that Miri builds in it for a crate of ours.
    miri = of_miri() if any(TARGETS[it].is_miri for it in kinds) else ()
    folder = scratch()
    workspace, passes = Workspace(), Passes(miri)
    translator = Translator(workspace, folder)
    translator.digests = digests_of(translator, sorted({TARGETS[it].goal for it in kinds} | {"speed"}))
    with ThreadPoolExecutor(len(kinds)) as pool:
        results = list(pool.map(lambda it: gate(it, workspace, translator, passes, folder), kinds))
    passes.forget()
    return all(results)


if __name__ == "__main__":
    try:
        sys.exit(0 if main(sys.argv[1:]) else 1)
    except Failure as error:
        sys.exit(f"gate.py: {error}")
