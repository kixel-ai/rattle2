"""antt-arm64.py BOOTSTRAP

Makes `build_antt` of Rattle's own bootstrap/steps.sh, in this folder that is ours to change, build a static antt for ARM64 Linux.
Those steps name x86-64 as the only target, and the memory functions beside their allocator are in its assembly.
"""

import sys
from pathlib import Path


def replace(file, old, new):
    text = file.read_text()
    if old not in text:
        sys.exit(f"error: this Rattle's {file.name} isn't the one that this changes: it has no `{old}`")
    file.write_text(text.replace(old, new))


def main():
    folder = Path(sys.argv[1])
    for name in ["steps.sh", "for-musl.sh"]:
        replace(folder / name, "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl")
    # The target's own library has these functions.
    replace(folder / "image/for-antt/lib.rs", '#[path = "../memory.rs"]\nmod memory;\n', "")


main()
