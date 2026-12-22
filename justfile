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

# Build the pinned Rattle compiler in ~/.cache/rattle2, or reuse it. Takes hours and 32 GiB; `just ci` never needs it.
toolchain:
    quest gate --timeout 12h rattle/toolchain.sh

# Prove rattle/spike with the pinned Rattle, and rewrite its MIR, the interpreter's answers and our C.
mir: toolchain
    quest gate rattle/mir.sh
