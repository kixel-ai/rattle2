# [S] Unpack each object of snek's cache once for all runs

## Goal

All runs of `snek` read one unpacked copy of each object, which is read-only and checked by its hash. A run that repeats another writes no object to disk, and runs side by side don't write the same bytes twice. What is proven, pinned or refused doesn't change.

## Plan

- **Today** `Store::file` ([`store.rs`](/snek/src/store.rs)) unpacks each object that a run needs into that run's own folder, and `look` unpacks it once more, only to check it. [Issue 154](https://github.com/kixel-ai/rattle2/issues/154) saw 8.6 GB written in 12 minutes, for a cache of 1.8 GB.
- **One copy:** `file` unpacks into a folder of the cache beside `objects`, by a temporary file and a rename, with mode 0o555. If two runs do that at once, either copy is right.
- **The check stays:** each run hashes an object once, before its first use. `look` hashes the copy if there is one, and else what it unpacks, without writing that. A copy with other bytes is made again from its object, and if that is damaged too, the step runs again as today.
- **Collection:** a copy goes with its object. Copies count towards the cache's size, and are about 5 times as large as their objects. So when the cache is over its limit, copies that no run pins go first, as they cost only time, and then entries as today. A copy without an object goes too, since an older checkout's `snek` deletes only the object.
- Keep the pins, the gate and the lock as they are.
- **Test** two runs that want one object at once, a damaged copy, a damaged object with a whole copy, a run that is killed as it unpacks, and a collection beside a run that uses the copy. Move the mistakes in [`planted.py`](/snek/planted.py) that this touches, and add three: a copy that isn't checked, one that is deleted though pinned, and one that outlives its object.
- **Measure** CPU time and bytes written, before and after: `just prove` on an unchanged tree, after an edit of one crate, and in two checkouts at once.

## Closes

- [snek unpacks the same objects to disk again for every run](https://github.com/kixel-ai/rattle2/issues/154)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
