# [L] Keep what Rattle gives in types of its own, in every binding

## Goal

In C, C++, Python and Go, a string, a list, a record or bytes that a call returns stays Rattle's until the caller converts it. It goes into the next call without a copy, and every copy and allocation at the boundary is a call that the caller writes.

## Plan

- **One type for each of Rattle's, in both directions.** What one function returns is what another takes. One that takes a `String` moves ours, and one that takes a `&str` borrows it. So no signature has a `str`, a `list`, a `std::string`, a `std::vector` or a Go `string`.
- **Conversions are calls:** one makes ours of the language's own value, and one the other way. No function takes both. Numbers, `bool` and an enum without data are the language's own where they have the same values.
- **Records and enums with data** too: a field is read from where it lies, and lends what isn't a number.
- **C first.** Its functions take a view of a string or a list, and copy it where Rattle wants to own it. Let them take ours instead. C++ and Go stand on them, and Python calls the crate itself.
- `==` and a hash compare without a conversion, where Rattle's type derives them.
- The documentation of each function says what it copies and allocates, if anything.
- **Test** that a string, a list, a message and bytes go from one call into another with no copy, by counting copies and allocations in each language. Plant a silent copy, a value that is used after it moved, and one that is freed twice, and see each caught.
- Measure the calls of the README again, and reading a `GROUP` that is then written.
- Looks don't count: no operator, overload or helper that only saves a caller some words.

Decided 2026-12-24: ✅ one change for all four languages, from the C functions up (rejected: one in each language's PR, as Go and C++ need C's first).

## Closes

- [Give ids and other opaque Copy types the == that Rattle's derive](https://github.com/kixel-ai/rattle2/issues/224)

## Required

- [Fewer shapes in snek ffi](/quest/m13/ffi-fewer-shapes.md) - leaves less to change

## Related

- [Go](https://github.com/kixel-ai/rattle2/pull/210) - has loans of bytes, text, lists and messages already, to start from

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
