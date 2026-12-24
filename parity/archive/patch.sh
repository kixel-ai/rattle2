#!/usr/bin/env bash
# Adds our tests to the crate `moq-archive` of the moq that `rattle/moq_archive` and `rattle/moq_archive_objects`
# port, since what they call is private to it. `snek` gets that moq into `.tmp/archive`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/archive/moq
crate=$moq/rs/moq-archive
if ! grep -q "mod parity_written;" "$crate/src/lib.rs"; then
	git -C "$moq" checkout -q -- rs/moq-archive
	add() {
		printf '\n#[cfg(test)]\n#[path = "%s"]\nmod %s;\n' "$PWD/parity/archive/$2.rs" "$3" >>"$crate/src/$1"
	}
	add lib.rs scripts parity
	add lib.rs written parity_written
	add consumer/index.rs index parity
	add consumer/index.rs tracks parity_tracks
	add producer/model.rs writes parity
	add producer/track.rs retained parity_retained
	sed -i "s|^\[dev-dependencies\]\$|&\ntranslated = { package = \"moq_archive\", path = \"$PWD/generated/moq_archive\" }|" "$crate/Cargo.toml"
fi
