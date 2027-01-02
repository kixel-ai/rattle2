# What `mir2llvm` makes of MIR.

# Compare the objects that LLVM makes of `mir2llvm`'s text with the answers of Rattle's interpreter. The arguments pick parts and crates, as with `just llvm gate spike`. `just ci` does the part `gate`.
[group('test')]
llvm *args:
    cargo build -p mir2llvm --example check
    rattle/snek.sh fetch --sources
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/examples/check" {{ args }}

# Test the web packages of `mir2llvm` for wasm32 in Node, Bun and headless Chromium against what Rattle's interpreter recorded, or only the tests with this name.
[group('test')]
[positional-arguments]
llvm-web *args:
    cargo test -p mir2llvm --test web --no-run
    nix develop .#llvm --command quest gate cargo test -p mir2llvm --test web "$@"

# Write the MIR of rattle/hosted/example and the source of its shims to mir2llvm/tests/shims again, or say with `--check` whether they are the same. It needs x86-64 Linux, where Rattle's compiler runs. No proof covers it.
[group('test')]
hosted *args:
    quest gate rattle/hosted.sh {{ args }}

# Check that what `mir2llvm` writes means what its MIR does, for all crates of mir2llvm-tv/coverage.toml or these, as with `just tv rattle/varint`. `--fast` is the quick CI set, and `--check-coverage --all-targets` the whole one: that the file has every crate with a binding, and each for every target.
[group('test')]
tv *crates:
    cargo build -p mir2llvm-tv
    rattle/snek.sh fetch --sources
    nix develop .#tv --command quest gate "${CARGO_TARGET_DIR:-target}/debug/mir2llvm-tv" {{ crates }}

# Run the optional snek CLI against [rs] packages, as in `just snek-tv spike --target linux-arm64`.
[group('test')]
[positional-arguments]
snek-tv *args:
    cargo build -p snek --features tv
    nix develop .#tv --command quest gate "${CARGO_TARGET_DIR:-target}/debug/snek" tv "$@"

# Test `mir2llvm-tv` itself, or only its tests with this name.
[group('test')]
[positional-arguments]
tv-unit *args:
    cargo test -p mir2llvm-tv --no-run
    nix develop .#tv --command quest gate cargo test -p mir2llvm-tv "$@"

# Compare all that runs MIR on random programs. `--tier1` writes MIR, on any host. `--tier2` writes Rattle on Linux, where its compiler and interpreter run too. `--seeds N` or `--minutes M` makes it longer, and `--start SEED` runs one again.
[group('test')]
[positional-arguments]
fuzz-mir *args:
    quest gate mir2llvm-fuzz/run.sh "$@"

# Make a shared and a static library that C calls of these crates, which have a `[c]` in their snek.toml, from their MIR and with no Rust. It goes to .tmp/c, and `just fetch` gets the MIR. `--target windows-x64` makes it for another system than this host's, and `--target all` for each.
[group('ffi')]
c +arguments:
    cargo build -p snek
    nix develop .#llvm --command quest gate "${CARGO_TARGET_DIR:-target}/debug/snek" c {{ arguments }}

# Run C programs on supported targets and only compile the rest. Use `ios-arm64@device` for a paired USB iPhone on a Mac, or `windows-x64@HOST:/d/src` for a temporary folder over SSH.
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
    cargo build --release -p mir2llvm --example emit --example hosted
    nix develop .#llvm --command quest gate python3 mir2llvm/bench/bench.py {{ part }} {{ args }}
