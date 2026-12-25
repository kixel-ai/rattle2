"""reach.py [--catalog FILE] [PROGRAM]...

Prints which functions of these programs' MIR, or of all that we translate, Rattle has proved only for pointers of 64 bits.
Those are the ones in which it finds a `usize` or `isize` constant that a word of 32 bits can't hold as it stands, or an
atomic of 64 bits. It fails if those of the library aren't the ones that catalog.txt lists for it, which only a new Rattle
changes. It writes no file."""

import argparse
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def section(text, title):
    """What stands between a title and the next one."""
    start = text.index(title) + len(title)
    end = text.find("\n# ", start)
    return start, len(text) if end < 0 else end


def is_wide(body):
    # A negative one is stored as a word, so its upper half isn't zero.
    for value, kind in re.findall(r"(?<![\w.])(-?\d+):(usize|isize)\b", body):
        if not 0 <= int(value) < 2 ** (32 if kind == "usize" else 31):
            return True
    return re.search(r"intrinsic (atomic_load|atomic_store|swap|compare_exchange|fetch)\.[\w.]+<[ui]64>", body) is not None


def snek(*words):
    return subprocess.run([HERE.parent / "snek.sh", *words], check=True, stdout=subprocess.PIPE, text=True).stdout


def entry(program, crates, wide):
    functions = {}
    for body in re.split(r"(?m)^(?=fn )", snek("inspect", "mir", program))[1:]:
        quoted, plain = re.match(r'fn (?:"([^"]+)"|([\w:]+))', body).groups()
        functions[quoted or plain] = body
    library = {it for it in functions if it.partition("::")[0] in crates}
    # The catalog writes a function's path with dashes, but for its crate.
    listed = {it for it in library if "{}::{}".format(*it.replace("::", "-").split("-", 1)) in wide}
    scanned = {it for it, body in functions.items() if is_wide(body)}
    if listed != scanned & library:
        sys.exit(f"error: in {program}, the catalog has {listed}, and this script finds {scanned & library}")
    count = f"{program}: {len(functions)} functions, {len(library)} of the library, {len(scanned)} only for 64 bits\n"
    return count + "".join(f"  {name}\n" for name in sorted(scanned))


parser = argparse.ArgumentParser()
parser.add_argument("--catalog", type=Path, default=HERE / "catalog.txt")
parser.add_argument("programs", nargs="*")
args = parser.parse_args()

text = args.catalog.read_text()
programs = snek("list").split()
if unknown := [it for it in args.programs if it not in programs]:
    sys.exit(f"error: `snek list` has no {', '.join(unknown)}")
first, last = section(text, "# Functions by crate, and whether")
# `global` is the library's too, and has nothing to list.
crates = {it.split()[1] for it in text[first:last].splitlines()[1:]} | {"global"}
first, last = section(text, "# Those that hold only at 64 bits\n")
wide = {it.split()[1] for it in text[first:last].splitlines()}
for program in args.programs or programs:
    print(entry(program, crates, wide), end="", flush=True)
