set shell := ["bash", "-euo", "pipefail", "-c"]

# List the available development commands.
[group('core')]
default:
    @just --list --unsorted

# Run every gate test in quest.toml, each skipped when a pass for the same files is cached. On x86-64 Linux, ARM64 Linux or ARM64 macOS, this proves what changed.
[group('core')]
[env("MBX_LEARNED_INCREMENTAL", "false")] # So that mbx caches a crate that changes often, for all checkouts.
ci *args:
    {{ if args =~ "--no-cache" { "SNEK_NO_CACHE=1" } else { "" } }} quest test --tier gate --all {{ args }}

# Write the lists of files in quest.toml, and format all that `just ci` wants formatted, as nix/fmt.nix lists it.
[group('core')]
fix: quest-paths
    quest fmt

# Write which files each task of quest.toml reads, from what it runs and scripts/quest_paths.toml.
[group('core')]
quest-paths:
    scripts/quest_paths.py

# Each keeps the names of its recipes, as `import` adds no prefix.
# Write the generated proven catalog and documentation index.
[group('core')]
docs:
    python3 docs/catalog.py

import 'just/core.just'
import 'just/test.just'
import 'just/llvm.just'
import 'just/ffi.just'
import 'just/web.just'
import 'just/parity.just'
import 'just/bench.just'
import 'just/spikes.just'
