"""answers.py JOBS CASES PACKAGE...

Runs in the sandbox. Compiles each program below these packages, and CASES random ones of each kind, with no proof. Runs
each in Rattle's interpreter, and prints a line of JSON for each, with its MIR as the JSON of `mirtext program`, how it ended and
what it wrote. It does with Rattle's command line what `program_test` in tests/defs.bzl does. A package is as in a label,
such as `//tests/library`, or `@rattle_pki//` for one of the repositories in third_party.tsv, which are at /third_party.
"""

import base64
import json
import re
import subprocess
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from functools import cache
from pathlib import Path
from threading import Lock
from time import monotonic

sys.path.insert(0, "/ours/corpus")
from helpers import check_native

RATTLE = "/stdlib/rattle"
# The crates of the bundle, which has their interfaces.
BUNDLED = ["core", "os", "access", "global", "alloc", "heap", "std", "arena"]
OUT = Path("/tmp/out")
THIRD_PARTY = Path("/third_party")
# The interpreter's choices, such as addresses and the threads' schedule. A program whose answer depends on them has
# more than one right answer.
SEEDS = [0, 1, 2]
# The most of a run that is worth waiting for, by the clock and in steps. A step takes about 100 ns.
SECONDS = 240
STEPS = 2_000_000_000
# How often a random program may lose the lines that Rattle refuses.
ROUNDS = 100
TOPICS = ["captures", "comparisons", "constants", "files", "foreign", "futures", "inference", "library", "lifetimes", "macros", "named",
          "names", "numbers", "objects", "opaque", "order", "patterns", "pointers", "text", "threads", "values"]
TOPIC_SEED = 1

# ---- Rattle's BUILD.bazel files


@dataclass(eq=False)
class Target:
    kind: str
    # As in a label, such as `//library/std` or `@rattle_pki//csr`.
    package: str
    name: str
    given: dict
    answers: dict = field(default_factory=dict)

    @property
    def label(self):
        return f"{self.package}:{self.name}"

    @property
    def crate(self):
        return self.name.partition(".")[0]

    @property
    def is_library(self):
        return self.package == f"//library/{self.crate}"

    @property
    def folder(self):
        return folder(self.package)

    @property
    def root(self):
        if "root" in self.given:
            return self.folder / self.given["root"]
        stem = "src/lib" if self.kind == "rattle_library" else "src/main"
        found = [it for end in ("rs", "rt") if (it := self.folder / f"{stem}.{end}").exists()]
        if len(found) != 1:
            raise ValueError(f"{self.label} has {len(found)} roots")
        return found[0]


def absolute(label, package):
    if label.startswith("//"):
        label = package.partition("//")[0] + label
    elif not label.startswith("@"):
        label = f"{package}:{label.removeprefix(':')}"
    package, _, name = label.replace("@rattle//", "//").partition(":")
    return f"{package}:{name or package.rpartition('/')[2]}"


@cache
def repositories():
    """The folder of each repository, by its name in a label."""
    lines = Path("/ours/corpus/third_party.tsv").read_text().splitlines()
    # The last is our own, which patch.py puts beside them.
    return {f"@{name}": THIRD_PARTY / name / folder for name, _, _, folder in (line.split("\t") for line in lines)} | {"@bench": THIRD_PARTY / "bench"}


def folder(package):
    repository, _, path = package.partition("//")
    return (repositories()[repository] if repository else Path()) / path


@cache
def targets(package):
    """The crates that a folder's BUILD.bazel declares. Such a file is a Python program too."""
    found = {}

    def rule(kind):
        def declare(name, **given):
            found[name] = Target(kind, package, name, given)

        return declare

    def glob(patterns, exclude=(), **_):
        own = folder(package)
        return sorted({str(it.relative_to(own)) for pattern in patterns for it in own.glob(pattern) if it.is_file()})

    other = ["alias", "cc_library", "errors_test", "exports_files", "filegroup", "genrule", "imports_test", "load", "logic_test",
             "package", "rattle_test", "sh_test", "theorem_test", "test_suite", "joined_test", "verdict_test", "rattle_exports"]
    names = {it: lambda *_, **__: None for it in other}
    names |= {it: rule(it) for it in ("program_test", "rattle_binary", "rattle_library")}
    names |= {"PANICKED": 132, "OVERFLOWED": 133, "glob": glob, "Label": str, "select": lambda it: it["//conditions:default"]}
    path = folder(package) / "BUILD.bazel"
    exec(compile(path.read_text(), path, "exec"), names)
    return found


def target(label):
    package, _, name = label.partition(":")
    return targets(package)[name]


def deps(it):
    """What it names. Only `core` itself doesn't name `core`."""
    core = ["//library/core:core"] if it.given.get("uses_core", True) and it.crate != "core" else []
    return list(dict.fromkeys(core + [absolute(label, it.package) for label in it.given.get("deps", [])]))


def below(it):
    """The labels of all crates below it, each after its own."""
    found = {}
    for label in deps(it):
        found |= dict.fromkeys([*below(target(label)), label])
    return list(found)


# ---- Rattle's steps


class Refused(Exception):
    pass


def run(*words, seconds=SECONDS):
    done = subprocess.run([str(it) for it in words], capture_output=True, timeout=seconds, stdin=subprocess.DEVNULL)
    if done.returncode < 0:
        # Something killed it, such as for its memory, so this says nothing of the program.
        done.check_returncode()
    if done.returncode != 0:
        raise Refused(done.stderr.decode(errors="replace"))
    return done.stdout


def file(it, end):
    if it.is_library and it.crate in BUNDLED and end in ("rti", "rtc"):
        return Path("/stdlib/crates") / f"{it.crate}.{end}"
    return OUT / it.package.replace("/", "+") / f"{it.name}.{end}"


def words(it):
    given = ["--crate-name", it.crate, *(["--library-crates", it.crate] if it.is_library else [])]
    given += [word for name in it.given.get("crate_features", []) for word in ("--feature", f"{it.crate}/{name}")]
    given += [word for name, value in it.given.get("crate_env", {}).items() for word in ("--env", f"{it.crate}/{name}={value}")]
    if not it.given.get("debug_assertions", True):
        given += ["--no-debug-assertions", it.crate]
    if "crate_edition" in it.given:
        given += ["--edition", f"{it.crate}/{it.given['crate_edition']}"]
    return given


def source(it, root=None):
    given = []
    for label in deps(it):
        # Rattle's rules give the second only to a crate with `const_eval`, so that the others needn't wait for it.
        given += ["--interface", file(target(label), "rti"), "--codegen-interface", file(target(label), "rtc")]
    return [*given, root or it.root]


locks, locks_lock = {}, Lock()


def build(it):
    """Compiles a crate and those below it, each only once."""
    with locks_lock:
        lock = locks.setdefault(it.label, Lock())
    with lock:
        if file(it, "mir").exists():
            return
        for label in deps(it):
            build(target(label))
        file(it, "mir").parent.mkdir(parents=True, exist_ok=True)
        if it.kind == "rattle_library" and not file(it, "rti").exists():
            run(RATTLE, "interface", *words(it), "--output", file(it, "rti"), "--codegen-output", file(it, "rtc"), *source(it))
        new = file(it, "new")
        run(RATTLE, "mir", "--unproved", *words(it), "--output", new, *source(it))
        new.rename(file(it, "mir"))


# ---- Programs


def coded(data):
    return base64.b64encode(zlib.compress(data, 1)).decode()


def interpret(crate, files, mir, seed):
    ended = mir.with_name(f"{mir.name}.{seed}.ended")
    command = [RATTLE, "interpret", "--crate-name", crate, "--output", ended, "--seed", seed, "--max-interpreted-steps", STEPS, *files]
    try:
        done = subprocess.run([str(it) for it in command], capture_output=True, timeout=SECONDS, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return {"ended": f"takes more than {SECONDS} s"}
    if done.returncode != 0:
        return {"ended": f"failed: {done.stderr.decode(errors='replace').strip()[-300:]}"}
    return {"ended": ended.read_text().strip(), "stdout": coded(done.stdout), "stderr": coded(done.stderr)}


def is_answer(ended):
    """Whether the program came to an end, and not the interpreter."""
    return ended.startswith(("returned", "exited", "aborted"))


def answers(crate, files, seeds):
    joined = files[-1].with_suffix(".whole")
    try:
        run("/proofs/join", joined, crate, *files)
        mir = run("/proofs/mirtext", "program", joined, f"{crate}::main")
    except Refused as error:
        return {"failed": f"join or mirtext: {str(error).strip()[:500]}"}
    joined.unlink()
    found = [interpret(crate, files, files[-1], SEEDS[0])]
    # Another seed doesn't take fewer steps.
    if is_answer(found[0]["ended"]):
        found += seeds.map(lambda seed: interpret(crate, files, files[-1], seed), SEEDS[1:])
    return {"mir": coded(mir), "answers": found}


def upstream(it):
    """What Rattle's own test says of a run with no input. The status is a shell's."""
    if it.kind != "program_test":
        return {}
    if any(it.given.get(key) for key in ("input", "arguments", "variables", "signal", "loopback", "processor")):
        return {}
    output = it.folder / it.given["output"] if "output" in it.given else Path("/dev/null")
    # Another program of Rattle's writes some of these.
    if not output.exists():
        return {}
    return {"upstream": {"status": it.given.get("status", 0), "stdout": coded(output.read_bytes())}}


def sources(it):
    given = it.given.get("srcs")
    files = [it.folder / name for name in given] if given else (it.folder / "src").glob("**/*")
    return [str(name) for name in files if name.suffix in (".rt", ".rs")]


def corpus(it, seeds):
    kind = it.package.split("/")[3] if it.package.startswith("//") else "patched" if it.package.endswith("_patched") else "untouched"
    record = {"name": it.label, "kind": kind, "crate": it.crate}
    above = [it, *(target(label) for label in below(it))]
    record["sources"] = sorted({name for one in above for name in sources(one) if name.startswith(("tests/", f"{THIRD_PARTY}/"))} | {str(it.root)})
    if any(key in one.given for one in above for key in ("cc_deps", "rust_deps")):
        return record | {"skipped": "links foreign code"}
    try:
        build(it)
        files = [file(target(label), "mir") for label in below(it)] + [file(it, "mir")]
        return record | upstream(it) | answers(it.crate, files, seeds)
    except Refused as error:
        return record | {"failed": f"Rattle: {str(error).strip()[:500]}"}


def programs(packages):
    found = []
    for package in packages:
        repository = package.partition("//")[0] + "//"
        for path in sorted(folder(package).glob("**/BUILD.bazel")):
            package = repository + "/".join(path.parent.relative_to(folder(repository)).parts)
            found += [it for it in targets(package).values() if it.kind != "rattle_library"]
    return found


# ---- Random programs

STANDARD = Target("rattle_library", "//tests", "standard", {"deps": ["//library/std"]})


def without(lines, wrong):
    """The lines without these. A block goes with the line that opens it, and a line that closes others leaves its braces."""
    lines = lines.copy()
    for number in wrong:
        at = number - 1
        depth = lines[at].count("{") - lines[at].count("}")
        lines[at] = "}" * -depth
        while depth > 0 and at + 1 < len(lines):
            at += 1
            depth += lines[at].count("{") - lines[at].count("}")
            lines[at] = "}" * -depth
    return lines


def pruned(root, crate):
    """Blanks the lines that Rattle refuses until it accepts the rest, as tests/random/README.md says, and gives the MIR."""
    mir = root.with_suffix(".mir")
    for _ in range(ROUNDS):
        try:
            run(RATTLE, "mir", "--unproved", "--crate-name", crate, "--output", mir, *source(STANDARD, root))
            return mir
        except Refused as error:
            wrong = {int(it) for it in re.findall(rf"^ *--> {re.escape(str(root))}:(\d+):", str(error), re.M)}
        lines = root.read_text().split("\n")
        if not wrong or any(re.search(r"\bmod (part|case|support)|fn main", lines[it - 1]) for it in wrong):
            raise Refused("no line can go")
        left = without(lines, sorted(wrong))
        if left == lines:
            raise Refused("no line can go")
        root.write_text("\n".join(left))
    raise Refused("it takes too many rounds")


def topic_cases(topic, count):
    """Each case is two modules, and the `run` of the second logs what it does. Each becomes a program of its own."""
    if count == 0:
        return []
    text = run("/proofs/random_program", TOPIC_SEED, topic).decode()
    parts = re.split(r"^(?=(?:pub )?mod part\d+ )", text, flags=re.M)[1:]
    return [(topic, re.search(r"mod case(\d+) ", part)[1], part) for part in parts[:count]]


def random(case, seeds):
    topic, number, part = case
    crate = f"{topic}{number}"
    own = OUT / "random" / crate
    own.mkdir(parents=True)
    (own / "support.rt").write_bytes(Path("tests/random/support.rt").read_bytes())
    root = own / "main.rt"
    root.write_text(f"#![dialect(Rust)]\nmod support;\n{part.replace('use support::', 'use crate::support::')}\nfn main() {{ case{number}::run(); support::finish(); }}\n")
    record = {"name": f"random:{topic}:{number}", "kind": "random", "crate": crate}
    try:
        mir = pruned(root, crate)
        files = [file(target(label), "mir") for label in below(STANDARD)] + [mir]
        return record | {"source": root.read_text()} | answers(crate, files, seeds)
    except Refused as error:
        return record | {"skipped": f"Rattle refuses it: {str(error).strip()[:500]}"}


def timed(make, *words):
    start = monotonic()
    return make(*words) | {"seconds": round(monotonic() - start, 1)}


def main():
    jobs, count = map(int, sys.argv[1:3])
    # /proofs stays read-only under the sandbox's lock for this run.
    check_native(Path("/proofs/join"))
    check_native(Path("/proofs/mirtext"))
    if count:
        check_native(Path("/proofs/random_program"))
    OUT.mkdir()
    # A program waits for its own seeds, so those have threads of their own.
    with ThreadPoolExecutor(jobs) as pool, ThreadPoolExecutor(jobs) as seeds:
        for library in BUNDLED:
            build(target(f"//library/{library}:{library}"))
        cases = [case for found in pool.map(lambda it: topic_cases(it, count), TOPICS) for case in found]
        # Every program is a job of its own, so the ones that take long don't hold up the others.
        done = [pool.submit(timed, corpus, it, seeds) for it in programs(sys.argv[3:])] + [pool.submit(timed, random, it, seeds) for it in cases]
        for it in done:
            print(json.dumps(it.result()), flush=True)


if __name__ == "__main__":
    main()
