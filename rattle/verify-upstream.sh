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
spike() { RATTLE_PROOFS=$work/spike rattle/mir.sh "$work/mir" && diff -r "$work/mir" rattle/spike/mir; }
wait_core() { RATTLE_PROOFS=$work/wait rattle/prove.sh rattle/wait rattle/wait/race; }
paths() { RATTLE_PROOFS=$work/paths rattle/prove.sh rattle/paths; }

jobs=()
for it in spike wait_core paths; do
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
