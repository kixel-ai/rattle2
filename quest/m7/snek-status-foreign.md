# [S] Declare foreign images and axioms in snek.toml so snek status stays accurate

## Goal

`snek status` reports a proven program with foreign code (such as `rattle/native_ffi`) as `proven` (with its axioms noted) instead of `stale`, by reading its foreign image, axiom file, and stack from `snek.toml`.

## Plan

- Extend `snek.toml` (introduced by [snek.toml](/quest/m7/snek-manifest.md)) with optional foreign-proof metadata (`image`, `axioms`, and foreign stack) so both `snek prove` and `snek status` plan the exact same cache key.
- Keep `snek status` conservative: any missing image, changed axiom file, or changed foreign source still marks the program `stale`.
- Verify with `just native-ffi` followed by `snek status`, plus a negative unit test changing an axiom file and confirming `snek status` reports `stale`.

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - introduces `snek.toml` manifests

## Closes

- [snek status says stale for a proven program with foreign code](https://github.com/kixel-ai/rattle2/issues/111)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
