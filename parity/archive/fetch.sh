#!/usr/bin/env bash
# Fetches the moq that `rattle/moq_archive` ports into `.tmp`, and adds our tests to its crate `moq-archive`, since what they call
# is private to it.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=08e77e1a5f8dee13f6a28269257566b5fcecfb88
moq=.tmp/archive/moq
if [ "$(git -C "$moq" rev-parse HEAD 2>/dev/null)" != "$commit" ] || [ ! -e "$moq/.git" ]; then
	rm -rf "$moq"
	git init -q "$moq"
	git -C "$moq" fetch -q --depth 1 https://github.com/moq-dev/moq "$commit"
	git -C "$moq" checkout -q FETCH_HEAD
fi
crate=$moq/rs/moq-archive
if ! grep -q "mod parity;" "$crate/src/lib.rs"; then
	add() {
		printf '\n#[cfg(test)]\n#[path = "%s"]\nmod parity;\n' "$PWD/parity/archive/$2.rs" >>"$crate/src/$1"
	}
	add lib.rs scripts
	add consumer/index.rs index
	add producer/model.rs writes
	sed -i "s|^\[dev-dependencies\]\$|&\ntranslated = { package = \"moq_archive\", path = \"$PWD/generated/moq_archive\" }|" "$crate/Cargo.toml"
fi
