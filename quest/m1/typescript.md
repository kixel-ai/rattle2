# [L] Translate Rattle to readable TypeScript

## Goal

The `route` example, with its conditional drop, becomes TypeScript that uses real types and names, and logs the same drops as Rattle's interpreter.

## Plan

- Start from Rattle's typed body (`compiler/body`), one stage before MIR. MIR's pointers don't say what they point to, so its TypeScript could only read and write one big byte array.
- Print the typed body with a small patch to the pinned compiler, kept in this repository. Rebuilding from an existing compiler takes about 45 minutes.
- The gain is proven logic, not speed: JavaScript keeps its own bounds checks. Rattle's proof covers MIR, so say plainly that this path branches off before it.

## Required

- [Spike](/quest/m0/spike.md) - the toolchain
