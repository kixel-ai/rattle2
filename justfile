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
