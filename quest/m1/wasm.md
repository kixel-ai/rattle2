# [S] Run the proven function in a browser

## Goal

A page calls the spike's function compiled to WebAssembly, and it gives the same answers as the native build.

## Plan

- Compile the generated C with clang, instead of writing a second backend.
- Target 64-bit memory (`wasm64`), since the MIR was lowered for 64-bit pointers. Say what its bounds checks cost compared with native.

## Required

- [Spike](/quest/m0/spike.md) - the C it compiles
