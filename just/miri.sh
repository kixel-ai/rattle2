#!/usr/bin/env bash
# miri.sh [--strict-provenance] [-- CARGO_ARGUMENT...]
#
# Runs `snek test --target miri`, with as many interpreters as the gate reserves cores and memory for. SNEK_MIRI_JOBS says how many,
# or else `snek` does. With `--strict-provenance`, first runs mir2rs's strict-provenance Miri check inside the same gate reservation.
set -euo pipefail

strict_provenance=
if [ "${1:-}" = --strict-provenance ]; then
	strict_provenance=yes
	shift
fi

cd "$(dirname "$0")/.."
# Build `snek` and read `--miri-budget` in one gated step: `quest gate` does not set `QUEST_WORKERS` or clamp its cgroup to
# `--cpus`/`--memory`, so probing inside the gate observes the gate scope's real cgroup ceiling (not a tighter agent scope or an
# uncapped login shell). Reusing `SNEK_BIN` skips a second `cargo run` inside the Miri gate.
# shellcheck disable=SC2016 # The inner shell expands them.
budget=$(quest gate bash -euo pipefail -c '
	bin=$(rattle/snek.sh --binary test)
	printf "%s\n" "$bin"
	"$bin" test --miri-budget
')
{
	IFS= read -r snek_bin || true
	IFS=' ' read -r jobs mib extra || true
	IFS= read -r trailing || true
} <<<"$budget"
if [ -z "${snek_bin:-}" ] || [ ! -x "$snek_bin" ] || ! [[ "${jobs:-}" =~ ^[1-9][0-9]*$ ]] || ! [[ "${mib:-}" =~ ^[1-9][0-9]*$ ]] || [ -n "${extra:-}" ] || [ -n "${trailing:-}" ]; then
	echo "miri.sh: expected executable path and '<jobs> <mib>' budget, got: $budget" >&2
	exit 1
fi
# The builds keep to the same cores, and `SNEK_BIN` reuses the binary built above.
export SNEK_BIN=$snek_bin SNEK_MIRI_JOBS=$jobs SNEK_JOBS=$jobs CARGO_BUILD_JOBS=$jobs
# All crates have about 16 hours of tests where nothing passed before, and SNEK_MIRI_JOBS=1 runs them in turn.
if [ -n "$strict_provenance" ]; then
	# shellcheck disable=SC2016 # The inner shell expands them.
	exec quest gate --timeout 48h --cpus "$jobs" --memory "${mib}M" bash -euo pipefail -c '
		# This host test builds temporary crates and runs each under strict-provenance Miri.
		nix develop .#nightly --command cargo test -p mir2rs --test runs strict_provenance_on_both_pointer_widths -- --ignored --exact
		exec rattle/snek.sh test --target miri ${1+"$@"}
	' -- "$@"
fi
exec quest gate --timeout 48h --cpus "$jobs" --memory "${mib}M" rattle/snek.sh test --target miri "$@"
