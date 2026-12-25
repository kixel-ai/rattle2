# The key that seals

<!-- proven -->
| Claim | How we know |
|---|---|
| [A QUIC key that seals](#the-key-that-seals) never gets one nonce twice, over all paths of a connection | **Proven** by Rattle, about the MIR of what uses it, given that a key and its AEAD do what we ask |
<!-- /proven -->

An AEAD that gets one nonce twice under one key gives away what it hid, and lets others forge packets. QUIC's nonce is the key's IV, xored with the packet number ([RFC 9001, section 5.3](https://www.rfc-editor.org/rfc/rfc9001#section-5.3)), and with several paths also with the path's ID above it ([RFC 10069, section 2.4](https://www.rfc-editor.org/rfc/rfc10069#section-2.4)). So no path may use a number twice with one key, and none may start again once it is closed.

[`PacketKey`](../kuic_packet/src/crypto.rt) has a ghost list of the path and number of each packet that it encrypted, and `encrypt` asks for a number above all that its path has in it. [`SealingKey`](src/lib.rt) holds such a key:

```rust
let mut key = SealingKey::new(packet_key);                        // It sealed nothing yet.
key.seal(path, number, header, packet, &header_key);              // Owes that `number` is above all that `path` used.
key.update(SealingKey::new(next_phase));                          // The key before is gone.
key.retire();                                                     // Without this, it doesn't compile.
```

| | |
|---|---|
| **No two calls of `encrypt` on one key have the same nonce,** whatever the IV, in any order of calls that the contracts allow ([`NeverTwice`](specs/Nonces.antt)). A call that writes nothing uses up its number too | **Proven**, as an invariant of `SealingKey` |
| A path's numbers may be skipped, as by a packet that was given up, but never go back. If its ID is opened again, it goes on above them | **Proven**, by what `seal` asks for |
| A path that closed seals nothing more | **Tested** only, as the key doesn't know which paths are open |
| No key phase seals with the key before, and none is copied, or lost without `retire` | **Proven**: `SealingKey` is linear, and `update` takes the old one's place |
| [Our nonce](specs/Nonces.antt) is the one of the two RFCs | Written after them. The example in figure 3 of RFC 10069 comes out |
| An implementation of `PacketKey` calls its cipher once for each `encrypt`, with that path and number, and the cipher makes the nonce of them as the RFCs say | Trusted. For [`native_crypto`](../native_ffi/README.md#foreign-calls) that is `rustls` |
| No two `SealingKey`s have the same secret and IV | Trusted. Rattle doesn't see secrets, so whoever derives them has to |
| The AEAD hides and protects what it seals if no nonce comes twice | Trusted |

**This holds only as long as the caller is Rattle.** A contract is no check at run time, and Rust ignores ours. Rust can forget a key, which does no harm, but could also copy one that an export hands it, or call `encrypt` with an old number. So keep the key inside: `mir2rs` refuses a public linear type.

**It costs nothing.** The ghost list is gone in the Rust that we generate, where a `SealingKey` is as large as its key. To write and read back a short packet takes 6,642 instructions as before (Callgrind on a Xeon 6973P, with the tests' key), and no more through a `SealingKey`.
