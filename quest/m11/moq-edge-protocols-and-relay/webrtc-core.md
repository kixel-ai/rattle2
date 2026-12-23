# [M] Port and prove moq-webrtc's own packet and SDP code

## Goal

What `moq-webrtc` itself does to a stranger's packets and SDP is proven: it never panics, a packet reaches at most one session, and one peer can't use up the port that all share.

## Plan

- `str0m` does SDP, ICE, DTLS and RTP for `moq-webrtc`, and stays in Rust. Port the code around it: `sdp`, `ice/wire`, `ice/answer` and `ice/agent`, `server/mux`, `rate`, and what `codec` does to frames beyond [`moq_mux_core`](/rattle/moq_mux_core). Keep each crate under 1,000 lines.
- **Prove** that parsing ends and reads only its input, that the mux gives a packet to the session whose credentials or address it has and to no other, that its tables have a bound, that an address only changes after a check that was authenticated, and that a session never gets more payload credit than it was given.
- The check of a STUN message's integrity stays behind a trait. Its result is an assumption.
- Take the `klaw` models of `ice/agent` and `server/mux` as statements to prove.
- Compare with `moq-webrtc` on its fuzz corpus, recorded handshakes and random packets. Test the translation in debug, release, ASan and Miri.
- Plant a length that is trusted, a session that takes another's packet and credit that is given back twice.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
