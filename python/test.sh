#!/usr/bin/env bash
# Has rust2 write the Python binding, builds it, and compares `sum` in Python with the interpreter's answers.
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .tmp
# Always the same folder, which one run uses at a time and starts empty. To Cargo, the same crate elsewhere is another one.
exec 9>.tmp/python.lock
flock 9
out=$PWD/.tmp/python target=.tmp/target-python
trap 'rm -rf "$out"' EXIT
rm -rf "$out"

rust2-ffi --out "$out/ffi" --manifest-path python/Cargo.toml
cargo build --release --features python --manifest-path "$out/ffi/Cargo.toml" --target-dir "$target"
cp "$target/release/librattle2_spike.so" "$out/ffi/python/"
PYTHONPATH=$out/ffi/python python3 python/test.py rattle/spike/mir/{cases,sum}.txt
