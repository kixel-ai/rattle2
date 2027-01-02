# TOML in native Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| The `snek_toml` library is memory safe, cannot panic, terminates (`#![total]`), and makes no system calls. Allocation can abort on exhaustion. | **Proven** by Rattle for 64-bit MIR with [the crate-wide totality and panic ban](src/lib.rt) and [the effect limit](specs/Allows.antt). [The regression proof](proofs/Guarantee.antt) locks the allowance list, the parse entry points' panic ban, and totality on `Document::parse`, `Document::parse_with_limits`, `DocumentMut::parse`, `DocumentMut::parse_with_limits`, and `DocumentMut::render`. |
| Pre-`opt` LLVM IR matches Rattle MIR for `linux-x64` and `wasm32` | **Validated** by SMT (`mir2llvm-tv`) in [coverage.toml](../../mir2llvm-tv/coverage.toml) |
| TOML values, invalid-input refusals, explicit byte & nesting-depth `Limits`, accurate array/inline-table spans, strict field extraction and format-preserving version edits | **Tested** by [comparing generated Rust with toml and toml_edit](../../generated/snek_toml/tests/differential.rs) and in [Rattle's own binary tests](src/test.rt) |
<!-- /proven -->

[Document](src/document.rt) parses TOML 1.0 into a flat collection of values. Tables map decoded keys to indices. Arrays and arrays of tables keep indices in source order. Local and offset date-times retain their validated spelling. Nested containers use a [heap stack](src/parse.rt). Declared, implied, dotted and inline tables have distinct extension rules. `Document::parse` and `DocumentMut::parse` apply default `Limits` (`16 MiB` input, `128` container nesting depth) and fail closed with `Error::Size` or `Error::Depth`; callers can pass custom `Limits { bytes, depth }` via `Document::parse_with_limits` and `DocumentMut::parse_with_limits`. `Document::span` returns each parsed value's `[start, end)` byte span in the source (scalars, arrays, and inline tables), and returns `Error::Span` for non-contiguous containers (root, header tables, dotted-key parents, and arrays of tables).

For a typed record, call `table.only` with all accepted fields, then `table.require` for required indices or `table.get` for optional ones. Pass each index to `document.string`, `boolean`, `integer`, `array`, `table` or `value`. Check each nested table separately. Unknown and missing fields carry the offending name.

[DocumentMut](src/edit.rt) indexes a string by its decoded path or value index. `set_string` and `replace` reject missing keys and non-string values. They update the parsed value and schedule a basic string literal at the original byte span. `render` copies the intervening source unchanged, including comments, whitespace, original ordering and line endings. Repeated edits of one value keep the last. Paths take one component per key, including keys that contain a dot.

The [test driver](src/main.rt) emits a typed snapshot of the whole tree. The Rust tests compare it with every tracked or unignored Cargo and snek manifest in the working tree. They check TOML 1.0 refusals separately for constructs the newer Rust parser accepts. [Recorded interpreter cases](mir/cases.txt) exercise parsing, extraction, limits, spans, and editing. Existing Rust consumers are unchanged.
