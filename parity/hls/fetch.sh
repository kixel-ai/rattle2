#!/usr/bin/env bash
# Fetches the moq that `rattle/hls_export` ports into `.tmp`, and adds our `moq-hls` folder to its crate of that name, so that
# our scripts can move what is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.hls-export)
moq=.tmp/hls/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
hls=$moq/rs/moq-hls/src
if ! grep -q "mod open;" "$hls/lib.rs"; then
	# A child sees what is private to its parent, so nothing of moq's own changes.
	for it in rendition segments; do
		cat >>"$hls/export/$it.rs" <<-RUST

			#[path = "../../../../../../../parity/hls/moq-hls/$it.rs"]
			pub(crate) mod open;
		RUST
	done
	cat >>"$hls/export/mod.rs" <<-'RUST'

		#[path = "../../../../../../../parity/hls/moq-hls/api.rs"]
		pub(crate) mod api;
	RUST
	cat >>"$hls/lib.rs" <<-'RUST'

		use export::api;
		#[path = "../../../../../../rattle/hls_export/src/cases.rt"]
		#[allow(missing_docs)]
		pub mod open;
	RUST
fi
