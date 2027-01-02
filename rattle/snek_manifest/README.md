# Native snek manifests

<!-- proven -->
| Claim | How we know |
|---|---|
| The `snek_manifest` library is memory safe, cannot panic and makes no system calls. Allocation can abort on exhaustion. | **Proven** by Rattle for 64-bit MIR with the [panic ban](src/lib.rt) and [allocation-only effects](specs/Allows.antt). [Guarantee](proofs/Guarantee.antt) locks the allowance list and the parser’s panic ban. |
| Schema and validation behavior, dependency order and settings digests | **Tested** against [Rust](../../generated/snek_manifest/tests/differential.rs) and [recorded interpreter answers](mir/cases.txt). |
<!-- /proven -->

[Root and Entry](src/schema.rt) decode repository and crate files from [snek_toml](../snek_toml/). Each field declares its wire spelling and default. Missing required fields, unknown fields and bad values return an error kind and name. Use `parse` while walking ancestors to distinguish a repository from a crate. Only `Root::historical` accepts the old directory keys. A Cargo-only root can omit the Rattle pin.

The caller supplies file names to [discover_tree](src/discovery.rt) and parsed entries to [Manifest::new](src/graph.rt). Building the graph requires a Rattle pin and checks cross-field and cross-crate rules. Program-only edges apply at the root of a program walk. External pins remain leaves for declared inputs even when `resolve` supplies their transitive dependencies.

Pass any bundled entries required by fetched crates to `resolve`. It registers them before walking the graph. Use `is_brought` to distinguish them from the repository's own crates. The caller supplies this metadata and TOML cannot set it.

Pass selected program folders to `resolve` for a partial checkout. Only their closures need to be available. The graph drops other crates and removes program-only dependencies from libraries. An unused root pin can stay unfetched. A reachable pin with no supplied crate is an error. Use `model_only` and `is_model_only` to check the classification of local and resolved external crates.

[Settings](src/settings.rt) hashes the commit, supplied standard library digest, declared closures, pins, stand-ins and translation inputs with length-prefixed SHA-256.

The test program snapshots typed results, including defaults. The corpus test reads every tracked or unignored `snek.toml`, including the benchmark manifests. It passes the same fixed standard library digest to both settings functions. The [negative cases](../../generated/snek_manifest/tests/differential/invalid.rs) compare refusal identities separately from rendered diagnostics. The Rust toolchain still reads manifests itself.
