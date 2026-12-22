# [M] Generate the kio crate and test it inside moq

## Goal

The Rust generated from our kio passes moq's kio, moq-net and kuic tests in place of the original, with its speed compared on x86-64 and ARM, and the maintainer can decide whether moq switches.

## Plan

- Follow what [kongest](/quest/m1/kongest-ship.md) did, with kio's clock, simulator and macros staying in Rust around the generated files.
- A panic in a caller's closure now aborts, where kio today releases the lock and carries on. Replace the tests that expect the old behavior, and call it out as a breaking change.
- Run kio's `model` and simulator tests on the generated code too, since the translator is only tested.
- End with a `Maintainer:` decision on moving the crate to moq.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Port kio's core to native Rattle](/quest/m2/kio-port.md) - the source to generate from
- [Generate the kongest crate and test it inside moq](/quest/m1/kongest-ship.md) - the first crate through the whole path

## Related

- [Prove that kio never loses a wakeup](/quest/m2/kio-wakeups.md) - can land before or after
