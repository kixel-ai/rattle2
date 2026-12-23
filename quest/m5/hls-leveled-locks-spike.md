# [S] Spike Rattle leveled locks on moq-hls fanout to refuse re-entrant drop-lock deadlocks

## Goal

Model `moq-hls`'s multi-lock rendition/fanout hierarchy (`moq-hls/src/export/rendition.rs`, including the re-entrant drop-lock hazard tracked in `moq/quest/0.22.0/oss-scan/hls-fanout-locks.md`) in native Rattle using `Mutex<T, Leveled>` and `RwLock<T, Leveled>`, demonstrating empirically that Rattle statically rejects the re-entrant lock-on-drop bug and produces a clean deadlock-free core via `mir2rs`.

## Plan

- Extract the lock-ordering state machine from `moq-hls/src/export/rendition.rs` (feed/rendition metadata, watcher, claim, and `previous` rendition chain) into a small native Rattle crate using explicit lock levels (`Mutex<T, Leveled>` / `RwLock<T, Leveled>`).
- Prove deadlock-freedom (`#[total]` lock acquisition order) and `#![never_panics]`, and plant the exact re-entrant drop-that-relocks-the-feed bug from `moq`'s `hls-fanout-locks` audit to verify Rattle rejects it at proof time.
- Translate via `mir2rs`, verify with Rattle's interpreter and multi-threaded stress tests (including ASan/TSan), and document whether leveled locks or single-owner command queuing is cleaner for `moq-hls` adoption.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
