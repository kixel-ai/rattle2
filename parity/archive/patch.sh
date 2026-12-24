#!/usr/bin/env bash
# Adds our tests to the crate `moq-archive` of the moq that `rattle/moq_archive` ports, since what they call is private to it.
# `snek` gets that moq into `.tmp/archive`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/archive/moq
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
