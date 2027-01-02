"""Keep shadow ports and Rust dialect shrinking relative to the gate's merge base."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

DIALECT = re.compile(r"#\s*!\s*\[\s*dialect\s*\(\s*Rust\s*\)\s*\]")
ROLE = re.compile(r"^# permanent: (toolchain|runtime|fixture)$", re.M)


def git(*args):
    return subprocess.check_output(["git", *args], text=True)


def check(base):
    # Compare paths by identity, so a deletion cannot pay for a different addition.
    old = set(git("ls-tree", "-rz", "--name-only", base).split("\0"))
    changed = set(git("diff", "--no-renames", "--name-only", "-z", base, "--").split("\0"))
    files = set(git("ls-files", "-zco", "--exclude-standard").split("\0"))
    changed.update(files - old)
    roots = {"/".join(name.split("/")[:2]) for name in old if name.count("/") >= 2}

    def previous(path):
        return git("show", f"{base}:{path}") if path in old else ""

    def shrinking(kind, before, after):
        if added := set(after) - set(before):
            raise ValueError(f"new {kind} entry {min(added)} is forbidden")

    def upstream(text):
        return tomllib.loads(text).get("upstream", {})

    def pins(repos):
        return {f"{name}.{pin}" for name, repo in repos.items() for pin in repo.get("pins", {})}

    before, after = upstream(previous("snek.toml")), upstream(Path("snek.toml").read_text())
    shrinking("upstream", before, after)
    shrinking("pin", pins(before), pins(after))

    def shadows(text):
        return tomllib.loads(text).get("shadow-exempt", [])

    coverage = "mir2llvm-tv/coverage.toml"
    exempt = shadows(Path(coverage).read_text())
    shrinking("shadow-exempt", shadows(previous(coverage)), exempt)
    for folder in exempt:
        if not Path(folder, "snek.toml").is_file():
            raise ValueError(f"missing shadow-exempt crate {folder}")

    def require_role(name, text):
        if not ROLE.search(text):
            raise ValueError(f"no new shadow ports: {name} needs '# permanent: toolchain', 'runtime' or 'fixture'")

    def check_glue(name, source):
        # The committed-glue test verifies marked files byte for byte. Never edit a
        # generated manifest to tag it. Even existing sources can be unmarked shadow ports.
        library = f"{source}/library.toml"
        if library in files:
            crates = [row["crate"] for row in tomllib.loads(Path(library).read_text())["crates"]]
        else:
            crates = [source]
        for crate in crates:
            folder = f"rattle/{crate}"
            manifest = f"{folder}/snek.toml"
            if manifest not in files:
                raise ValueError(f"{name} has missing source {crate}")
            text = Path(manifest).read_text()
            own = tomllib.loads(text)
            if folder in exempt or "oracle" in own or "generated" in own:
                raise ValueError(f"{name} needs a permanent source, found {crate}")
            require_role(manifest, text)

    for name in sorted(changed):
        path = Path(name)
        if not path.is_file():
            continue
        root = "/".join(path.parts[:2])
        if name.startswith("parity/") and len(path.parts) >= 3:
            if root not in roots or (path.name == "Cargo.toml" and name not in old):
                raise ValueError(f"new parity workspace at {name} is forbidden")
        if name.startswith("rattle/") and len(path.parts) >= 3 and root not in roots and name.endswith(".rt"):
            if not Path(root, "snek.toml").is_file():
                raise ValueError(f"no new shadow ports: missing {root}/snek.toml")
        if name.startswith("rattle/") and path.name == "snek.toml":
            text = path.read_text()
            original = previous(name)
            manifest = tomllib.loads(text)
            if "oracle" in manifest and "oracle" not in tomllib.loads(original):
                raise ValueError(f"new oracle at {name} is forbidden")
            if name not in old and "generated" in manifest and re.search(r"^generated = ", text, re.M):
                check_glue(name, manifest["generated"]["from"])
            elif name not in old or ROLE.search(original):
                require_role(name, text)
        if name.endswith(".rt") and DIALECT.search(path.read_text()) and not DIALECT.search(previous(name)):
            raise ValueError(f"new Rust dialect at {name} is forbidden")


if __name__ == "__main__":
    try:
        check(os.environ.get("QUEST_BASE") or git("merge-base", "origin/main", "HEAD").strip())
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"repository hygiene: {error}")
