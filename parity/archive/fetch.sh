#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_archive` and `rattle/moq_archive_objects` port into `.tmp`, and adds our tests to its crate
# `moq-archive`, since what they call is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=$(rattle/snek.sh pins moq.archive)
moq=.tmp/archive/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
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
	sed -i "s|^\[dev-dependencies\]\$|&\ntranslated = { package = \"moq_archive\", path = \"$PWD/generated/moq_archive\" }\\ntranslated_objects = { package = \"moq_archive_objects\", path = \"$PWD/generated/moq_archive_objects\" }|" "$crate/Cargo.toml"
fi
