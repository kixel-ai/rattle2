#!/usr/bin/env bash
# Fetches the moq that `rattle/av1_sequence` ports into `.tmp`, and has its `moq-mux` tell us what is private to it. `just mux` has
# the same copy, and changes other files of it.
set -euo pipefail

cd "$(dirname "$0")/../.."
parity/mux/fetch.sh
mux=.tmp/mux/moq/rs/moq-mux/src
if ! grep -q "mod sequence;" "$mux/lib.rs"; then
	sed -Ei 's/^fn (parse_sequence_header|frame_size_bits)\(/pub(crate) fn \1(/' "$mux/codec/av1/import.rs"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/av1/api.rs"]
		#[allow(missing_docs)]
		pub mod sequence;
	RUST
fi
