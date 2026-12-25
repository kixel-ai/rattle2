#!/usr/bin/env bash
# Adds the scripts to the crate `kuic` of the moq that `rattle/kuic_streams` ports, with `kuic`'s own streams behind them. `snek`
# gets that moq into `.tmp/kuic_streams`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/kuic_streams/moq
# Without what Rust doesn't know, and with a note of each answer for `explain`.
scripts=.tmp/kuic_streams/scripts
mkdir -p "$scripts"
for script in pair script steps wire; do
	sed '/^#\[derive(Drop)\]$/d; s/pub fn word(&mut self, word: u64) {/&\n        crate::edge::log(word);/' "rattle/kuic_streams/src/$script.rt" >"$scripts/new"
	# So that Cargo doesn't build what hasn't changed.
	if ! cmp -s "$scripts/new" "$scripts/$script.rs"; then mv "$scripts/new" "$scripts/$script.rs"; fi
done
# shellcheck source=parity/kuic_streams/streams.sh
source parity/kuic_streams/streams.sh
patched=$(sha256sum "$0" parity/kuic_streams/streams.sh)
if [ "$(cat "$moq/.git/patched" 2>/dev/null)" != "$patched" ]; then
	git -C "$moq" checkout -q -f HEAD -- rs
	kuic=$moq/rs/kuic/src
	patch_streams
	cat >>"$kuic/connection/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/kuic_streams/kuic/edge.rs"]
		#[allow(dead_code, missing_docs, clippy::all)]
		pub mod edge;
	RUST
	cat >>"$kuic/lib.rs" <<-'RUST'

		pub use connection::edge;
		#[path = "../../../../scripts/pair.rs"]
		#[allow(unused_labels, clippy::all)]
		mod pair;
		#[path = "../../../../scripts/script.rs"]
		#[allow(missing_docs)]
		pub mod script;
		#[path = "../../../../scripts/steps.rs"]
		#[allow(dead_code, unused_labels, clippy::all)]
		mod steps;
		#[path = "../../../../scripts/wire.rs"]
		#[allow(unused_labels, clippy::all)]
		mod wire;
	RUST
	echo "$patched" >"$moq/.git/patched"
fi
