# Path boundaries

<!-- proven -->
| Claim | How we know |
|---|---|
| In [`paths`](#path-boundaries), forward iteration and auth agree on escaped separators and the aligned suffix. Reverse iteration has a safety guarantee only | **Proven** by Rattle, about its MIR |
<!-- /proven -->

The source is from [moq](https://github.com/moq-dev/moq/tree/a7571453301a395b9f9d45cf73c890f397159cdc/rs),
`kixel-net/src/path/parts.rs` and `moq-auth/src/path/strip.rs`.
The native Rattle crate omits the Rust test module, adds contracts and names
the expression for auth's trailing backslashes `odd`. It expands
`out.extend(chars.next())` to push the character if present. Rattle's
`Extend` contract says nothing about the appended items.

## What Rattle checks

Run `nix develop --command just paths` on x86-64 Linux. The build uses the
pinned sandbox. `just drift` checks the original Rust files against moq main.

- [The contracts](specs/Lib.antt) and [their proofs](proofs/Lib.antt) cover
  the native MIR. The path functions cannot panic. Both escape checks count
  the same trailing run. Auth returns exactly the aligned suffix, and each
  forward iterator step returns the first part and the correct next state.
  Reverse iteration has a safety proof only.
- [Agreement](proofs/Agreement.antt) chains that step relation into lists.
  `partition` constructs a unique list for every byte string. `agreement`
  proves both directions and the suffix rule for every path and prefix.
  `codec` proves the round trip and that the UTF-8 output satisfies
  `is_segment`'s contract. `segment_clear` proves it contains no separator.
  `#![total]` has Rattle prove that each function ends too.
- To check either escape rule, change its `% 2 == 1` to `% 2 == 0` in
  [auth](src/strip.rt) or [routing](src/lib.rt) and rerun `just paths`.
  The corresponding `strip-odd-returns` or `escaped-returns` proof fails.
  Restore it before trying the other change.

The correspondence to Rust and TypeScript is tested. No generated code or
external implementation is covered by the MIR proof.

## Argument for all strings

Call a slash a separator if and only if the immediately preceding run of
backslashes has even length (including zero). Cutting at a separator cannot
change the status of any later slash, since the removed slash already ended
the run. Removing a suffix cannot change the status of an earlier slash.
Thus the forward and reverse searches, which skip exactly the odd cases,
give the same partition in either order. The iterator distinguishes no
remaining input (`None`) from one remaining empty segment (`Some("")`).

For a nonempty prefix, concatenate its parts with a slash between neighbors.
This recovers its exact bytes, since the splitter retains all escapes and
empty segments. If those parts start the path's list, the path must therefore
be those bytes followed by either nothing or a separator and the joined
remaining parts. Conversely, in either of these two cases every separator in
the prefix is still a separator, and the last part ends at exactly the same
byte. These are exactly the two successes after the string prefix check.
A slash there is a separator precisely when the prefix's trailing run is
even. The empty prefix has no parts and succeeds unchanged.

Joining the remainder and splitting it again preserves it unless it joins to
empty. The only possibilities then are no parts (exact match) and one empty
part (a final separator), both returned as the empty path. For example
`a//` without `a` leaves `/`, retaining **both** empty segments.

Escaping writes a backslash followed by the original character for either
special character, and copies every other character. Decoding consumes each
such pair in one step. Induction on the input gives the original string and
shows there is no unescaped slash or dangling escape. Empty input is a valid
segment by `is_segment`, though as a standalone path it has no parts.

## Shared examples

[Each row](cases.json) pairs a raw path with its expected parts. Cross the
rows as path and prefix. Remove the prefix parts from the front and join the
rest with `/`, or expect failure when the prefix parts differ. Use only pairs
accepted by `Path.from` for TypeScript net, which takes the prefix first.
See [the question on moq](https://github.com/moq-dev/moq/issues/13251).
