# [M] Find out what moq-net, kuic and kixel-net need from Rattle

## Goal

`rattle/PORTING.md` lists what stops Rattle from accepting `kixel-net`, `moq-auth`, `kuic` and `moq-net`, how often each problem occurs and what we'd do about it, and recommends the order to port them in.

## Plan

- `moq-net` is the biggest unknown of the whole plan: about 67,000 lines of non-test code, much of it async, and none of it tried.
- Size alone shouldn't stop us. [ts-rattle](https://github.com/pingdotgg/ts-rattle/blob/main/docs/rattle-and-rust.md) got a 690,000-line Rust program through the dialect in two days. It proved only four small crates of it, so expect the proofs to be the cost. Read its notes on what the dialect lacks first.
- Run each crate through Rattle's Rust dialect with stand-ins for its dependencies, as a throwaway. That took kongest no source edits and kio's core six. Native Rattle comes later, but whatever the dialect refuses, native Rattle refuses too.
- For each dependency (`bytes`, `serde`, `thiserror`, `hashbrown`, `rustls`, `flate2`, `tracing` and so on), decide between a small Rattle version, a declared foreign function whose contract we assume, and thin Rust around the port.
- Say what happens to `async fn`, since the ports use `poll_*` and kio's macros don't run in Rattle.
- Count the functions that still need a proof, per crate, under `#![never_panics]`.
- Report any real panic it finds to moq, privately (its `SECURITY.md`) if a remote peer can cause it.

## Role

- advice - judging what to port, not building it

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
