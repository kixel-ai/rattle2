#!/usr/bin/env bash
# emit.sh [CRATE]...
#
# Has `mir2rs` write the Rust of these crates, or of each that has an `[rs]`, to .tmp/generated, several at once. It names each that
# is refused.
set -euo pipefail

cd "$(dirname "$0")/.."
crates=("$@")
if [ $# = 0 ]; then
	found=$(git ls-files -co --exclude-standard -- 'rattle/**/snek.toml' | xargs grep -l '^\[rs\]')
	mapfile -t crates < <(sed 's,^rattle/,,; s,/snek\.toml$,,' <<<"$found")
fi
# As `just test` builds it, with an optimized `mir2rs`.
cargo build -q -p snek
snek=${CARGO_TARGET_DIR:-target}/debug/snek
"$snek" rs emit "${crates[@]}"
