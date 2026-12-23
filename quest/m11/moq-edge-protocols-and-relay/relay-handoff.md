# [M] Port and prove the relay's cluster links, handoff and shutdown

## Goal

A relay that is replaced or stopped keeps its promises, proven: every session is told once and in time, a listening socket always has an owner, and a cluster link rotates its token without a gap.

## Plan

- Take out of `moq-relay`'s `cluster`, `handoff` and `shutdown` what decides, as single-owner steps with time as an argument. DNS, Unix sockets, file descriptors, TLS and tasks stay in Rust and carry out the steps. Keep each crate under 1,000 lines.
- **Prove:**
  - A drain has one deadline, fixed when it starts. A session that comes later gets only the time that is left, and none outlives it.
  - Each session gets one GOAWAY. The drain ends when the last one has left, or at the deadline.
  - In a handoff, the old relay never gives up a socket before the new one has confirmed it, also if the new one stops halfway. If the old one dies before it has sent a socket, the system closes it, which no step can prevent.
  - When a link's token rotates, the old connection only goes once the new one is set up, unless the relay stops.
- Take `shutdown/model.rs` and `cluster/model` as statements to prove for any number of sessions. Join two relays in a `klaw` model for the handoff, which is then tested.
- Compare with `moq-relay` in its own simulator. Test the translation in debug, release, ASan and Miri.
- Plant a deadline that starts again, a socket that both close and a GOAWAY that is lost.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
