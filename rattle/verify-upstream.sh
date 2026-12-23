#!/usr/bin/env bash
# Proves again, with Anthropic's unpatched Rattle, all that we say is proven, and compares the MIR and the answers that
# we publish with those that it gives. It takes nothing from our fork, and starts without any proof, verdict or cache.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
work=$(mktemp -d "$PWD/.tmp/upstream.XXXXXX")
trap 'rm -rf "$work"' EXIT
export RATTLE_PIN=upstream
rattle/toolchain.sh

# Each has a folder for its proofs, so they can run at once.
published() {
	RATTLE_PROOFS=$work/published MIR_TO=$work/mir rattle/mir.sh || return
	local folder same=yes
	for folder in rattle/{,*/}*/mir; do diff -r "$work/mir/${folder#rattle/}" "$folder" || same=; done
	[ "$same" ]
}
race() { RATTLE_PROOFS=$work/race rattle/prove.sh rattle/wait rattle/wait/race; }
paths() { RATTLE_PROOFS=$work/paths rattle/prove.sh rattle/paths; }

jobs=()
for it in published race paths; do
	$it &
	jobs+=($!)
done
failed=
for job in "${jobs[@]}"; do wait "$job" || failed=yes; done
if [ "$failed" ]; then
	echo "error: Anthropic's Rattle doesn't confirm all that we publish" >&2
	exit 1
fi
echo "Anthropic's Rattle proves all of it"
