"""reach.py [--check] [--catalog FILE] [PROGRAM]...

Rewrites what catalog.txt says of these programs, or of all that we translate: which functions of their MIR Rattle has
proved only for pointers of 64 bits. Those are the ones that the catalog lists for the library, and those in which this
script itself finds a `usize` or `isize` constant that a word of 32 bits can't hold as it stands, or an atomic of 64
bits. The second has the program's own functions too. It takes the library's from the catalog, so it needs no run of
`just stdlib32`, but for a new Rattle.

With --check, it only fails if the catalog names other programs than we translate."""

import argparse
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OURS = "# What our programs have of those, and of their own\n"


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
    print(f"{program}: {len(functions)} functions, {len(scanned)} only for 64 bits", file=sys.stderr)
    count = f"{program}: {len(functions)} functions, {len(library)} of the library, {len(scanned)} only for 64 bits\n"
    return count + "".join(f"  {name}\n" for name in sorted(scanned))


parser = argparse.ArgumentParser()
parser.add_argument("--check", action="store_true")
parser.add_argument("--catalog", type=Path, default=HERE / "catalog.txt")
parser.add_argument("programs", nargs="*")
args = parser.parse_args()

text = args.catalog.read_text()
start, end = section(text, OURS)
entries = {it.partition(":")[0]: it for it in re.split(r"(?m)^(?=\w)", text[start:end].rstrip("\n") + "\n") if it.strip()}
programs = snek("list").split()

if args.check:
    missing = [it for it in programs if it not in entries]
    stale = [it for it in entries if it not in programs]
    if missing:
        print(f"error: rattle/stdlib32/catalog.txt lacks {', '.join(missing)}", file=sys.stderr)
        print(f"  To add them, in seconds: just stdlib32-programs {' '.join(missing)}", file=sys.stderr)
    if stale:
        print(f"error: rattle/stdlib32/catalog.txt has {', '.join(stale)}, which we don't translate", file=sys.stderr)
        print(f"  To drop them, in seconds: just stdlib32-programs {programs[0]}", file=sys.stderr)
    sys.exit(bool(missing or stale))

if unknown := [it for it in args.programs if it not in programs]:
    sys.exit(f"error: `snek list` has no {', '.join(unknown)}")
first, last = section(text, "# Functions by crate, and whether")
# `global` is the library's too, and has nothing to list.
crates = {it.split()[1] for it in text[first:last].splitlines()[1:]} | {"global"}
first, last = section(text, "# Those that hold only at 64 bits\n")
wide = {it.split()[1] for it in text[first:last].splitlines()}
for program in args.programs or programs:
    entries[program] = entry(program, crates, wide)
body = "".join(entries[it] for it in programs if it in entries)
args.catalog.write_text(text[:start] + body + text[end:])
