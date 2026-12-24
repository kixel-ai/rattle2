# [S] Audit pure-Rattle TLS and cryptography, and give the corpus its input

## Goal

Decide whether a relay's TLS and token checks could run on cryptography written in Rattle, with no axiom, or whether calls to foreign cryptography are here to stay. On the way, `just mir2rs-third-party` runs the code of those programs instead of stopping at their input.

## Plan

- **Corpus:** in [`rattle/corpus/fetch.sh`](/rattle/corpus/fetch.sh), patch each CLI to take its input from constants, and add no system call to `mir2rs`. Give each real requests, preferably from its repository's own tests. Count patched programs apart from untouched ones in the README, and mind the interpreter's limit on steps, as [issue 86](https://github.com/kixel-ai/rattle2/issues/86) says.
- **Audit** [`rattle-cat`](https://github.com/mikekelly/rattle-cat) and what it uses, at the commits that [`third_party.tsv`](/rattle/corpus/third_party.tsv) pins: TLS 1.3, X25519, SHA-2 and JOSE. For each, list what its contracts promise and what they leave out: agreement with a standard, constant time, erasing keys, checking certificates, and every axiom. Its authors' claims are untested until we run its verdict.
- Prove them with our pinned Rattle. Then check the primitives against published test vectors, and a handshake against `rustls` in both directions.
- **Benchmark** native x86-64 builds at `-O3` of X25519, SHA-256, the AEAD, JOSE verification and a handshake against `rind` and `aws-lc`, each compiler in its own table.
- This is code that nobody here trusts. Build and run it only in [the sandbox](/rattle/sandbox.sh), and give it no real key.
- Record a verdict for each use, TLS and token checks, with what would change it. Rattle proves nothing about timing, so say what that means for a server's private keys.

## Closes

- [Feed the third-party programs their input, so that mir2rs-third-party tests their code](https://github.com/kixel-ai/rattle2/issues/86)

## Related

- [Foreign calls for cryptography and UDP](/quest/m8/native-ffi-crypto-udp-spike.md) - the alternative, with axioms

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
