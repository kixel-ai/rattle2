# [S] Declare foreign images and axioms in snek.toml so snek status stays accurate

## Goal

`snek status` reports a proven program with foreign code (such as `rattle/native_ffi`) as `conditional` (naming its declared axioms, never unconditional `proven`) instead of `stale`, by reading its foreign image, axiom file, and stack from `snek.toml`.

## Plan

- Extend `snek.toml` with optional foreign-proof metadata (`image`, `axioms`, and foreign stack) so `snek prove` and `snek status` plan the exact same cache key.
- Preserve `snek/src/ledger.rs`'s distinction between unconditional `proven` and `conditional` (dependent on foreign axioms): a matching foreign-code cache entry reports `conditional` with its axiom list, and any missing image, changed axiom file, or changed foreign source reports `stale`.
- Verify with `just native-ffi` followed by `snek status`, plus a negative unit test changing an axiom file and confirming `snek status` reports `stale`.

## Closes

- [snek status says stale for a proven program with foreign code](https://github.com/kixel-ai/rattle2/issues/111)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
