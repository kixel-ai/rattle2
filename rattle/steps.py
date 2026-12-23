"""steps.py stdlib | prove [--executable | --tests | --unproved] CRATE... | mirtext | corpus

Runs in the sandbox, and does with Rattle's command line what Rattle's own Bazel rules do (bazel/proofs.bzl).

  stdlib   checks the logic and proves the standard library, from Rattle's source in this folder, into /stdlib
  prove    proves the crates at /crates/CRATE with /stdlib, into /proofs. Each can use those before it. If the last one
           has a src/main.rt (it may have a src/lib.rt too), it gets a verdict, which writes the MIR that it covers to /proofs/CRATE.mir. With
           --executable, a second verdict writes /proofs/CRATE. With --tests, the last one is a library, which is
           proved with its #[test] functions, and they run. With --unproved, it only compiles the program, into
           /proofs/CRATE-unproved, and proves nothing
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
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

STDLIB = Path("/stdlib")
PROOFS = Path("/proofs")
RATTLE = STDLIB / "rattle"
# The environment and the threads that Rattle's Bazel rules give a proof.
TUNING = "glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000"
THREADS = "12"
# How many steps may run at once. The standard library's largest theorem takes 8 GB.
STEPS = 5
CALL_TABLE = Path("/tmp/call-table")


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


def rattle(step, output, *words):
    start = time.monotonic()
    command = [str(it) for it in [RATTLE, step, "--output", output, *words]]
    done = subprocess.run(command, env=os.environ | {"GLIBC_TUNABLES": TUNING})
    if done.returncode != 0:
        sys.exit(f"error: the {step} step of {Path(output).name} failed")
    print(f"{time.monotonic() - start:7.1f} s  {Path(output).name}", file=sys.stderr, flush=True)


def proof(step, output, *words):
    """A step that uses AnTT, which trusts the cache beside its output. AnTT has accepted false statements because of a
    stale one (docs/THREAT_MODEL.md), so no step ever starts with one."""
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


def prove(crate, pool):
    """Compiles and proves a crate, and returns once others can use it. Its theorem may take longer, in the Future."""
    own = [crate] if crate.is_library else []
    library_below = [it for it in crate.below() if it.is_library]
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    layouts = each("--codegen-interface", [it.file("rtc") for it in crate.deps])
    named = names(crate, own)

    source = [*interfaces, *layouts, crate.root]
    compiled = [
        pool.submit(rattle, "interface", crate.file("rti"), *named, "--codegen-output", crate.file("rtc"), *source),
        pool.submit(rattle, "bodies", crate.file("rtb"), *named, "--export-output", crate.file("rtg"), *source),
    ]
    if crate.is_program:
        # The items that macros write, which `mirtext interface` reads.
        compiled.append(pool.submit(rattle, "expand", crate.file("expansion"), *named, *source))

    logic = ["--checked-logic", STDLIB / "checked_logic", *logic_words("logic")]
    depth = [] if crate.depth is None else ["--max-type-depth", crate.depth]
    contracts = each("--contracts", [it.file("contracts") for it in dict.fromkeys(library_below + crate.deps)])
    # Rattle needn't track what it reads, since any change runs all of the crate's steps again.
    common = [*logic, *depth, *interfaces, *(layouts if crate.const_eval else []), *contracts, "--untracked"]
    proofs = [f"{it.relative_to(crate.source / 'proofs')}={it}" for it in antt_files(crate, "proofs")]
    proofs = [*each("--unproved-module", crate.unproved), *each("--antt", proofs)]
    sliced = ["--sliced"] if crate.is_library else []

    def theorem():
        if crate.is_program:
            # Its theorem checks its contracts, and its verdict its types.
            proof("theorem", crate.file("theorem"), *named, *common, *proofs, *each("--spec", specs(crate)), crate.root)
            return
        own_contracts = ["--contracts", crate.file("contracts")]
        proof("theorem", crate.file("theorem"), *named, *common, *own_contracts, *proofs, *sliced, crate.root)
        below = each("--contracts", [it.file("contracts") for it in crate.below()])
        proof("typing", crate.file("typing"), *named, *logic, *below, crate.file("theorem"), *sliced)

    if not crate.is_program:
        named_below = names(crate, library_below + own)
        proof("contracts", crate.file("contracts"), *named_below, *common, *each("--antt", specs(crate)), crate.root)
    proved = pool.submit(theorem)
    for it in compiled:
        it.result()
    return proved


def verdict(program, output, *options):
    crates = [*program.below(), program]
    # A verdict checks the types of what it takes from the standard library, and of the program.
    theorems = [it.file("theorem" if it.is_library or it is program else "typing") for it in crates]
    logic = ["--checked-logic", STDLIB / "checked_linux_logic", *logic_words("linux_logic")]
    bodies = each("--bodies", [it.file("rtb") for it in crates])
    proof("verdict", output, *names(program, []), *logic, *options, *bodies, *theorems)


@functools.cache
def hash_of_compiler():
    with open(RATTLE, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def key_of(files, *words):
    """Names all that some outputs are made from, with the compiler itself, since another may take its place at /stdlib."""
    key = hashlib.sha256(repr((hash_of_compiler(), *words)).encode())
    for file in [Path(__file__), Path("/ours/pin.sh"), *files]:
        key.update(f"\0{file}\0{hashlib.sha256(Path(file).read_bytes()).hexdigest()}".encode())
    return key.hexdigest()


def remove(name):
    """Deletes the outputs of this name."""
    for old in [PROOFS / f"{name}.key", PROOFS / name, *PROOFS.glob(f"{name}.*")]:
        if old.is_dir() and not old.is_symlink():
            shutil.rmtree(old)
        else:
            old.unlink(missing_ok=True)


def once(name, key, make, later=()):
    """Makes the outputs of this name, unless they are there and made from the same. If that fails, none are left, nor
    any of the later names, which may use them."""
    record = PROOFS / f"{name}.key"
    if record.exists() and record.read_text() == key:
        print(f" cached    {name}", file=sys.stderr)
        return
    for it in [name, *later]:
        remove(it)
    make()
    record.write_text(key)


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
    once(program.out.name, key_of(read), make)


def prove_harness(crate, pool):
    """Proves Rattle's own program that runs one of the crate's tests, and lists them."""
    source = Path("/tmp/harness")
    (source / "src").mkdir(parents=True)
    shutil.copyfile("bazel/harness/plain.rt", source / "src/main.rt")
    shutil.copyfile("bazel/harness/protocol.rt", source / "src/protocol.rt")
    harness = Crate(f"{crate.name}_harness", source, Path(crate.file("harness")), [*crate.deps, crate], const_eval=True)
    prove(harness, pool).result()
    verdict(harness, harness.out)
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    layouts = each("--codegen-interface", [it.file("rtc") for it in crate.deps])
    rattle("test-list", crate.file("test-list"), *names(crate, []), *interfaces, *layouts, crate.root)


def run_tests(crate):
    # The second program is for tests with `io` clauses, which we don't support. An empty one fails them.
    Path("/tmp/no-io-harness").touch()
    command = ["bash", "bazel/run_tests.sh", crate.file("harness"), "/tmp/no-io-harness", crate.file("test-list")]
    if subprocess.run(command).returncode != 0:
        sys.exit(f"error: the tests of {crate.name} failed")


def prove_crates(words, pool):
    options = [it for it in words if it.startswith("--")]
    if len(options) > 1 or not set(options) <= {"--executable", "--tests", "--unproved"}:
        sys.exit(__doc__)
    has_executable, has_tests, is_unproved = (it in options for it in ("--executable", "--tests", "--unproved"))
    known = standard_library(Path("/none"))
    deps = [known["core"], known["std"]]
    crates = [it for it in words if it not in options]
    # Each kind of output has a name of its own, so nothing without a proof has the name of what has one.
    outputs = crates[:-1] + [crates[-1] + ("-tests" if has_tests else "-unproved" if is_unproved else "")]
    for index, name in enumerate(crates):
        is_tested = has_tests and index == len(crates) - 1
        crate = Crate(name, Path("/crates") / name, PROOFS / outputs[index], list(deps), const_eval=True, keeps_tests=is_tested)
        crate.is_below = is_tested or index < len(crates) - 1
        if name in known or not re.fullmatch(r"[a-z_][a-z0-9_]*", name) or name in [it.name for it in deps]:
            sys.exit(f"error: {name} is not a new name for a crate")
        if not crate.root.exists():
            sys.exit(f"error: {name} has neither src/lib.rt nor src/main.rt")
        if deps[-1].is_program:
            sys.exit(f"error: {deps[-1].name} is a program, so it has to be the last crate")
        if is_tested and crate.is_program:
            sys.exit(f"error: {name} is a program, and --tests needs a library")
        if is_unproved:
            deps.append(crate)
            continue

        # All that the sandbox has of the crate, and what its steps read of those before it.
        read = sorted(it for it in crate.source.glob("**/*") if it.is_file())
        ends = ["rti", "rtc", "contracts", *(["rtb", "typing"] if crate.is_program else [])]
        read += [it.file(end) for it in crate.below() if not it.is_library for end in ends]
        words = ["program"] if crate.is_program else []
        words += ["--executable"] if crate.is_program and has_executable else []

        def make():
            prove(crate, pool).result()
            if crate.is_program:
                verdicts = [pool.submit(verdict, crate, crate.file("mir"), "--mir")]
                if has_executable:
                    verdicts.append(pool.submit(verdict, crate, crate.out))
                for it in verdicts:
                    it.result()
            if is_tested:
                prove_harness(crate, pool)

        once(outputs[index], key_of(read, *words), make, outputs[index + 1 :])
        if is_tested:
            run_tests(crate)
        deps.append(crate)
    if is_unproved:
        build_unproved(deps[2:], known)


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
        case ["mirtext"]:
            read = sorted(Path("/ours/mirtext").glob("**/*.rt"))
            once("mirtext", key_of(read), lambda: make_on_compiler("mirtext", "/ours/mirtext/src/main.rt"))
        case ["corpus"]:
            root = Path("/ours/corpus/join/src/main.rt")
            once("join", key_of([root]), lambda: make_on_compiler("join", root))
            once("random_program", key_of([]), make_random_program)
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
