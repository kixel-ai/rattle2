#!/usr/bin/env python3
"""render-brew.py VERSION RELEASE

Prints the Homebrew formula of this version, with the hashes of the archives in the folder RELEASE.
"""

import hashlib
import re
import sys
from pathlib import Path

TEMPLATE = Path(__file__).resolve().parent.parent / ".github/homebrew/Formula/snek.rb.tmpl"
PLATFORMS = ["aarch64-darwin", "aarch64-linux", "x86_64-linux"]


def render(template: str, version: str, release: Path) -> str:
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        sys.exit(f"error: {version} isn't a version such as 0.1.0")
    values = {"__VERSION__": version}
    for platform in PLATFORMS:
        archive = release / f"snek-{platform}.tar.gz"
        if not archive.is_file():
            sys.exit(f"error: no {archive}")
        name = platform.upper().replace("-", "_")
        values[f"__SHA256_{name}__"] = hashlib.sha256(archive.read_bytes()).hexdigest()
    found = re.findall(r"__[A-Z0-9_]+?__", template)
    if sorted(found) != sorted(values):
        sys.exit(f"error: the template has {sorted(found)}, and not each of {sorted(values)} once")
    for name, value in values.items():
        template = template.replace(name, value)
    return template


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.stdout.write(render(TEMPLATE.read_text(), sys.argv[1], Path(sys.argv[2])))
