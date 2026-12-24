# [M] Give our code a waker that can't panic

## Goal

`moq_priority` has a waker of our own whose wake, clone, comparison and drop are proven to end and not to panic. Then every function of the queue is proven, and none has `panics_only_if`.

## Plan

- **Why not the standard one:** a `std::task::Waker` runs its executor's code through a `dyn Task`, of which nothing is known. So Rattle lets it always panic, and checks no other panic in a function that uses one ([the queue's `Kio.antt`](/rattle/moq_priority/specs/Kio.antt)).
- **The type** goes in [`rattle/wait`](/rattle/wait), whose scheduler already names a task by a number and proves that `wake` queues each ready task once. A `Waker` is that number and a shared handle of the scheduler. Its wake is `Tasks::wake`, two are equal if both parts are, and it has no `dyn` and no function pointer.
- **A sleeping executor:** `wake` says whether the queue of ready tasks was empty before. Whoever runs the tasks then ends its own sleep: a native program by what its loop already waits on, and Rust by one `std::task::Waker` for each scheduler, outside the proven code.
- **In `moq_priority`,** it replaces the stand-in `kio.rt`. `AWakerPanics` goes, and `#![never_panics]` holds of the whole crate. Prove too that each entry whose rank changed has its waker called once the lock is open, which is only tested today.
- Keep `just parity moq_priority` and the recorded scripts, and count instructions against moq's file. A wake now takes the scheduler's lock, so say what that costs.
- Say in the guide when to take this waker, a plain number as in `moq_track`, or the standard one.

Not in scope: `rattle/cancellation`, which uses the standard waker to show what futures cost, and a change to moq's own `kio`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
