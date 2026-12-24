#!/usr/bin/env python3
"""gate.py [TARGET...]

Builds and tests the crates in generated/ and those that use them, for each of these targets, or for all that this host runs
but Miri's, which `just miri` runs.

A crate that passed before with the same inputs isn't built again. Its inputs are the Rust that `mir2rs` writes for it, and
not `mir2rs` or the MIR, so neither an edit of another crate nor one of `mir2rs` that changes no Rust runs it again. A pass
is a file in ~/.cache/rattle2-ci, which all checkouts of a host share. RATTLE2_NO_CACHE=1 takes and records none."""

import json
import os
import platform
import re
import shutil
import sys
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import run
from run import BINDINGS, CPUS, IS_ARM_LINUX, NEXTEST, REPO, TESTS, Failure, Target, Translator, Workspace, output_of, sha

UNUSED_FOR = 30 * 24 * 60 * 60
# These have tests that no generated crate is in, which `quest.toml` runs by themselves. `record` and its `marks` have none.
TOOLS = {"marks", "migrate", "mir2rs", "parity", "rattle-ir", "rattle-native", "record", "snek"}
# Rattle proved it only for x86-64, and `mir2rs` refuses it on 32 bits.
WIDE = "spike"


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
    "miri": Target(cargo=f"{TESTS}/miri.sh", triple=INTERPRETED, runtime="", is_miri=True),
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


def listed(target):
    """The crates that a `snek.toml` has this target for."""
    command = ["rattle/snek.sh", "rs", "packages", target.listed, *(["--build"] if target.is_only_built else [])]
    return {it.split("@")[0] for it in output_of(*command).splitlines()}


def tested(workspace, target):
    """The crates to test there."""
    if target.only:
        return sorted(target.only)
    if target.is_chosen:
        return sorted(listed(target))
    return sorted(set(workspace.members) - TOOLS - target.without - (listed(TARGETS["debug"]) - listed(target)))


# ---- Passes


def of_miri():
    """Miri's version, which has the commit of its rustc and `core` too, and what says how it runs the tests."""
    script = f"{TESTS}/miri.sh"
    # Once, or each target would build that `core`.
    output_of(script, "setup", "--target", INTERPRETED)
    asked = [output_of(script, *it) for it in [("--version",), ("nextest", "--version")]]
    return [*asked, (REPO / NEXTEST).read_bytes()]


def cargo_configs(home, checkout):
    """The files of settings that Cargo reads for a checkout: those of its home, and those above the checkout. Below the home
    directory one is both, and Cargo reads it once too. So the same files give the same keys wherever a checkout is."""
    found = [it / "config.toml" for it in [home, *(it / ".cargo" for it in [checkout, *checkout.parents])]]
    return list(dict.fromkeys(it.resolve() for it in found if it.is_file()))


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
        parts += [it.read_bytes() for it in cargo_configs(Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo"), REPO)]
        # A new member changes none of the others, and Cargo's own answers say what it resolved.
        manifest = tomllib.loads((REPO / "Cargo.toml").read_text())
        for key in ["members", "exclude", "dependencies"]:
            del manifest["workspace"][key]
        parts.append(json.dumps(manifest, sort_keys=True))
        # Not of this file, which only decides what is tested and what is kept.
        parts.append(Path(run.__file__).read_bytes())
        return sha(*parts)

    def of_target(self, kind):
        """How a target builds and runs a crate, besides what `of_host` has."""
        target = TARGETS[kind]
        scripts = [(REPO / target.cargo).read_bytes()] if target.cargo != "cargo" else []
        return [kind, target.settings(), *scripts, *(self.miri if target.is_miri else ())]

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


def gate(kind, workspace, translator, passes, folder):
    """Tests what didn't pass before, prints what it did, and says whether all is well."""
    target = TARGETS[kind]
    names = tested(workspace, target)
    digests = translator.digests[target.goal]
    tools = passes.of_target(kind)
    keys = {it: passes.key(workspace, it, digests, *tools) for it in names}
    if target.runtime is not None:
        files = [part for it in run.runtime(workspace) for part in (it, workspace.hash(it))]
        keys["mir2rs"] = sha(passes.host, "mir2rs", *tools, "|", *files)
    if target.refuses:
        # Its build ends in `build.rs`, before there is any Rust.
        written = translator.digests["speed"][target.refuses]
        keys[f"no {target.refuses}"] = passes.key(workspace, target.refuses, {target.refuses: written}, *tools, "refused")
    missing = [it for it in keys if not passes.has(keys[it])]
    if not missing:
        print(f"{kind}: all {len(keys)} passed before", flush=True)
        return True

    passed, counts, problems = run.attempt(kind, target, workspace, translator, folder, missing)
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
    folder = run.scratch()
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
