# Archive core

<!-- proven: moq_archive_objects -->
| Claim | How we know |
|---|---|
| [moq's archive core](#archive-core), `moq_archive` and `moq_archive_objects`, gives each stored key one meaning, holds no more than its caps, and writes and reads an archive in an order that shows no wrong end | **Proven** by Rattle, about its MIR and [a model of the store](#archive-core) |
| That core does the same as moq's own | **Tested**, except for its loader and cuts, [which moq doesn't have yet](#archive-core) |
<!-- /proven -->

[`moq_archive`](.) is what [`moq-archive`](https://github.com/moq-dev/moq/tree/08e77e1a5f8dee13f6a28269257566b5fcecfb88/rs/moq-archive) decides without touching a store. Each part has one owner, and nothing in it reads, writes or waits, so a caller in Rust does that. It and [`moq_archive_objects`](#what-a-recorder-and-a-reader-decide) are one crate in Rust, [`moq_archive`](../../generated/moq_archive), so that they share their types.

| Claim | How we know |
|---|---|
| No function panics, overflows or reads out of bounds, and each ends, whatever the keys and objects | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| **A key means one thing.** [`parse`](src/key.rt) takes just the bytes that `write` gives for a valid key, and gives that key back, so two keys never share their bytes, and no track's folder is `.skips` | **Proven** |
| Names for a store that takes `A` and `a` for one come back as they were, and no two differ only in case | **Proven** ([`folded_apart`](lemmas/Keys.antt)) |
| **An object's table is in proportion to its bytes.** Entries, frames and skipped runs together are fewer than the bytes, groups rise, runs don't touch and are none of the object's own groups, and the payloads fill the rest exactly | **Proven** ([`table.rt`](src/table.rt)). It can still take many times as much memory, 32 bytes for each empty frame of one or two, which no `budget` counts. |
| **Each cap holds.** The [loader](src/loader.rt) runs at most `turns` reads and one more, and keeps and reads at most `budget` bytes. It, the [index](src/index.rt) and the skipped runs have a most of entries. A [recorder](src/cut.rt) holds the frames of at most two objects, each of at most `ceiling` bytes, where a frame counts for 41 more than its payload, so that empty ones fill it too | **Proven**. The caller picks the caps, has to do as the loader says, has to stop a read at the size that it asked for, and has to bound an object's header and skipped runs, which `ceiling` doesn't count |
| **Writes come in order**, a listing never goes back, an end is never before media that is stored, and a reader is told of an end only after the broadcast's | **Proven** of [a model](src/writes.rt) with one recorder at a time, atomic writes, and listings that show what was written up to some point |
| **The index has what the listings say.** What was dropped doesn't come back, and a failed read drops an object only if a whole listing lacks it | **Proven** |
| **A hole reads as skipped only where the source said so,** as lost elsewhere, and as neither if an object beside it can't say | **Proven** |
| Keys, tables, the index, holes and the model do the same as moq's own | **Tested** by [`just parity moq_archive_objects`](../../parity/archive), which has both crates: 500,000 random inputs of each kind, in a copy of moq-archive that has our tests in it |
| The Rust does the same as Rattle's interpreter | **Tested**, both crates on [3,253 inputs](../moq_archive_objects/mir/cases.txt), and against [2,900 answers of moq's](../moq_archive_objects/moq.txt), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [5 to 22 of the first](../../docs/testing.md#which-cases-miri-runs), and every 24th of the others |

**Nothing compares the loader or the cuts with moq,** which has no loader with a budget and no cuts by size yet. Rattle's interpreter and the Rust agree on them. What happens at a cap is our choice too:

- The loader forgets what has gone unasked for longest. That order is only **tested**.
- The index refuses a listing that is past its cap or out of order, and stays as it was. It doesn't drop the oldest, since they would read as deleted.
- Skipped runs past their cap are all dropped, and every hole then reads as unknown. A new `Skips` starts over from the next whole listing.

No proof says that sorted keys are in the order of their content, so the index checks the order itself.

## What a recorder and a reader decide

[`moq_archive_objects`](../moq_archive_objects/src) has the rest of moq-archive's logic: what an object's bytes are, what is too old, which objects hold a group, and what became of a group that none has. Its types are plain in Rust where they have no invariant.

| Claim | How we know |
|---|---|
| No function panics, overflows or reads out of bounds, and each ends, whatever the objects and listings | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| **What was written is read back.** If [`Object::encode`](../moq_archive_objects/src/write.rt) gives bytes, then [`decode`](src/table.rt) takes them with any payloads of the sizes that the object names after them, and gives its groups, ends, times, sizes and skipped runs | **Proven**, by two theorems about [the same bytes](specs/Written.antt): `encode` writes them, and `decode` reads that table from them |
| The same for a record of skipped runs | **Proven** |
| **A recorder deletes just what is too old.** [`prune`](../moq_archive_objects/src/retain.rt) gives every object and skip record that something newer replaced at least `keep` ago, keeps all others, and never gives the last record, from which a restarted recorder counts on. `due` is when it next has something to give | **Proven** |
| **A reader gives up just what is too old.** [`expire`](../moq_archive_objects/src/shelf.rt) drops every object that was written at least `age` ago, except those that the newest group needs, and keeps all others | **Proven** |
| `holding` gives all objects with a part of a group from some frame on, and `deadline` when the first of them is too old. `around` gives those that may hold the newest group by some time | **Proven**, against [definitions](../moq_archive_objects/specs/Shelves.antt) that walk the whole list |
| **A listing changes what it says.** An object that it lacks goes, a new one comes, and the time of one that was written again moves on. One before a deleted object that went on with a group says that this group is torn | **Proven** |
| **A late record turns lost groups into skipped ones.** [`record`](../moq_archive_objects/src/ledger.rt) gives the groups in it that were called lost, and no others | **Proven.** That they are no longer called lost is too. Which groups `judge` calls lost at first is only **tested** |
| All of it does the same as moq's own | **Tested** by [`just parity moq_archive_objects --count 1000000`](../../parity/archive): a million random inputs each of what is written, what is retained, and a reader's calls |

What differs from moq-archive:

- `encode` writes what goes before the payloads, and the caller appends those. So no payload is copied.
- It gives up every object that is too old. moq [forgets some](https://github.com/moq-dev/moq/issues/13551) once a store has deleted a split group's first object, so the comparison sets moq's deadlines again after each step.
- If objects of more than one group go at once, and their times aren't in the order of their keys, moq's marks of torn groups depend on which went first. The port's don't, and the comparison leaves those out.
- A track has a most of objects and of skipped runs, as in `moq_archive`.

Not ported: the JSON of `.info` and `end`.
