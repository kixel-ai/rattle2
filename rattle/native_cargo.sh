#!/usr/bin/env bash
# native_cargo.sh FOLDER COMMAND...
#
# Runs a command, such as Cargo, on the workspace in this folder of native/, where it links code that Rattle wrote. That is
# code we don't trust, even before it runs, so all of it stays in the sandbox, which has no network and none of our folders
# but these. Cargo gets copies of the crates that it needs. What it builds goes to .tmp/native/FOLDER/target.
set -euo pipefail

cd "$(dirname "$0")/.."
folder=native/$1 out=.tmp/native/$1
shift
mkdir -p "$out/target" "$folder/target" .tmp/proofs
cargo vendor --locked --quiet --manifest-path "$folder/Cargo.toml" "$out/vendor" >/dev/null
sources=()
for it in Cargo.toml Cargo.lock rust-toolchain.toml native .tmp/proofs "$out/vendor"; do sources+=(--ro-bind "$PWD/$it" "$PWD/$it"); done
# shellcheck disable=SC2016 # The inner Bash expands them.
exec rattle/sandbox.sh --offline --read-proofs "${sources[@]}" --bind "$PWD/$out/target" "$PWD/$folder/target" \
	bash -euc '
		export PATH=$1 LIBURING_INCLUDE=$2 LIBURING_LIB=$3 CARGO_HOME=/tmp/cargo CARGO_NET_OFFLINE=true
		mkdir "$CARGO_HOME"
		printf "[source.crates-io]\nreplace-with = \"copies\"\n[source.copies]\ndirectory = \"%s\"\n" \
			"$4" >"$CARGO_HOME/config.toml"
		cd "$5"
		exec "${@:6}"
	' bash "$PATH" "${LIBURING_INCLUDE:-}" "${LIBURING_LIB:-}" "$PWD/$out/vendor" "$PWD/$folder" "$@"
