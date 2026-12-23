set shell := ["bash", "-euo", "pipefail", "-c"]

# List the available development commands.
default:
    @just --list

# Run every gate test in quest.toml, each skipped when a pass for the same files is cached.
ci *args:
    quest test --tier gate --all {{ args }}

# Apply formatters without changing program behavior.
fix:
    quest fmt

# Download the pinned Rattle to ~/.cache/rattle2, or reuse it. `just ci` never needs it.
toolchain:
    rattle/toolchain.sh

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
bootstrap:
    quest gate --timeout 12h rattle/toolchain.sh --build

# Prove rattle/spike and rattle/boundary with the pinned Rattle, and rewrite their MIR, the interpreter's answers and our Rust.
mir: toolchain
    quest gate rattle/mir.sh

# Write only our Rust again, from the MIR we have.
mir2rs:
    cargo run -q -p mir2rs -- generated/*/mir2rs.toml

# Translate Rattle's own first programs, and compare what they print with its answers.
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Look for undefined behavior and leaks in the generated crates with Miri, which needs a nightly Rust.
miri *args:
    nix develop .#nightly --command quest gate mir2rs/tests/miri.sh {{ args }}
