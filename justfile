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

# Prove rattle/spike with the pinned Rattle, and rewrite its MIR, the interpreter's answers and our C.
mir: toolchain
    quest gate rattle/mir.sh

# Prove rattle/kongest with the pinned Rattle, and compare it with moq's. Needed after any change to what it covers.
prove: toolchain
    quest gate rattle/prove.sh

# List what changed on moq's main since we ported it, and fail if anything did. Needs the network.
drift:
    rattle/drift.sh
