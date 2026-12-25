# WebRTC gateway

<!-- proven -->
| Claim | How we know |
|---|---|
| [What moq's WebRTC gateway does itself to packets and SDP](#webrtc-gateway) never panics, whatever a stranger sends. A signed request and media reach at most one session, each session has at most 16 addresses, and none sends or takes more payload than its credit | **Proven** by Rattle, about its MIR, given that `str0m` checks signatures right |
| It does the same as `moq-webrtc` | **Tested**, [in detail](#webrtc-gateway), also beside it in real WHIP and WHEP handshakes |
<!-- /proven -->

What [`moq-webrtc`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-webrtc) itself does with a stranger's packets and SDP, beside `str0m`, which does SDP, ICE, DTLS and RTP and stays in Rust. One UDP port serves all sessions, so the gateway decides whose a packet is before anyone has authenticated.

- [`webrtc_mux`](../webrtc_mux/src): which session gets a datagram, and who holds or claims an address
- [`webrtc_ice`](../webrtc_ice/src): what an agent does next, which checks it sent, and STUN answers that `str0m` refuses for lack of an address
- [`webrtc_rate`](../webrtc_rate/src): the credit for payload, which repairs are free, and what a subscriber's packets wait for
- [`webrtc_sdp`](../webrtc_sdp/src): which sections of an offer are refused, and what a browser needs in the answer
- [`moq_webrtc`](src): the prefix of a keyframe, and [what safe Rust calls](src/edge.rt) of all five

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes, the text and the calls | **Proven** by Rattle, for 64 bits. The standard library below it is only proven for x86-64 Linux |
| A binding request goes to the session that it names and no other, and media to the one that holds its address | **Proven**, of [`route`](../webrtc_mux/src/registry.rt) |
| A STUN answer and DTLS go to the holder of the address, and to the one session that claims it with a signed request, if there is one | **Proven.** So these can reach two sessions, as in moq: either may have sent the check, and only their keys tell |
| A request without the right signature moves no address. A signed one takes an address that no live session holds, or else only claims it | **Proven**, given that the caller's check of MESSAGE-INTEGRITY is right |
| A claimant takes an address from a live holder only by `confirm`, which gives it no address that it didn't claim | **Proven** |
| The addresses that ICE gives for `confirm` each answered a check, with its ID, that the socket took for that address | **Proven**, of [`Driver`](../webrtc_ice/src/driver.rt). The caller has to pass on these alone, as moq does |
| Strangers add no entry to a table. A session has one name and lists at most 16 addresses, each of which it holds or claims while it lives. One that ends leaves nothing in any table | **Proven.** How many sessions there are is up to who registers them |
| An agent does what moq's rules say in each step: events first, then what waits for the socket, and only then its failure or its end | **Proven**, of [`next`](../webrtc_ice/src/driver.rt). That it therefore connects, fails or closes in the end isn't stated |
| An agent keeps at most 256 datagrams for a full socket, 64 checks and 64 answered addresses | **Proven** |
| What a session sends is paid from its credit, which starts at one burst and grows at its rate. Changing the limit gives no new burst | **Proven**, of [`Egress`](../webrtc_rate/src/egress.rt) and [`Meter`](../webrtc_rate/src/meter.rt) |
| A publisher's packet is paid for, or repeats one that was, by a 64-bit tag under the session's own key | **Proven.** That no two packets share a tag isn't |
| Cutting a description into sections loses no byte. An offer has 1 to 256 sections left, and a viewer's at most 2 | **Proven.** What the rewritten texts say is only **tested** |
| A keyframe's prefix is each parameter set behind a start code | **Proven** |
| All of it does the same as moq-webrtc | **Tested** by [`just parity moq_webrtc`](../../parity/webrtc/src): a million random scripts of each kind, and up to 8 million of the shortest, some from moq-webrtc's fuzz corpus |
| So it does in real handshakes | **Tested** by [`just webrtc-lockstep`](../../parity/webrtc/lockstep): 194 of moq-webrtc's own 196 tests pass while the port runs beside the real code and is compared at each step. Peers there are `str0m` and FFmpeg, over WHIP and WHEP. The other two fill the routing table by hand |

**The Rust is tested** on [972 recorded scripts](moq.txt): it, Rattle's interpreter and moq-webrtc give the same answers in debug, release and AddressSanitizer. Miri takes every 24th of the short ones. The proofs are for 64 bits alone, so there is no wasm32 or armv7.

**What isn't bounded here:** `str0m`'s own memory, the packets of the one video frame that was admitted, the inboxes, which are Rust's, and how often a publisher repeats a packet for free.

**What nothing compares with moq-webrtc:** `last_segment`, `fail_output`, `Groups`, `opus_end`, `is_opus_silence`, and how long `ready` says to wait. There they are part of `async` code. The lockstep leaves out credit and codecs.

What differs from moq-webrtc:

- **The caller does the cryptography.** It takes a session's password from `Mux::password`, checks the request with `str0m`, and passes the result as a `Signature`, which only counts for that password. For a STUN answer, it computes HMAC-SHA1 over `Unmapped::message`.
- The caller also passes in the time and random keys, and calls `close` when an inbox is gone, where moq looks at the channel.
- `register` refuses a name that a session has. moq replaces that session. Names are random there, so neither should happen.
- `offer_audio` refuses a second frame, where moq has an assertion.
- A new limit counts from when `set_cap` is called.
- The rate that a publisher is steered to is 9/10 of its limit in integers, and not in floats. They differ only above 2^49 bits per second.
- Not ported: the sockets, HTTP, and the wait for a late parameter set. The [media parsers](../moq_mux_core/README.md#media-parsers) turn length prefixes into start codes.
