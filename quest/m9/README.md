# Security, other languages, and upkeep of what is proven

## Goal

Turn what is already proven into something other languages can use, pay back what the first ports left open, and prove the end-to-end encryption core if MoQ still wants it.

## Plan

- Export the proven authorization and media cores to Rust, TypeScript, Python and C from one package, with real names and documentation, and compare them with `moq/js` in Node and in a browser.
- Give the H.265, AV1 and archive ports the parts that a caller needs to replace the original.
- Make our vector kernels at least as fast as the hand-written ones, or say why not.
- Keep our copies in step with `moq`.
