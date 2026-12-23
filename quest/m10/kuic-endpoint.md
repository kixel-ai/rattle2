# [M] Port and prove kuic's endpoint

## Goal

An endpoint that takes datagrams from strangers sends each to the one connection that it belongs to, and no peer can make its tables slow or endless. With it, all of sans-IO `kuic` is native Rattle, but for `qlog` and the crypto providers.

## Plan

- Port `endpoint`, `token_memory_cache` and what is left of `config`, and `demux` and `admission` of `kuic-sock`, which decide without a socket.
- **Prove:**
  - A connection ID leads to at most one connection, and one that was retired to none.
  - Every table that strangers fill has a bound.
- **Maps:** the tables whose keys peers choose use `SeededState`, as [KUIC_PORTING.md](/rattle/KUIC_PORTING.md#hash-maps) lists. For maps that stay without a seed, make it an invariant that the key is ours or below a limit.
- `fastbloom` stays in Rust behind `TokenLog`, and so do `rustls`, the comparison in constant time, and the secure random bytes for tokens and reset keys.
- Compare with `kuic` and `kuic-sock` on random datagrams and scripts, tokens that are expired, forged or used twice included. Test the translation in debug, release, ASan and Miri, and track the files in `rattle/moq.tsv`.
- Plant a retired ID that still routes, a token that is accepted twice and a table without its bound. Each is refused, or found by the scripts.

## Required

- [The connection](/quest/m10/kuic-connection.md) - what the endpoint creates and drives

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
