# What `mir2llvm` makes of MIR.

# Compare the objects that LLVM makes of `mir2llvm`'s text with the answers of Rattle's interpreter. The arguments pick parts and crates, as with `just llvm gate spike`. `just ci` does the part `gate`.
[group('test')]
llvm *args:
    cargo build -p mir2llvm --example check
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" {{ args }}

# Check that what `mir2llvm` writes means what its MIR does, for all crates of mir2llvm-tv/coverage.toml or these, as with `just tv rattle/varint`.
[group('test')]
tv *crates:
    cargo build -p mir2llvm-tv
    nix develop .#tv --command quest gate "${CARGO_TARGET_DIR:-target}/debug/mir2llvm-tv" {{ crates }}

# Test `mir2llvm-tv` itself, or only its tests with this name.
[group('test')]
[positional-arguments]
tv-unit *args:
    cargo test -p mir2llvm-tv --no-run
    nix develop .#tv --command quest gate cargo test -p mir2llvm-tv "$@"

# Make a shared and a static library that C calls of these crates, which have a `[c]` in their snek.toml, from their MIR and with no Rust. It goes to .tmp/c, and `just fetch` gets the MIR. `--target windows-x64` makes it for another system than this host's, and `--target all` for each.
[group('ffi')]
c +arguments:
    cargo build -p snek
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/snek" c {{ arguments }}

# Run C programs with what `mir2llvm` writes for each target that this host runs, and only make those for the others. Names pick targets, and `windows-x64@HOST:/d/src` runs that one's over SSH, in a folder of its own below that one which it deletes again.
[group('test')]
platforms *targets:
    cargo build -p mir2llvm --example check
    nix develop .#platforms --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms {{ targets }}

# Run Android's programs on a system whose pages have 16 KiB, in the SDK's emulator. The first time gets some GB of that SDK, whose licence you accept with this.
[group('test')]
android:
    cargo build -p mir2llvm --example check
    nix develop .#android --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" platforms android-{{ if arch() == "aarch64" { "arm64" } else { "x64" } }}@emulator

# Compare `mir2llvm` with `mir2rs` through `rustc`, and with Rattle's own compiler where that runs: `run` for the code, `compile` for the time to make it.
[group('bench')]
llvm-bench part *args:
    cargo build --release -p mir2llvm --example emit
    nix develop .#llvm --command quest gate python3 mir2llvm/bench/bench.py {{ part }} {{ args }}
