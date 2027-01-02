# Tests and lints. `just ci` runs all that has to pass.

# Test the Rust of all crates, or of these, on each target that this host runs or on those of `--target`, such as `just test slab --target asan,wasm32`. What passed before is skipped.
[group('test')]
[positional-arguments]
test *args:
    if [ "$(uname -s)" = Darwin ]; then nix develop .#llvm --command quest gate rattle/snek.sh test "$@"; else quest gate rattle/snek.sh test "$@"; fi

# Test the Rust of all crates, or of these, only on this host and in debug. `just test` has the other targets.
[group('test')]
test-fast *crates:
    quest gate rattle/snek.sh test --target debug {{ crates }}

# Look for undefined behavior and leaks with Miri in each crate that didn't pass before, or in the tests with these names or of a crate, as with `-E 'package(slab)'`.
[group('test')]
[positional-arguments]
miri *args:
    # This host test builds temporary crates and runs each under strict-provenance Miri.
    if [ "$#" -eq 0 ]; then nix develop .#nightly --command quest gate cargo test -p mir2rs --test runs strict_provenance_on_both_pointer_widths -- --ignored --exact; fi
    just/miri.sh {{ if args == "" { "" } else { "-- nextest run --no-fail-fast --workspace --exclude mir2llvm --exclude mir2llvm-tv --exclude parity --exclude rattle-fixtures --exclude rattle-ir --exclude rattle-native --exclude snek --exclude snek-ffi --tests --target x86_64-unknown-linux-gnu" } }} "$@"

# Lint these packages, or those with a file that isn't as on origin/main, but not those that use one. That is the whole workspace if what all share changed.
[group('test')]
clippy *packages:
    @packages=$(just/changed.sh packages {{ packages }}); if [ -n "$packages" ]; then quest gate cargo clippy $packages --all-targets -- -D warnings; else echo "no package changed"; fi

# Check that `mir2rs` takes these crates, or each that has an `[rs]`. Their Rust goes to .tmp/generated.
[group('test')]
emit *crates:
    quest gate just/emit.sh {{ crates }}

# Check that `just fix` would leave these files and folders as they are, or all that aren't as on origin/main.
[group('test')]
[positional-arguments]
fmt-check *files:
    just/format.sh "$@"

# Test `snek` with Rattle, on crates that hold and crates that don't.
[group('test')]
test-prove: toolchain
    quest gate rattle/test.sh

# Test the default runner with `just test-external` and, on Linux, `just test-prove`.
[group('test')]
test-runner: toolchain fetch
    quest gate rattle/test_runner.sh rattle/test_runner_regressions.sh {{ if os() == "linux" { "rattle/test.sh" } else { "" } }} rattle/test_external.sh

# Test `snek fmt` with the formatters of the pinned bundle.
[group('test')]
test-fmt:
    quest gate rattle/snek.sh toolchain --unsafe-rust-runner
    quest gate cargo test -p snek --test fmt -- --ignored

# Test an executable of `snek` in a repository with none of our scripts, as others use it: this checkout's, or `nix build .#snek`'s.
[group('test')]
test-standalone snek="":
    {{ if snek == "" { "cargo build -q -p snek" } else { "" } }}
    quest gate snek/tests/standalone.sh {{ if snek == "" { '"${CARGO_TARGET_DIR:-target}/debug/snek"' } else { quote(snek) } }}

# Test `snek` with Rattle on a crate that uses those of other repositories, which stand on this host.
[group('test')]
test-external: toolchain
    quest gate rattle/test_external.sh

# Test `just migrate` on small crates of Rust, and rattle/thiserror.
[group('test')]
test-migrate: toolchain
    quest gate rattle/test_migrate.sh

# Translate Rattle's own first programs, and compare what they print with its answers.
[group('test')]
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Run Rattle's own tests and random programs through mir2rs, or those with these names, and compare what they do with its interpreter.
[group('test')]
mir2rs-corpus *names: toolchain
    quest gate rattle/corpus.py {{ names }}

# Do the same with programs that others wrote, which rattle/corpus/third_party.tsv pins. It gets them from GitHub.
[group('test')]
mir2rs-third-party *names: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus.py --third-party {{ names }}

# Prove those programs, all that they use and rattle/corpus/bench with the pinned Rattle, allowing no axiom.
[group('test')]
third-party-prove: toolchain
    rattle/corpus/fetch.sh
    quest gate rattle/corpus/third_party.sh prove $(python3 -I rattle/corpus/patch.py labels)

# Run their own tests, or those with these names, on what `just third-party-prove` made. Once all have passed, rattle/corpus/requests.py picks from what they sent.
[group('test')]
third-party-tests *names: toolchain
    nix develop .#third-party --command quest gate rattle/corpus/third_party.sh tests {{ names }}
