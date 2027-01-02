"""Lists the crates of ours that `kuic_packets_script` uses, each after those that it uses itself.

The script is never proven, so it has no snek.toml, by which `snek` would know.
"""

import os
import subprocess
import sys
import tomllib
from pathlib import Path

RATTLE = Path(__file__).resolve().parent.parent
ROOT = RATTLE.parent
USES = ["kuic_conn", "qmux_streams"]
ROOT_MANIFEST = tomllib.loads((ROOT / "snek.toml").read_text())
EXTERNAL = ROOT_MANIFEST.get("external", {})
CACHE = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "snek" / "git"


def external_path(name):
    pin = EXTERNAL.get(name)
    if pin is None:
        return None
    path = CACHE / pin["rev"] / pin["path"]
    if not path.is_dir():
        subprocess.run([str(ROOT / "rattle/snek.sh"), "fetch", "--sources"], check=True, stdout=subprocess.DEVNULL)
    if not path.is_dir():
        raise SystemExit(f"the external {name} is not in {path}")
    return path


def folder(name):
    local = RATTLE / name
    return local if (local / "snek.toml").is_file() else external_path(name)


def add(name, crates):
    if name in crates:
        return
    path = folder(name)
    if path is None:
        raise SystemExit(f"no local or pinned crate named {name}")
    for it in tomllib.loads((path / "snek.toml").read_text()).get("deps", []):
        add(it, crates)
    crates.append(name)


crates = []
for it in USES:
    add(it, crates)
if "--bindings" in sys.argv:
    for name in crates:
        path = external_path(name)
        if path is not None:
            print(f"{name}\t{path}")
elif "--local" in sys.argv:
    print("\n".join(name for name in crates if name not in EXTERNAL))
else:
    print("\n".join(crates))
