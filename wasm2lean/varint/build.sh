#!/usr/bin/env bash
# build.sh CHECKOUT TARGET
#
# Compiles generated/varint of a checkout to TARGET/varint.wasm. Panics name their source, and Cargo names a folder by
# where the workspace is, so both folders get a fixed place. Then any checkout gives the same bytes.
set -euo pipefail

mkdir -p "$2"
# Without the build cache, which names folders in its own way.
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
PATH=$(tr : '\n' <<<"$PATH" | grep -v /mbx/ | paste -sd:)
bwrap --dev-bind / / --tmpfs /tmp --bind "$1" /tmp/rattle2 --bind "$2" /tmp/target --chdir /tmp/rattle2 \
	--setenv CARGO_TARGET_DIR /tmp/target --setenv TMPDIR /tmp \
	cargo build -q --release --locked --target wasm32-unknown-unknown --manifest-path wasm2lean/varint/module/Cargo.toml
cp "$2/wasm32-unknown-unknown/release/module.wasm" "$2/varint.wasm"
