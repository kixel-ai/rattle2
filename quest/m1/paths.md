# [M] Prove that auth and routing split paths the same way

## Goal

For every path and prefix, moq-auth's `strip_prefix` succeeds exactly when `kixel_net::path::parts(prefix)` is a prefix of `parts(path)`, and the rest it returns has the remaining parts, except that a last empty part is lost (`a/` without `a` leaves the empty path, which has no parts). Neither function panics.

## Plan

- The two files implement the `\/` escape rule separately (`rs/moq-auth/src/path/strip.rs` and `rs/kixel-net/src/path/parts.rs`), so a mismatch could authorize one path and route another. A brute-force run over the current code agrees with the theorem on every path of up to 6 characters and prefix of up to 4 from `a`, `é`, `/` and `\`. Without the escape rule in `strip.rs`, it finds mismatches.
- moq's TypeScript has two more copies of the rule (`js/auth/src/path.ts` and `js/net/src/path.ts`), which the proof won't cover. A brute-force run agrees with the theorem on every path that `Path.from` accepts. Offer moq one list of test paths that all four copies share.
- Ask on moq whether anything depends on that lost empty part.
- `strip.rs` is native Rattle as it stands. `parts.rs` builds in Rattle's Rust dialect and hasn't been tried natively.
- moq's Kani proof covers two one-character segments. Verus refuses `strip.rs` for six std items that it doesn't support.
- Also prove `unescape(escape(s)) == s`, and that `escape(s)` is always one segment.
- `strip_prefix` has one goal that Rattle can't close by itself, that `&rest[1..]` falls on a character boundary. This proof worked:

  ```antt
  strip-strip_prefix-checked_subslice-allowed known allowed ways =
      let slash : get_elem? known.in_ok-rest.field-0.now 0 ≡ Some 47 =
        grind (known.first.ensures.value, known.in-Some.is, known.in_47.is, known.as_bytes.ensures.same) in
      let fits = after_ascii known.in_ok-rest.field-0.now 0 47 (test_in known.as_bytes.ensures.is_utf8) slash omega in
      elim ways [ inl misfit ↦ absurd (misfit fits) | inr outside ↦ allowed outside ]
  ```

- See the proof fail when either file's escape rule is broken.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
