#!/usr/bin/env bash
# Adds our `moq-mux` folder to the crate of that name of the moq that `rattle/moq_mux_core` ports, so that our scripts can call
# what is private to it. `snek` gets that moq into `.tmp/mux`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/mux/moq
mux=$moq/rs/moq-mux/src
if ! grep -q "mod open;" "$mux/lib.rs"; then
	# Private to a file or a folder.
	sed -i 's/^fn length_prefix(/pub(crate) fn length_prefix(/; s/^\tfn \(parameter_sets\|of_parameter_set\|delimiter\|nal_type\|is_vcl\)(/\tpub(crate) fn \1(/' "$mux/codec/annexb.rs"
	sed -i 's/^mod import;/pub(crate) mod import;/' "$mux/codec/av1/mod.rs"
	sed -i 's/^\tpub(super) fn from_micros/\tpub(crate) fn from_micros/' "$mux/catalog/timebase.rs"
	sed -Ei 's/^(mod|pub\(super\) mod) timebase;/pub(crate) mod timebase;/' "$mux/catalog/mod.rs"
	sed -Ei 's/^(pub\(super\) )?fn (timestamp_ticks|trun_duration)\(/pub(crate) fn \2(/' "$mux/container/fmp4/mod.rs"
	sed -i 's/^\tfn parse(/\tpub(crate) fn parse(/' "$mux/container/fmp4/edit.rs"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/mux/moq-mux/api.rs"]
		mod api;
		#[path = "../../../../../../rattle/moq_mux_core/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open;
	RUST
fi
