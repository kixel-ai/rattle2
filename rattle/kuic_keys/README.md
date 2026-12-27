# The keys of a connection

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kuic_keys`](#the-keys-of-a-connection) never seals two packets with the same nonce under one key and respects the provider’s packet limit | **Proven** by Rattle, about its MIR |
<!-- /proven -->

[`kuic_keys`](.) holds every key of a connection in one linear [`Keyring`](src/keyring.rt), from the first Initial to the last key update. It ports `packet_crypto.rs` and the functions of `connection/mod.rs` that change keys, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic).

```rust
if !keys.install(space, level_keys, &mut session) {               // Data needs the next packet keys too.
    keys.retire();
    return None;
}
let room = keys.prepare(space, &mut session);                     // Starts a key phase in time, and says if a packet has room.
keys.seal(space, path, number, skipped, header, packet);          // Owes that `number` is above all that `path` used with this key.
let opened = keys.open(&read, packet, &arrival, &mut session)?;   // Follows the peer into its next key phase.
keys.on_acked(path, number);                                      // Until one of this phase is, we can't start the next.
keys.retire();
```

| | |
|---|---|
| **No two packets that one key sealed have the same nonce,** at any level and in any key phase | **Proven**, as each is in a `SealingKey` |
| **Only `seal` moves a key's numbers on.** No other call does, also none that installs, changes or drops keys ([`NoneNew`](specs/State.antt)). So a connection keeps each path's counter above what every key used | **Proven**. [`sealing.rt`](../kuic_recovery/src/sealing.rt) is a worked example, with paths that open and close |
| **No key seals more packets than its limit** | **Proven**, for the limit that the crypto provider gives |
| **Once more packets are forged than the limit allows, none opens** ([`Counts`](specs/State.antt)) | **Proven**, for the limit of the last level that got its keys |
| **We follow the peer into a key phase only after its next key opened a packet** ([`Follows`](specs/State.antt)) | **Proven** |
| **We start one only as [RFC 9001](https://www.rfc-editor.org/rfc/rfc9001#section-6.1) allows** ([`may_start`](specs/State.antt)): the handshake is confirmed, the keys of the phase before are gone, and the peer acknowledged a packet at or after one that this phase's key sealed on that path ([`Answers`](specs/State.antt)) | **Proven**, given that the caller passes on only ACKs of packets that it sent |
| No panic, overflow or read out of bounds, and every call ends | **Proven** |
| **Two endpoints keep reading each other** while both start key phases, over a network that loses, repeats and reorders packets, and neither takes the other's update for an error | **Tested** by [`klaw`](../../generated/kuic_recovery/tests/keys.rs) within its bounds, below |
| The same packets, answers, key phases and timers as `kuic`'s own functions | **Tested** by [`key_cases`](../kuic_recovery/src/script.rt), [as below](../kuic_recovery/README.md#quic-recovery) |
| The limits are right for the cipher, [`OpenKey`](src/open.rt) opens only what the peer sealed, and each new key has a secret of its own | Trusted to the crypto provider |

**`klaw` runs the translated keyring itself,** in five scenes of 64,348 to 205,657 states: up to three packets and two key phases from each side, on one path or two, where packets come twice, or later than the three probe timeouts after which the old keys go. It finds two planted mistakes: an update without an ACK, and old keys that are forgotten while their packets are under way.

A key that opens is a type of its own, which can't seal. Both sides of the comparison get only the key updates that the RFC allows, and [our own tests](../../generated/kuic_recovery/tests/keys.rs) check each refusal. We haven't compared speeds.
