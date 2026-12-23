"""reach.py CENSUS

Prints, for each program that we translate, what of its MIR Rattle has proved only for pointers of 64 bits: the functions
that the census names, and those in which this script itself finds a `usize` or `isize` constant that a word of 32 bits
can't hold as it stands, or an atomic of 64 bits. The second has the program's own functions too."""

import re
import subprocess
import sys
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
CENSUS = dict(reversed(line.split(" ")) for line in Path(sys.argv[1]).read_text().splitlines())
LIBRARY = {name.partition("::")[0] for name in CENSUS}


def in_census(name):
    crate, _, rest = name.partition("::")
    return f"{crate}::{rest.replace('::', '-')}"


def is_wide(body):
    # A negative one is stored as a word, so its upper half isn't zero.
    for value, kind in re.findall(r"(?<![\w.])(-?\d+):(usize|isize)\b", body):
        if not 0 <= int(value) < 2 ** (32 if kind == "usize" else 31):
            return True
    return re.search(r"intrinsic (atomic_load|atomic_store|swap|compare_exchange|fetch)\.[\w.]+<[ui]64>", body) is not None


def run(script, *words):
    return subprocess.run([RATTLE / script, *words], check=True, capture_output=True, text=True).stdout.split()


for program in run("crates.sh"):
    text = (RATTLE / run("crates.sh", program)[-1] / "mir/program.mir").read_text()
    functions = {}
    for body in re.split(r"(?m)^(?=fn )", text)[1:]:
        quoted, plain = re.match(r'fn (?:"([^"]+)"|([\w:]+))', body).groups()
        functions[quoted or plain] = body
    library = [it for it in functions if it.partition("::")[0] in LIBRARY | {"global"}]
    unknown = [it for it in library if in_census(it) not in CENSUS and not it.startswith("global::")]
    if unknown:
        sys.exit(f"error: the census of the library lacks {unknown}, which {program} uses")
    found = {it for it in library if CENSUS.get(in_census(it), "any") != "any"}
    scanned = {it for it, body in functions.items() if is_wide(body)}
    if found != scanned & set(library):
        sys.exit(f"error: in {program}, the census has {found}, and this script finds {scanned & set(library)}")
    print(f"{program}: {len(functions)} functions, {len(library)} of the library, {len(found | scanned)} only for 64 bits")
    for name in sorted(found | scanned):
        print(f"  {name}")
