#!/usr/bin/env bash
# Has rust2 write the Python binding, builds it, and compares `sum` in Python with the interpreter's answers.
set -euo pipefail

cd "$(dirname "$0")"
# On the checkout's own disk, since all agents share /tmp.
mkdir -p ../.tmp
out=$(mktemp -d -p "$(realpath ../.tmp)")
trap 'rm -rf "$out"' EXIT

rust2-ffi --out "$out/ffi"
cargo build --release --features python --manifest-path "$out/ffi/Cargo.toml" --target-dir "$out/target"
cp "$out/target/release/librattle2_spike.so" "$out/ffi/python/"
PYTHONPATH=$out/ffi/python python3 test.py ../rattle/spike/mir/cases.txt ../rattle/spike/mir/sum.txt
