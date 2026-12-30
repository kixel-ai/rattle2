# [S] Take a borrowed view where mir2rs would convert each element

## Goal

Close what is left of [#733](https://github.com/kixel-ai/snek/issues/733): an export with a `&T` parameter such as `kodecs-h265`'s `&Sps`, which `mir2rs` refuses since each call would convert every element of a nested `Vec`, takes the `TRef<'_>` of a value that MIR keeps instead, with nothing converted.

Non-goals: converting elements behind a `&T`, `&mut T` of such a type, and any lifetime rule of [what lasts for one call](/docs/mir2rs.md#what-lasts-for-one-call).

## Plan

- `Sps.vui.hrd.sub_layers` is a `Vec<SubLayerHrd>` whose elements hold a `Vec` each, so `is_shallow` fails in `lent` ([`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs)). `&Pps`, `&SliceHeader`, `&[CodingUnit]` and `&[Coefficient]` have shapes that are taken already.
- Where a `&T` parameter that isn't the receiver has a `T` that isn't shallow, give it the type `TRef<'_>` and pass the address that the [view](/docs/mir2rs.md#borrowed-views) has. MIR's own value is there for the whole lifetime, so a named lifetime and a result that borrows from it are fine. Make `find_views` ([`mir2rs/src/view.rs`](/mir2rs/src/view.rs)) find these types too.
- A `T` that is shallow keeps its `&T`, so no signature that is taken today changes. What a view can't have stays refused by name.
- Test a parser that keeps a value like `Sps`, lends it and takes the view back, in [`rattle/views`](/rattle/views) against the interpreter, with Miri, and each refusal in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs).

## Closes

- [mir2rs: export functions that borrow structs with a Vec, and slices of structs](https://github.com/kixel-ai/snek/issues/733) - only `&Sps` is left
