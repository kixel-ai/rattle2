#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_mux_core` ports into `.tmp`, and adds our `moq-mux` folder to its crate of that name, so that
# our scripts can call what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=2e5af74809cea837435169bdcf2351b4b88d3d07
moq=.tmp/mux/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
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
