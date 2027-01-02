"""steps.py stdlib | mirtext | interpret | rattle_format | corpus

Runs in the sandbox, and does with Rattle's command line what Rattle's own Bazel rules do (bazel/proofs.bzl). `snek`
proves our crates with what this makes.

  stdlib     checks the logic and proves the standard library, from Rattle's source in this folder, into /stdlib
  mirtext    compiles /ours/mirtext, which no proof covers, into /proofs/mirtext
  interpret  does the same with /ours/interpret, into /proofs/interpret
  rattle_format  compiles Rattle's own tools/format, with none of its proofs, into /proofs/rattle_format
  corpus     compiles /ours/corpus/join and Rattle's own tests/random, which no proof covers either, into /proofs/join and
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
    depth: int | None = None
    const_eval: bool = False
    unproved: list[str] = field(default_factory=list)

    @property
    def root(self):
        return self.source / "src/lib.rt"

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
        crates[name] = Crate(name, source / name, STDLIB / "crates" / name, deps, **attributes)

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
    add("arena", "core", depth=1)
    return crates


def rattle(step, output, *words):
    start = time.monotonic()
    flags = ["--unproved"] if step in ("mir", "object") else []
    command = [str(it) for it in [RATTLE, step, *flags, "--output", output, *words]]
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
    return ["--crate-name", crate.name, "--library-crates", ",".join(it.name for it in library)]


def prove(crate, pool):
    """Compiles and proves a crate, and returns once others can use it. Its theorem may take longer, in the Future."""
    interfaces = each("--interface", [it.file("rti") for it in crate.deps])
    layouts = each("--codegen-interface", [it.file("rtc") for it in crate.deps])
    named = names(crate, [crate])

    source = [*interfaces, *layouts, crate.root]
    compiled = [
        pool.submit(rattle, "interface", crate.file("rti"), *named, "--codegen-output", crate.file("rtc"), *source),
        pool.submit(rattle, "bodies", crate.file("rtb"), *named, "--export-output", crate.file("rtg"), *source),
    ]

    logic = ["--checked-logic", STDLIB / "checked_logic", *logic_words("logic")]
    contracts = each("--contracts", [it.file("contracts") for it in crate.below()])
    depth = [] if crate.depth is None else ["--max-type-depth", crate.depth]
    # Rattle needn't track what it reads, since nothing here runs a step again.
    common = [*logic, *depth, *interfaces, *(layouts if crate.const_eval else []), *contracts, "--untracked"]
    proofs = [f"{it.relative_to(crate.source / 'proofs')}={it}" for it in antt_files(crate, "proofs")]
    proofs = [*each("--unproved-module", crate.unproved), *each("--antt", proofs)]

    def theorem():
        own_contracts = ["--contracts", crate.file("contracts")]
        proof("theorem", crate.file("theorem"), *named, *common, *own_contracts, *proofs, "--sliced", crate.root)
        proof("typing", crate.file("typing"), *named, *logic, *contracts, crate.file("theorem"), "--sliced")

    named_below = names(crate, [*crate.below(), crate])
    proof("contracts", crate.file("contracts"), *named_below, *common, *each("--antt", specs(crate)), crate.root)
    proved = pool.submit(theorem)
    for it in compiled:
        it.result()
    return proved


@functools.cache
def hash_of_compiler():
    with open(RATTLE, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def key_of(files, *words):
    """Names all that some outputs are made from, with the compiler itself, since another may take its place at /stdlib.
    `sandbox.sh` gives the commit of the source at /rattle, but not to `snek`, which keeps no output here."""
    key = hashlib.sha256(repr((hash_of_compiler(), os.environ["RATTLE_COMMIT"], *words)).encode())
    for file in [Path(__file__), *files]:
        key.update(f"\0{file}\0{hashlib.sha256(Path(file).read_bytes()).hexdigest()}".encode())
    return key.hexdigest()


def remove(name):
    """Deletes the outputs of this name."""
    for old in [PROOFS / f"{name}.key", PROOFS / name, *PROOFS.glob(f"{name}.*")]:
        if old.is_dir() and not old.is_symlink():
            shutil.rmtree(old)
        else:
            old.unlink(missing_ok=True)


def once(name, key, make):
    """Makes the outputs of this name, unless they are there and made from the same. If that fails, none are left."""
    record = PROOFS / f"{name}.key"
    if record.exists() and record.read_text() == key:
        print(f" cached    {name}", file=sys.stderr)
        return
    remove(name)
    make()
    record.write_text(key)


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
        "antt:solver": "antt/lib/solver",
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
    # library/arena/src/lib.rt links into this tree in the pinned checkout.
    rust = STDLIB / "licenses/rust"
    rust.mkdir()
    for file in ["COPYRIGHT", "LICENSE-APACHE", "LICENSE-MIT"]:
        shutil.copyfile(Path("library/third_party/rust") / file, rust / file)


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

    # The compiler's own header reader and writer use this generated crate. Take the stamp
    # from the compiler that proved this bundle, including on a native ARM64 bootstrap.
    with (STDLIB / "crates/core.rti").open("rb") as file:
        stamp = re.fullmatch(rb"rattle ([0-9a-f]{16}) interface\n", file.readline())
    if not stamp:
        sys.exit("error: invalid compiler stamp in core.rti")
    (STDLIB / "compiler_source.rt").write_bytes(b'pub const HASH: &[u8] = b"' + stamp[1] + b'";\n')


def compiler_labels():
    """What most of our tools use of the compiler."""
    labels = ["codegen", "object"]
    return [f"compiler/backend/{it}" for it in labels] + [f"compiler/{it}" for it in ("base", "encoding", "interpreter", "limits", "mir", "resolve", "syntax", "types")] + ["compiler/backend/bodies:mir_library", "compiler/cli/header:file_header", "compiler/cli", "compiler/backend/link/versions:link_versions"]


def make_on_compiler(name, root, labels):
    """Compiles a program that uses these of Rattle's own crates."""
    script = """
        source bootstrap/steps.sh
        for label; do crates "$label"; done | awk '!seen[$0]++' | while read -r crate; do
            echo "$(name "$crate") $(root "$crate")" $(for dep in $(dependencies "$crate"); do name "$dep"; done)
        done"""
    listed = subprocess.run(["bash", "-euo", "pipefail", "-c", script, "bash", *labels, "library/std"], check=True, capture_output=True, text=True)
    crates = []
    for line in listed.stdout.splitlines():
        crate, *rest = line.split(" ")
        if crate == "compiler_source":
            rest[0] = str(STDLIB / "compiler_source.rt")
        if crate == "table_listings":
            rest[0] = str(STDLIB / "listings.rt")
        crates.append(f"{crate}={','.join(it for it in rest if it)}")
    uses = [re.split("[/:]", it)[-1] for it in labels]
    crates.append(f"{name}={root},core,std,{','.join(uses)}")
    library = ",".join(standard_library(Path("library")))
    rattle("build", PROOFS / name, "--unproved", "-O3", "--crate-name", name, "--library-crates", library, *crates)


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
        case ["mirtext" | "interpret" as name]:
            read = sorted(Path(f"/ours/{name}").glob("**/*.rt"))
            once(name, key_of(read), lambda: make_on_compiler(name, f"/ours/{name}/src/main.rt", compiler_labels()))
        case ["rattle_format" as name]:
            once(name, key_of([]), lambda: make_on_compiler(name, "tools/format/cli/src/main.rt", ["compiler/base", "tools/format"]))
        case ["corpus"]:
            root = Path("/ours/corpus/join/src/main.rt")
            once("join", key_of([root]), lambda: make_on_compiler("join", root, compiler_labels()))
            once("random_program", key_of([]), make_random_program)
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
