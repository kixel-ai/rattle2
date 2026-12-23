# [S] Mechanically bridge rattle/kixel_relay's routing rule to moq's Agda route-algebra proof

## Goal

Eliminate manual translation drift between `rattle/kixel_relay`'s Rattle routing rule and `moq`'s Agda `route-algebra` convergence proof by translating the Agda rule itself and proving the port's rule equal to it on every input, beyond the 649 recorded cases that `kixel-net-route` already checks.

## Plan

- Start from what `kixel-net-route` lands: `just route-algebra` writes the cases of `Vectors.agda` and `ClaimVectors.agda` as proofs that `just prove` checks, but our rule was still copied by hand. Don't build a second vector generator.
- Document every remaining correspondence and assumption explicitly (separating what AnTT proves about Rattle MIR, what Agda proves about the abstract algebra, and what is mechanically checked across the gap).
- Write AnTT definitions from `Route.agda` and `Claim.agda` by script, refusing any syntax it doesn't know, and prove that `rattle/kixel_route`'s rule equals them. If a definition can't be translated or the equality proven, compare the two exhaustively on small topologies instead, and say which part is only tested.
- Decided 2026-12-22 (afk, /quest-afk): narrowed to this, since `kixel-net-route` came to include the vector check that this quest planned.
- Plant a subtle route-preference/loop-handling discrepancy between the Rattle rule and the Agda spec outside the 649 cases, and confirm the bridge catches it.

## Related

- [Prove the route layer's other prefix lookups, and each step of its router](/quest/m3/kixel-net-route.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
