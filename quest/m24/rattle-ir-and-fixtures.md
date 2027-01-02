# [M] Port rattle-ir and fixtures to proven native Rattle

## Goal

Finish the authenticated package handoff for [native MIR](/rattle/rattle_ir/README.md) and [fixture builders](/rattle/rattle_fixtures/README.md). Keep Rust `rattle-ir` in place until the Wave 5 cutover. The schema 4 reader checks syntax, hashes and sibling integrity but cannot establish proof standing.

## Plan

1. Adopt the exact package, bare-program and hosted formats from [the authenticated handoff](https://github.com/kixel-ai/snek/pull/988) when it lands. Preserve `ProvedMir`, `ConditionalMir` with its axioms, and `UnprovedMir`. Reject missing, unknown and unproved provenance on proved paths. Do not infer provenance from a digest or let a synthetic fixture acquire proof standing.
2. Reconcile the Rust reader and interface at that pin, preserving [equality and private ownership](https://github.com/kixel-ai/snek/pull/982). Adopt [width checks](https://github.com/kixel-ai/snek/pull/923) if landed. Keep one schema version in sync with the producer. Update builders, joining, unwind checks and the [shared observer](/rattle/rattle_fixtures/src/snapshot.rt) together.
3. Add the well-formed unproved refusal and conditional-axiom controls alongside the corrupt frame, schema and sibling tests. Re-run [all committed packages and MIR fixtures](/generated/rattle_fixtures/tests/differential.rs), native tests and the [compiler benchmark](/rattle/rattle_ir/README.md#compiler-package-benchmark) against the new pin.
4. Regenerate with `just mir --upload rattle_ir rattle_fixtures`, check `rattle/snek.sh list --stale`, then run `just fix`, `just docs` and `nix develop --command quest gate just ci`. Keep 64-bit MIR proofs separate from differential testing and SMT validation.

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - defines `MirFile` provenance (`ProvedMir`/`ConditionalMir`/`UnprovedMir`) in `rattle-ir/src/pkg.rs` and `rattle verdict --mir` inherited by Waves 2–4
- [Prove termination (#![total]), add TOML limits/spans, and tighten JSON escapes in snek_json and snek_toml](/quest/m24/harden-snek-json-and-toml.md) - hardens `rattle/snek_json` (`#![total]`, compact escapes, native throughput baseline) before Wave 2 builds on it

## Related

- [Port rattle-lower to proven native Rattle](/quest/m24/rattle-lower.md) consumes the shared API.

## Hosts

- linux
- x86_64
- aarch64
