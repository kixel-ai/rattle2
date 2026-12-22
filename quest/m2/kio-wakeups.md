# [L] Prove that kio never loses a wakeup

## Goal

A theorem about the ported code: if a poll parks a waiter and returns `Pending`, every later change to that channel wakes the waiter, unless the waiter was dropped or polled again first. It holds for any number of threads and any interleaving.

## Plan

- State it with ghost state on `Channel`: the version that each parked waiter last saw, and the invariant that a waiter whose version is stale has been woken or is held by a thread that is about to wake it.
- The hard case is the unlocked version check in `park_value`, where a writer publishes between the predicate and the registration.
- Cover closing, `Queue` and the `Tasks` set, and reuse one set of lemmas for all of them.
- See it fail for planted bugs: skipping the version recheck, draining before publishing, and reusing a waiter whose registration was taken.
- Rattle treats every atomic as acquire or release, so the theorem only carries over because the translator emits those orderings. Compare the cost on ARM with today's relaxed ones in [the shipping quest](/quest/m2/kio-ship.md).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Port kio's core to native Rattle](/quest/m2/kio-port.md) - the code that the theorem is about
