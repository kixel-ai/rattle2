# [S] Print #[total] in interface.txt

## Goal

`interface.txt` says which public functions Rattle proved to end, so that a binding can rely on it. It is the only step of this milestone that needs Rattle.

## Plan

- [`mirtext`](/rattle/mirtext/src/interface.rt) prints a function's clauses today, but no attribute, so neither `#[total]` nor `#![total]` reaches us. Print one line, `total`, in each `public_fn` that has either, methods included.
- A function with only `total_if` ends under a condition, so it doesn't get the line. Neither does one marked `#[partial]` in a crate with `#![total]`.
- Take it from what the compiler checked if its file has it, and otherwise from the source's attributes. A name that a macro made is refused, as today.
- [`interface.rs`](/mir2rs/src/interface.rs) reads the line, and still refuses one that it doesn't know. `mir2rs` writes the same Rust as before, byte for byte.
- Rewrite each `interface.txt`. The MIR stays the same.
- Test it on [`boundary`](/rattle/boundary) with a function of each kind: total by itself, by its crate, only under a condition, and `#[partial]`. Plant a `mirtext` that also prints the line for `total_if`, and see a test fail.
- [Names and doc comments](/quest/m9/mir2rs-ffi-browser-parity.md) change the same file format. Whichever lands second merges the other.

## Related

- [Auth and media cores in every language](/quest/m9/mir2rs-ffi-browser-parity.md) - adds parameter names and doc comments to `interface.txt`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64 - `fedora` and `desktop` do, so leave `azure-x64` free
