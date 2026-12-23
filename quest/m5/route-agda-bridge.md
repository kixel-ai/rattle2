# [S] Mechanically bridge rattle/kixel_relay's routing rule to moq's Agda route-algebra proof

## Goal

Eliminate manual translation drift between `rattle/kixel_relay`'s Rattle routing rule and `moq`'s Agda `route-algebra` convergence proof by building a mechanical cross-check (and shared canonical rule/vector check) that fails whenever Rattle's route transition diverges from Agda's specification.

## Plan

- Inspect `moq`'s Agda `route-algebra` specification alongside `rattle/kixel_relay`'s Rattle transition functions and document every correspondence and assumption explicitly (separating what AnTT proves about Rattle MIR, what Agda proves about the abstract algebra, and what is mechanically checked across the gap).
- Add a deterministic executable bridge (generating or extracting canonical transition vectors / checking the extracted Agda rule against Rattle's interpreter and `mir2rs` output on exhaustive small topologies and randomized route-change sequences) wired into a reproducible check script.
- Plant a subtle route-preference/loop-handling discrepancy between the Rattle rule and the Agda spec and confirm the bridge catches it immediately.

## Required

- [Port and prove Stage 3 kixel-net-route in native Rattle](/quest/m3/kixel-net-route.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
