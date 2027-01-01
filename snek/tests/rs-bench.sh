#!/usr/bin/env bash
# Negative control for a committed fixture. Run inside nix develop .#bench with quest gate.
set -euo pipefail
snek=$(realpath "$1")
unset CARGO_MANIFEST_DIR
mkdir -p .tmp
work=$(mktemp -d .tmp/rs-bench.XXXXXXXX)
trap 'git worktree remove --force "$work"' EXIT
git worktree add --quiet --detach "$work" HEAD
(
	cd "$work"
	# First the unchanged translation must pass, including its checksum.
	bench=("$snek" rs bench bit_loops --base HEAD --max-regression 0)
	"${bench[@]}"
	# Double the work inside just one measured function without changing its answer.
	sed -i '/^    prefixes(black_box(bytes))$/i\    black_box(prefixes(black_box(bytes)));' generated/bit_loops/benches/loops.rs
	if "${bench[@]}" --json >report.json 2>failure; then
		echo "injected instruction regression passed" >&2
		exit 1
	fi
	grep -F 'bit_loops prefixes_port: base ' failure
	grep -F 'just rs-inspect bit_loops --base ' failure
	python3 - <<'PY'
import json
from pathlib import Path

report = json.loads(Path("report.json").read_text())
assert report["ok"] is False
assert "prefixes_port" in report["error"]
assert "residuals_port" not in report["error"]
PY
)
