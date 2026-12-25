# Cryptography in Rattle

<!-- proven -->
| Claim | How we know |
|---|---|
| [Cryptography that others wrote in Rattle](#cryptography-in-rattle) computes what its definitions say | **Proven** by Rattle, about its MIR and the executables that Rattle itself makes of it, with no axiom. What `mir2rs` makes of it is only tested |
| Those definitions are what the standards say, and it works with `rustls` | **Tested**, [in detail](#what-we-tested). Nothing says how long it takes, or that a secret can't leak that way |
<!-- /proven -->

Could a relay's TLS and token checks run on cryptography written in Rattle, with no axiom? [`rattle-cat`](https://github.com/mikekelly/rattle-cat) is the most complete there is, so we audited it at [the pinned commits](third_party.tsv).

- **TLS: no.** Calls to foreign cryptography stay. It has no QUIC, no browser could connect to it, it encrypts 80 to 230 times slower, and the time it takes depends on its secret keys.
- **Token checks: not yet, but this is where to start.** It has none of the algorithms or the format that moq's tokens use. A signature's check has no secret, though, so what Rattle can't prove about timing does no harm there.

## What its contracts say

`just third-party-prove` proves all 17 programs, and every crate that they use, with our pinned Rattle. Each gets a verdict for its executable at `-O3`. [It allows](prove.py) no axiom and no unproven module, and there is none. It refuses X25519 with an 18 for a 19 in one carry, and an axiom that nothing uses.

A contract says that the code computes a definition in AnTT. **That the definition is what the standard says is not proven**: its authors reviewed it, and proved that it gives some of the standard's own examples. All are research code by their own word, with no outside audit.

| | Proven, about its MIR | Not there |
|---|---|---|
| **X25519** | Equals a definition of RFC 7748's function, for every input. `ecdh` fails exactly when the result is all zero | |
| **SHA-2** | SHA-256, 384 and 512, and HMAC with the last two, equal their definitions | SHA-256 in pieces, and HMAC with SHA-256. So no HS256, no other TLS suite, and none of QUIC's first keys |
| **AES-256-GCM** | Equals a definition of SP 800-38D. `open` decrypts nothing before the tag matches | AES-128, ChaCha20, and header protection |
| **TLS 1.3** | The key schedule, records and messages equal their definitions. A handshake completes at most once, over one transcript, and gives no data before | That a whole step does what RFC 9846 says, and that it returns: those that reach ML-DSA, ML-KEM or a certificate may loop. No proof that the protocol is secure |
| **Certificates** | The client accepts only a chain that `validate_server` accepted, for the name and time it was given | Any chain but a leaf and one intermediate, with ML-DSA signatures. Revocation |
| **JOSE** | `verify_jws` accepts only the exact form, URL and key that it was asked about | That "valid" is ML-DSA's own verdict, which its authors only reviewed. Every other algorithm, JWT's compact form, and numbers, so there is no `exp` |

None of them erases a key: they stay in memory after use.

TLS has one profile: `TLS_AES_256_GCM_SHA384`, X25519 with ML-KEM-768, an ML-DSA-65 key signed by ML-DSA-87, and HTTP/1.1. It has no tickets, resumption, `HelloRetryRequest` or key updates.

## What we tested

All of this ran on the executables that have a verdict:

- **Their own tests**: 69 of 69 pass (`just third-party-tests`), with NIST's vectors and handshakes with OpenSSL 3.5.5.
- **[Ours](../../parity/crypto/src)** (`just crypto-check`) share no code with theirs:
  - Wycheproof, from [its own repository](../../parity/crypto/fetch.sh): all 1,076 tests of X25519, HMAC-SHA-384 and 512 and ML-DSA-65, and the 66 of AES-GCM with a key, nonce and tag of the sizes that it takes.
  - 4,500 random inputs of X25519, SHA-2, HMAC and AES-GCM, and 25 keys of ML-DSA-65 with damaged signatures too. [`rind`](https://github.com/kixel-ai/rind) and [`aws-lc-rs`](https://github.com/aws/aws-lc-rs) give the same answers.
  - 150 JWS that we signed, damaged or wrote another way.
  - Handshakes with `rustls` in both directions, on `rind` and on `aws-lc`, with several records each way and a clean end. Rattle's client refuses a wrong name, an expired chain, a damaged certificate and a damaged record. Its server refuses a name that isn't its own, and `rustls` refuses an expired chain or a damaged record from it. Neither direction connects if `rustls` offers only X25519.

## What it costs

`just crypto-bench`, in µs on one core of an Intel Core Ultra 7 270K Plus. It is the CPU time of many operations, the least of 7 rounds, and other runs gave the same within 2%. [The benchmark](bench/src/main.rt) has a verdict too. A handshake is both sides, with `rustls` on `rind` and on `aws-lc`, and the same suite, keys and certificates.

| Compiled by Rattle at `-O3` | `rattle-cat` | `rind` | `aws-lc` | Slower than `rind` | Than `aws-lc` |
|---|--:|--:|--:|--:|--:|
| X25519 | 24.07 | 16.38 | 18.15 | 1.5x | 1.3x |
| SHA-256, 16 KiB | 29.91 | 3.26 | 3.28 | 9.2x | 9.1x |
| AES-256-GCM, 1,200 B | 18.59 | 0.18 | 0.23 | 105x | 80x |
| AES-256-GCM, 16 KiB | 247.60 | 1.08 | 1.72 | 229x | 144x |
| JWS check, ML-DSA-65 | 79.20 | 21.58 | 26.74 | 3.7x | 3.0x |
| TLS handshake | 1,461 | 245 | 398 | 6.0x | 3.7x |

| Compiled by LLVM, through `mir2rs` at `-O3` | `rattle-cat` | `rind` | `aws-lc` | Slower than `rind` | Than `aws-lc` |
|---|--:|--:|--:|--:|--:|
| X25519 | 23.58 | 16.38 | 18.15 | 1.4x | 1.3x |
| SHA-256, 16 KiB | 35.90 | 3.26 | 3.28 | 11.0x | 10.9x |
| AES-256-GCM, 1,200 B | 29.10 | 0.18 | 0.23 | 165x | 125x |
| AES-256-GCM, 16 KiB | 389.52 | 1.08 | 1.72 | 360x | 227x |
| JWS check, ML-DSA-65 | 68.65 | 21.58 | 26.74 | 3.2x | 2.6x |
| TLS handshake | 1,830 | 245 | 398 | 7.5x | 4.6x |

Rattle's own compiler against LLVM, on the same MIR, takes 1.02x the time for X25519, 0.83x for SHA-256, 0.64x for AES-GCM, 1.15x for the JWS and 0.80x for the handshake.

The others use the CPU's own instructions for AES, GCM and SHA-256. We found none of those in Rattle's library or compiler, so no contract could reach them today. This code reads AES's S-box a byte at a time and multiplies for GCM a bit at a time, 128 steps for each 16 bytes. At 66 MB/s, one core encrypts about half a gigabit per second.

## Timing, and a server's private keys

**[Rattle claims nothing about time](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) or side channels, so no proof here says that a secret can't leak.** A program can compute the right answer for every input and still give its key away by how long it takes, to a peer on the network or to another program on the same CPU.

- **We know of one such place.** AES looks up its S-box by secret bytes, in the key's expansion and in every block. That is the classic cache attack, and it exposes the traffic keys.
- **Elsewhere we don't know.** X25519 and SHA-2 have no branch or index that depends on a secret, but that is only how the source reads. Neither compiler promises to keep it so, and nobody checked the executables.
- **So don't give any of it a real server's private key.** The key of the certificate is the worst to lose, since whoever has it can pose as the server until the certificate ends.

## What would change this

**For TLS**, all of these:

- The CPU's instructions for AES and GCM in Rattle, with contracts. They fix both the speed and the known leak.
- Evidence about the executable's timing from outside Rattle, such as a check of its machine code for branches and addresses that depend on secrets, on each release.
- What browsers and QUIC need: a handshake without records, transport parameters, exporters, SHA-256 suites, header protection, ECDSA certificates and plain X25519.
- Keys that are erased, and an audit by someone else of the definitions against the standards.

Until then, [foreign calls](../native_ffi/README.md#foreign-calls) to `rustls` and `rind` are the way, and their contracts are axioms.

**For token checks**, much less: a proven check of ES256 or Ed25519, the compact form of a JWT, and JSON with numbers. ML-DSA-65 shows that the speed is fine, at 79 µs once for each session, and [`moq_auth`](../moq_auth/README.md#authorization) already has the paths. Tokens with a shared key, such as HS256, wait for the evidence about timing, as their check handles the secret itself.
