"""Lists the crates of ours that `kuic_packets_script` uses, each after those that it uses itself.

The script is never proven, so it has no snek.toml, by which `snek` would know.
"""

import tomllib
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
USES = ["kuic_packets_in", "kuic_packets_out", "kuic_cids", "qmux_streams"]


def add(name, crates):
    if name in crates:
        return
    for it in tomllib.loads((RATTLE / name / "snek.toml").read_text()).get("deps", []):
        add(it, crates)
    crates.append(name)


crates = []
for it in USES:
    add(it, crates)
print("\n".join(crates))
