"""Inside sandbox.sh, turn export-compiler-mir.sh's /export into hosted packages in /out.

The first time, /tools has x86-64 join and hosted_mir. Their own packages let ARM do the same job thereafter.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

CHECKOUT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(CHECKOUT))
import steps
from hosted import make as hosted
from lines import make as lines

# Panic messages have the names that sources were compiled by. So every host names them alike: relative to a folder that
# `main` makes, where `ours` leads to this checkout's `rattle/` and `tmp` has what we generate.
OURS = Path("ours")
TMP = Path("tmp")


def hosted_sources():
    source = TMP / "hosted/src"
    source.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(OURS / "hosted/src", source)
    for name in hosted.SHARED:
        shutil.copyfile(OURS / "mirtext/src" / f"{name}.rt", source / f"{name}.rt")
    return source / "main.rt"


def rattle_source(path, folder):
    """A copy of this folder of the pinned Rattle that is ours to change."""
    shutil.copytree(Path(os.environ.get("RATTLE_SOURCE", "/rattle")) / "rattle" / path, folder)
    folder.chmod(folder.stat().st_mode | 0o200)
    for path in folder.rglob("*"):
        path.chmod(path.stat().st_mode | 0o200)


def marked_source(folder):
    rattle_source("compiler/lower", folder)
    file = folder / "src/emitter.rt"
    text = file.read_text()
    if text.count(lines.BEFORE) != 1:
        sys.exit("error: this Rattle's compiler/lower isn't the one that this changes")
    file.chmod(0o644)
    file.write_text(text.replace(lines.BEFORE, lines.MARK + lines.BEFORE))
    return folder / "src/lib.rt"

steps.STDLIB = Path(os.environ.get("RATTLE_STDLIB", "/stdlib"))
steps.RATTLE = steps.STDLIB / "rattle"
LIBRARY = ",".join(steps.standard_library(Path("library")))


def words_for(name, dependencies, export):
    """Reuse exactly the interfaces that compiled the other crates. `compile_interface` made those that the compiler lacks."""
    words = ["--crate-name", name, "--library-crates", LIBRARY]
    for dep in dependencies:
        folder = TMP if (TMP / f"{dep}.interface").exists() else export
        words.extend(["--interface", folder / f"{dep}.interface", "--codegen-interface", folder / f"{dep}.codegen-interface"])
    return words


def compile_interface(name, root, dependencies, export):
    for step in ["interface", "codegen-interface"]:
        steps.rattle(step, TMP / f"{name}.{step}", *words_for(name, dependencies, export), root)


def compile_mir(name, root, dependencies, export):
    path = TMP / f"{name}.mir"
    steps.rattle("mir", path, *words_for(name, dependencies, export), root)
    return path


def below(deps, crates, files):
    """The MIR of these crates and of all that they use, in the order of `crates`."""
    needed = set(deps)
    for crate in reversed(crates):
        if crate in needed:
            needed.update(crates[crate])
    return {it: files[it] for it in crates if it in needed}


def package(name, files, join, hosted_mir, out):
    whole = TMP / "whole"
    subprocess.run([join, whole, name, *files], check=True)
    with (out / f"{name}.hosted.json").open("wb") as file:
        subprocess.run([hosted_mir, whole, f"{name}::main", "os::thread_local::destroy_all"], stdout=file, check=True)


def export_compiler(export, compiler=None):
    """Export the pinned compiler's MIR without relying on a host-native compiler checkout.

    The checkout mounted at /rattle is read-only. A writable copy is therefore used for the
    generated table-listings, logic-hash and source-hash crates. AnTT is deliberately not run
    here because the stdlib bundle already attests the generated listings source.
    """
    source_root = Path(os.environ.get("RATTLE_SOURCE", "/rattle"))
    compiler = compiler or steps.RATTLE
    checkout = source_root / "rattle"
    listings = steps.STDLIB / "listings.rt"
    if not checkout.is_dir():
        raise RuntimeError(f"no pinned Rattle checkout at {checkout}")
    if not listings.is_file():
        raise RuntimeError(f"no generated table listings at {listings}")
    export = Path(export)
    export.mkdir(parents=True, exist_ok=True)
    source = Path(tempfile.mkdtemp(prefix="compiler-source-"))
    try:
        subprocess.run(["cp", "-r", str(checkout), str(source / "rattle")], check=True)
        # The cached source is read-only, and so is a copy of it.
        subprocess.run(["chmod", "-R", "u+w", str(source / "rattle")], check=True)
        shutil.rmtree(source / "rattle/build", ignore_errors=True)
        for sibling in ("antt", "x86-model"):
            (source / sibling).symlink_to(source_root / sibling)
        generated = source / "rattle/build/compiler"
        (generated / "backend/abi/tables/listings/src").mkdir(parents=True)
        (generated / "proving/logic-hashes/src").mkdir(parents=True)
        (generated / "cli/source-hash/src").mkdir(parents=True)
        shutil.copyfile(listings, generated / "backend/abi/tables/listings/src/lib.rt")

        script = """
set -euo pipefail
compiler=$1
export_dir=$2
source bootstrap/steps.sh
unproved_options "$compiler"
hash_logic | compiler/proving/logic-hashes/quote.sh > build/compiler/proving/logic-hashes/src/lib.rt
hash_compiler | compiler/cli/source-hash/quote.sh > build/compiler/cli/source-hash/src/lib.rt
mkdir -p "$export_dir"
for crate in $(crates compiler/cli/rattle); do
    echo "$(name "$crate") $(root "$crate")" $(for dependency in $(dependencies "$crate"); do name "$dependency"; done)
done > "$export_dir"/crates
for crate in $(crates compiler/cli/rattle); do
    source_step "$compiler" "$export_dir" "$crate" interface
    source_step "$compiler" "$export_dir" "$crate" codegen-interface
    source_step "$compiler" "$export_dir" "$crate" mir
done
source_step "$compiler" "$export_dir" compiler/antt shims
(cd "$export_dir" && sha256sum crates *.mir antt.shims > SHA256SUMS)
"""
        subprocess.run(["bash", "-euo", "pipefail", "-c", script, "bash", compiler, export], cwd=source / "rattle", check=True)
    finally:
        shutil.rmtree(source, ignore_errors=True)


def main(export=None, out=None, join=None, hosted_mir=None):
    tools = Path(os.environ.get("RATTLE_TOOLS", "/tools"))
    export = export or Path(os.environ.get("RATTLE_EXPORT", "/export"))
    out = out or Path(os.environ.get("RATTLE_OUT", "/out"))
    join = join or tools / "join"
    hosted_mir = hosted_mir or tools / "hosted_mir"
    os.chdir(tempfile.mkdtemp(prefix="packages-"))
    OURS.symlink_to(CHECKOUT)
    TMP.mkdir()
    if not (export / "SHA256SUMS").is_file():
        export_compiler(export)
    subprocess.run(["sha256sum", "--check", "--quiet", "SHA256SUMS"], cwd=export, check=True)
    crates = {}
    for line in (export / "crates").read_text().splitlines():
        name, _, *deps = line.split()
        crates[name] = deps
    files = {name: export / f"{name}.mir" for name in crates}
    package("rattle", files.values(), join, hosted_mir, out)
    shutil.copyfile(export / "antt.shims", out / "antt.shims")

    # The same direct dependencies as steps.compiler_labels and lines/make.py.
    common = "core std codegen object base encoding interpreter limits mir resolve syntax types mir_library file_header cli link_versions"
    programs = {
        "join": (str(OURS / "corpus/join/src/main.rt"), common),
        "hosted_mir": (hosted_sources(), "core std foreign mir_library codegen object base encoding limits mir cli file_header link_versions"),
        "mirtext": (str(OURS / "mirtext/src/main.rt"), common),
        "interpret": (str(OURS / "interpret/src/main.rt"), common),
        "lines": (str(OURS / "lines/src/main.rt"), "core std base cli codegen driver encoding engine files limits mir mir_library object pool resolve syntax"),
    }
    for name, (root, uses) in programs.items():
        deps = uses.split()
        inputs = below(deps, crates, files)
        if name == "lines":
            inputs["lower"] = compile_mir("lower", marked_source(TMP / "lower"), crates["lower"], export)
        package(name, [*inputs.values(), compile_mir(name, root, deps, export)], join, hosted_mir, out)

    # Rattle's own formatter, of which the compiler uses nothing.
    rattle_source("tools/format", TMP / "format")
    root, deps = TMP / "format/src/lib.rt", "core std base walk goal_lemmas syntax".split()
    compile_interface("format", root, deps, export)
    inputs = [*below(deps, crates, files).values(), compile_mir("format", root, deps, export)]
    program = compile_mir("rattle_format", TMP / "format/cli/src/main.rt", "core std base format".split(), export)
    package("rattle_format", [*inputs, program], join, hosted_mir, out)


if __name__ == "__main__":
    main()
