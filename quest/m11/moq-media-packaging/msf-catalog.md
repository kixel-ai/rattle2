# [S] Port and prove moq-msf's catalog rules

## Goal

Which MSF catalogs are valid, and what they mean for `moq`'s tracks, is decided by proven code, so Rust and JavaScript accept the same ones.

## Plan

- Port what `moq-msf` and `moq-mux`'s `catalog/msf` decide about names, packaging, timescales and defaults to one small crate. Reading and writing JSON stays in Rust and passes plain values.
- Prove that it never panics and ends on any values, that what it writes it accepts again with the same meaning, and that a name is resolved to one track.
- Compare with `moq-msf` and `js/msf` on the shared fixture `catalog-names.json`, the fuzz seeds and random catalogs. List where the two differ.
- Plant a default that is lost and a name that is resolved twice.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
