# [L] Translate Rattle source to readable Rust

## Goal

`rattle/rt2rs` turns a proven native Rattle crate into a Rust crate that keeps its names, comments, generics and layout, and that rustc accepts as safe Rust with every check still in place. It refuses anything it doesn't know, naming the construct and its line.

Non-goals: dropping checks ([unchecked](/quest/m1/unchecked.md)), and the Rust dialect.

## Plan

- **Edit the source text, and let Rattle's compiler decide the edits.** Write it in Rattle on the compiler's own crates, as [`mirtext`](/rattle/mirtext) is. Read the typed body (`compiler/body`) for what each operator, index and call resolved to, and use its spans to edit the text. A tool that only reads text can't tell a `Vec`'s index from a `HashMap`'s.
- **Translate only what is proven.** Prove the crate as a library, so that every item counts and not only what a `main` reaches. Check from an empty proof cache, since AnTT has known bugs where leftover files stand in for today's source. Refuse an item that is marked unproved or rests on an open hypothesis (`extern "Rattle"`), naming it.
- **Remove** contracts, ghost code, `prove!`, `derive(Drop)`, Rattle's marks and `Drop` bounds.
- **Allow library items by name.** Keep a table from each Rattle library item to its Rust one, with a test that compares the two, and refuse an item that isn't in it. Rattle's methods can shadow or differ from std's under the same name ([its list](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md#gotchas-in-lookup)).
- **Keep the meanings that Rust would change without an error:**
  - Rattle has no relaxed atomics, and treats `Relaxed` as acquire or release. Emit `Acquire`, `Release` or `AcqRel`, or the proof is wrong on ARM.
  - `MaybeNan<f32>` becomes `f32`.
  - A lock that can't be poisoned becomes one that ignores poison.
  - A crate with `#![targets("x86_64-linux")]` gets a `compile_error!` on any other pointer width.
- **Stand-ins:** a manifest names the Rattle crates that stand for a real Rust one, such as `kio::clock`. The translator emits the real path, and a test compares both sides.
- Try it on `sum`, on `strip_prefix` (moq's `rs/moq-auth/src/path/strip.rs`, which is native Rattle already) and on kongest's `pacer/bucket.rs`. Run the same inputs through Rattle's interpreter and the generated Rust, and see that fail for planted translator mistakes.
- Commit the generated Rust, so that `just ci` tests it without Rattle. Record the hashes of the source, the translator and the output beside it, so that `just ci` also fails when one changes without the others.
- Rattle is untrusted, so its output is too. Take the files out through a pipe under names that we choose, as `rattle/mir.sh` does, and review the diff before anything on the host builds it.
- **Retire the C path** in the same PR: `mir2c`, `mirtext`'s MIR output and the C in `python/`. Python calls the generated Rust instead. Update the README, and propose the edits to the `AGENTS.md` rules that name MIR, for the maintainer to approve.
- The README says that Rattle's proof covers its MIR, and that the translator, the library table and rustc are tested.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
