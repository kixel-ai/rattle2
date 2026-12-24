# [M] Have moq_priority hand out its wakes

## Goal

`moq_priority` runs no code of an executor. A change gives back a ticket for each task that it has to wake, and a ticket can't be lost. Then every function of the queue is proven to end and not to panic, and none has `panics_only_if`.

## Plan

- **Why not the standard waker:** a `std::task::Waker` runs its executor's code through a `dyn Task`, of which nothing is known. So Rattle lets it always panic, and checks no other panic in a function that uses one ([the queue's `Kio.antt`](/rattle/moq_priority/specs/Kio.antt)).
- **Our own is there already:** a [`WokenTicket`](/rattle/wait/src/ticket.rt) is the number of whoever waits. It is linear, so losing one doesn't compile, and `Dispatch` says how to wake that number. Our scheduler has it, and `moq_track` works this way.
- **In the queue,** an entry has at most one waiter, so it keeps that one's number in place of a waker. What changes a rank gives tickets, and they are delivered once the lock is open. A handle is linear too, and ends by a call that gives its tickets, since a `Drop` can't.
- The stand-in `kio.rt` and `AWakerPanics` go, and `#![never_panics]` holds of the whole crate. Prove that a change gives one ticket for each waiting entry whose rank changed, which is only tested today.
- **For Rust,** a small safe wrapper has moq's own API: its `Drop`, and one `std::task::Waker` for each number, as [`track`](/track/src/lib.rs) does. It is only tested.
- Keep `just parity moq_priority` and the recorded scripts, and count instructions against moq's file, wrapper included.
- Say in the guide when to give tickets, and when only the standard waker will do.

Decided 2026-12-24: ✅ tickets (rejected: a `Waker` made of a task's number and a shared handle of its scheduler, since each wake takes the scheduler's lock, and one from a handle that Rust drops couldn't end an executor's sleep).

Not in scope: `rattle/cancellation`, which uses the standard waker to show what futures cost, and a change to moq's own `kio`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
