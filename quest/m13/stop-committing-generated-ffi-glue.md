# [M] Stop committing large generated FFI glue crates

## Goal

Stop committing large machine-generated `// Written by snek ffi` Rattle crates (`moq_wire_*`, `rattle2_moq_*`, `sessions_c` — ~105k+ lines of `.rt`/`.antt`) into git, generating them on demand into `.tmp/ffi-glue/` while preserving committed `mir/{rpkg,sources}.sha256` + `imports.axioms` attestations and keeping small golden fixtures (`boundary_*`, `slab_*`, `kept_c`, `lent_c`, `waits_py`) committed for reviewability, and mark [`snek-ffi/javascript/app/package-lock.json`](/snek-ffi/javascript/app/package-lock.json) `linguist-generated -diff` in [`.gitattributes`](/.gitattributes) so `npm ci` keeps pinned integrity hashes without bloating PR diffs while `snek-ffi/javascript/app/` remains in tree (React Native is dropped per [`VISION.md`](/VISION.md) and removed separately).

Non-goals: removing MIR proofs or axiom auditing for generated FFI crates, changing the generated C/Python/Node ABI, or retiring `rattle2_moq_*` ahead of `moq` graduation.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`, security-refined during review of `#553`):
- ✅ Stop committing large generated FFI crates (`moq_wire_{c,py,pyraw,node,node_raw}`, `rattle2_moq_{c,py,pyraw}`, `sessions_c`), generate them into `.tmp/ffi-glue/` on demand while keeping committed `mir/{rpkg,sources}.sha256` + `imports.axioms` attestations, retain small golden fixtures (`boundary_*`, `slab_*`, `kept_c`, `lent_c`, `waits_py`) checked into `rattle/` for human/LLM diff inspection, and keep `snek-ffi/javascript/app/package-lock.json` committed for `npm ci` supply-chain pinning while marking it `linguist-generated -diff` in `.gitattributes` (rejected: deleting even small golden fixtures; keeping all 140k+ lines of generated FFI crates committed in git; deleting `package-lock.json` and unpinning Metro/Babel transitive npm dependencies).

1. **On-demand materialization for large FFI glue crates**
   - Keep only the lightweight attestation files (`snek.toml`, `imports.axioms` where applicable, and `mir/{rpkg,sources}.sha256`) tracked for `moq_wire_{c,py,pyraw,node,node_raw}`, `rattle2_moq_{c,py,pyraw}`, and `sessions_c`, and delete their committed generated `src/*.rt`, `specs/*.antt`, and `proofs/*.antt` files (~105k+ lines).
   - Add an on-demand materialization helper (invoked by `snek-ffi/test.sh`, `snek-ffi/libraries.sh`, `snek-ffi/python/test.sh`, `snek-ffi/javascript/test.sh`, `ffi/test.sh`, `just mir`, and `snek prove`/`snek fetch` when a crate carries a generated-glue marker in `snek.toml` or manifest) that writes the deterministic `snek-ffi` output into `.tmp/ffi-glue/<crate>/` and verifies its source hashes against the committed `mir/sources.sha256` and `mir/rpkg.sha256`.
   - Ensure `snek prove --check` / `snek fetch` verify that freshly generated glue matches committed `sources.sha256` and `rpkg.sha256` (failing loud on drift when `snek-ffi` changes without `just mir --upload`).

2. **Preserve small golden fixtures & suppress RN lockfile diff noise without unpinning `npm ci`**
   - Keep [`snek-ffi/tests/committed.rs`](/snek-ffi/tests/committed.rs) checking exact generated source diffs on the small golden fixtures (`boundary_*`, `slab_*`, `kept_c`, `lent_c`, `waits_py`) and verifying generation/determinism (without committed `.rt`) for the large crates.
   - While `snek-ffi/javascript/app/` remains in tree (until React Native is removed per [`VISION.md`](/VISION.md)), keep [`snek-ffi/javascript/app/package-lock.json`](/snek-ffi/javascript/app/package-lock.json) committed so [`snek-ffi/javascript/app.sh:20-21`](/snek-ffi/javascript/app.sh#L20-L21) continues running pinned `npm ci`, and add `snek-ffi/javascript/app/package-lock.json linguist-generated -diff` to [`.gitattributes`](/.gitattributes).

3. **Update `quest.toml`, `docs/`, and verification**
   - Update [`quest.toml`](/quest.toml) path globs (`[tests.snek-ffi*]`, `[tests.ffi]`, `[tests.prove]`, `[tests.plans-standing]`), [`docs/snek-ffi.md`](/docs/snek-ffi.md), and [`docs/catalog.py`](/docs/catalog.py) so catalog/axiom checks continue enforcing every large generated FFI crate via its committed `imports.axioms` + `mir/rpkg.sha256`.
   - **Proven vs tested:** 64-bit Rattle MIR proofs of every FFI glue crate remain **proven** by Rattle/AnTT identically via `just mir --upload` and `snek prove --check` (checking the same generated source hashes); on-demand staging and test harness wiring are **tested** via `just ci`.

## Hosts

- linux - runs `just mir --upload` and full `just ci` verifying generated glue proofs and FFI suites
- x86_64 - proves generated glue crates with Rattle

## Related

- [Fix mir2llvm Node-API cross-target ABI, unified JS MaybeNan/f32 validation, and Go/Swift kept-borrow FFI bugs](/quest/m13/node-abi-and-js-floats.md) - touches `snek-ffi/src/rattle/node.rs`
