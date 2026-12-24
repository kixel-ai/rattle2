#!/usr/bin/env bash
# Has the `moq-mux` of the moq that `rattle/av1_sequence` is compared with tell us what is private to it. `snek` gets that moq into
# `.tmp/av1`.
set -euo pipefail

cd "$(dirname "$0")/../.."
mux=.tmp/av1/moq/rs/moq-mux/src
if ! grep -q "mod sequence;" "$mux/lib.rs"; then
	sed -i 's/^mod import;/pub(crate) mod import;/' "$mux/codec/av1/mod.rs"
	sed -Ei 's/^fn (parse_sequence_header|frame_size_bits)\(/pub(crate) fn \1(/' "$mux/codec/av1/import.rs"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/av1/api.rs"]
		#[allow(missing_docs)]
		pub mod sequence;
	RUST
fi
