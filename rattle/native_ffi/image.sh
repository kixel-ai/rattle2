#!/usr/bin/env bash
# image.sh FILE
#
# Links all the foreign code of `native_ffi` with what Rattle wrote to .tmp/proofs/native_ffi.foreign, and writes it to this
# file. `snek` runs it, by this folder's `snek.toml`.
set -euo pipefail

cd "$(dirname "$0")/../.."
rattle/native_cargo.sh image cargo build --release
cp .tmp/native/image/target/release/native-image "$1"
