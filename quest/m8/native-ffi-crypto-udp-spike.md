# [M] Spike foreign calls for cryptography and batched UDP

## Goal

Measure what a native Rattle program pays, in time and in trust, to call `rustls` and `rind`, and to send and receive UDP in batches with GSO and ECN. That settles where a native QUIC stack draws its boundary to foreign code.

It ships nothing, and ports no part of `kuic`'s connection.

## Plan

- **Cryptography, by `extern "Rust"`:** put `rustls` and `rind` behind traits like those of [`kuic`'s `crypto.rs`](https://github.com/moq-dev/moq/blob/main/rs/kuic/src/crypto.rs), starting from the ones that [`kuic_packet`](/rattle/kuic_packet/src/crypto.rt) has. Do one TLS handshake, then protect and open packets with its keys.
  - A foreign function takes numbers, slices and opaque types, and no struct by value and no `dyn`. So the Rust side hides its `Box<dyn ..>` in an opaque type.
- **UDP, by `extern "C"`:** about 150 lines of C around `recvmmsg` and `sendmmsg`, with `UDP_SEGMENT` for GSO, `UDP_GRO`, and `IP_TOS`, `IP_RECVTOS` and their IPv6 forms for ECN. `std` only has `sendmsg` and `recvmsg` inside, for one message and without control data.
  - The caller owns all buffers and passes slices. The C side keeps no state and no pointer.
  - Try `liburing` behind the same functions only if the first shim works. Rattle can't map its rings, as it has no `mmap`.
- **Build** with `rattle imports`, `rattle shims`, `rattle link` and `rattle verdict --image .. --axiom ..`. That verdict refuses callbacks, `dyn`, and contracts about IO, so it doesn't limit which system calls the C code makes. Check that a planted callback is refused.
- **Audit the axioms:** commit the list in `.verdict.axioms`, with one line on why each contract holds of every call and thread. Fail the build when the list changes. Test each contract against the real function, bad lengths and a full socket buffer included, and see a planted false one caught by those tests, since no proof can.
- **Measure** the cost of an empty call in each direction, of a packet sealed and opened, and of a datagram sent in batches of 1, 8 and 64, against the same work in Rust alone. Record how much trusted code the image adds.
- Report which calls stay foreign, and whether the boundary costs too much for each packet.

## Related

- [Audit of pure-Rattle cryptography](/quest/m8/pure-rattle-crypto-audit-spike.md) - the alternative with no foreign cryptography

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
