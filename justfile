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

# Download the pinned Rattle and its proven standard library to ~/.cache/rattle2, or reuse them. `just ci` needs neither.
toolchain:
    rattle/toolchain.sh

# Prove crates of Rattle, each a folder. The last one can be a program, whose MIR goes to .tmp/proofs/NAME.mir.
prove +folders: toolchain
    quest gate rattle/prove.sh {{ folders }}

# Turn the Rust crate FROM into the new crate TO of native Rattle, as far as that is mechanical.
migrate from to *conditions: toolchain
    quest gate rattle/migrate.sh {{ from }} {{ to }} {{ conditions }}

# Prove rattle/spike with the pinned Rattle, and rewrite its MIR, the interpreter's answers and our C.
mir: toolchain
    quest gate rattle/mir.sh rattle/spike/mir
    cargo run -q -p mir2c -- spike::sum spike::tally <rattle/spike/mir/program.mir >python/src/spike.c

# Test `just prove` on crates that hold and crates that don't.
test-prove: toolchain
    quest gate rattle/test.sh

# Prove again all that we say is proven, with Anthropic's Rattle in place of our fork, and no cache.
verify-upstream:
    quest gate rattle/verify-upstream.sh

# Compare how long Anthropic's Rattle and our fork take to prove our crates.
timings *rounds:
    RATTLE_PIN=fork rattle/toolchain.sh
    RATTLE_PIN=upstream rattle/toolchain.sh
    quest gate rattle/timings.py {{ rounds }}

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
bootstrap:
    quest gate --timeout 12h rattle/toolchain.sh --build

# The same, but starting from Anthropic's compiler, which takes minutes.
rebuild:
    quest gate --timeout 2h rattle/toolchain.sh --rebuild

# Build the bundle that `just toolchain` downloads from source, as .tmp/stdlib.tar.zst. Takes about 5 minutes.
stdlib:
    mkdir -p .tmp
    quest gate rattle/stdlib.sh .tmp/stdlib.tar.zst

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}

# Prove rattle/wait with the pinned Rattle, run its tests and its two-thread program, and check that planted bugs are refused.
wait: toolchain
    quest gate rattle/wait.sh

# Compare the ported sources with one snapshot of moq main (commit, blob ID, path).
drift:
    #!/usr/bin/env bash
    set -euo pipefail
    head=$(gh api repos/moq-dev/moq/commits/main --jq .sha)
    changed=0
    while read -r base blob path; do
        current=$(gh api "repos/moq-dev/moq/contents/$path?ref=$head" --jq .sha)
        if [[ "$current" != "$blob" ]]; then
            echo "$path changed between $base and $head" >&2
            changed=1
        fi
    done <rattle/moq.tsv
    exit "$changed"

# Check the native path contracts and theorems with the pinned Rattle.
paths: toolchain
    quest gate rattle/prove.sh rattle/paths
