# rattle2

Experiments that take [Rattle](https://github.com/anthropics/rattle)'s proven MIR to other platforms and languages, through Rust.

Rattle proves a program, but only compiles it for x86-64 Linux. Its MIR is small and structured, so [`mir2rs`](mir2rs) translates it to `unsafe` Rust, which `rustc` takes to any platform, and [`snek ffi`](#other-languages-without-rust2) and [rust2](https://github.com/kixel-ai/rust2) to other languages. Around that it writes a safe API, or refuses.

[`boundary`'s `hash`](rattle/boundary/src/owned.rt) is Rattle, and so is what CPython calls to get to it, with [no Rust between](#python):

```python
import boundary
boundary.hash(boundary.Bytes.view(b"rattle"))  # 9569401199
```

**A real library is proven too.** [`rattle/kongest`](rattle/kongest) is [moq](https://github.com/moq-dev/moq)'s congestion control, BBR3, CUBIC, their pacers and delivery rates, [ported to Rattle](#kongest). The Rust that we translate it to passes [moq's own tests](#inside-moq) in place of the original. moq's [message codecs](#wire-codecs) and [media parsers](#media-parsers) are ported too: no bytes from a peer make them panic, read out of bounds or run forever. So are [kodecs' H.264, H.265 and RTMP parsers and Opus's range decoder](#kodecs-parsers), and moq's [authorization decisions](#authorization): a token never grants more than its key's scope.

This is an unofficial experiment, not affiliated with Anthropic. Plans are in [quest/](quest/README.md).

## What is proven, and what is only tested

| Step | How we know |
|---|---|
| [`sum`](rattle/spike/src/main.rt) returns the sum of its bytes if that is below 2^64, stays in bounds, never overflows and ends | **Proven** by Rattle, about its MIR. That trusts [what Rattle trusts](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#what-is-trusted) |
| [`mirtext`](rattle/mirtext) writes that MIR and what each public item asks of a caller to [one package](#the-package-of-a-crate), [`rattle-ir`](rattle-ir) reads it, and [`mir2rs`](mir2rs) translates it to Rust | **Tested.** [What we translate](#what-is-tested) gives the same answers as Rattle's interpreter on [these inputs](rattle/spike/mir/cases.txt) |
| The [safe functions](mir2rs/src/surface.rs) around it ask nothing of a caller that Rust doesn't check | **Tested**, by [calling](generated/boundary/tests/safe.rs) [them](generated/boundary/tests/owned.rs) [from](generated/boundary/tests/crossing.rs) [Rust](generated/boundary/tests/values.rs), and by [what `mir2rs` refuses](mir2rs/tests/refuse.rs) |
| A [stand-in](stand-ins), a Rust module that runs in place of a crate that Rattle proved, does the same as that crate | **Tested** on the same inputs |
| rustc, LLVM, rust2, Node and Python | Trusted. A [test](snek-ffi/python/test.py) calls `hash` from Python |
| [TypeScript and Python](#other-languages) get the same as Rust does from the codecs, the frame cache, the auth decisions and the media parsers | **Tested**, [as below](#other-languages) |
| [Cryptography that others wrote in Rattle](#cryptography-in-rattle) computes what its definitions say | **Proven** by Rattle, about its MIR and the executables that Rattle itself makes of it, with no axiom. What `mir2rs` makes of it is only tested |
| Those definitions are what the standards say, and it works with `rustls` | **Tested**, [as below](#what-we-tested). Nothing says how long it takes, or that a secret can't leak that way |
| [`comb`](#the-comb-filter), Opus's pitch filter, only reads and writes inside its slices, never overflows and ends | **Proven** by Rattle, about its MIR. Its goals hold for a 32-bit `usize` too, but it uses `core`, which is proven only for 64 bits |
| `comb` gives the same samples as the Rust that it was ported from | **Tested**, [as below](#the-comb-filter) |
| [`kongest`](#kongest), moq's congestion control, never panics, overflows or reads out of bounds | **Proven** by Rattle, about its MIR, [as below](#kongest) |
| `kongest` decides the same as moq's own, in Rattle and in Rust | **Tested**, [inside moq](#inside-moq) too |
| [`rangemap`](rattle/rangemap), sets and maps of ranges, holds the keys that its operations say, in as few ranges as can be | **Proven** by Rattle, about its MIR, [as below](#ranges) |
| `rangemap` answers as Rust's [`rangemap`](https://github.com/jeffparsons/rangemap) does | **Tested**, [as below](#ranges) |
| [`fallible_collections`](#collections-that-can-run-out-of-memory), a deque and a seeded hash map, hold what their operations say, and never abort for a lack of memory | **Proven** by Rattle, about its MIR, [as below](#collections-that-can-run-out-of-memory) |
| `fallible_collections` answers as Rust's `VecDeque` and `HashMap` do, and gives an error for each allocation that is refused | **Tested**, [as below](#collections-that-can-run-out-of-memory) |
| [`kuic_base`](#quic-base), QUIC's varints and range sets, reads back what it writes, and holds the numbers that its operations say | **Proven** by Rattle, about its MIR, [as below](#quic-base) |
| `kuic_base` answers as moq's own `kuic` does | **Tested**, [as below](#quic-base) |
| [`kuic_buffer`](#quic-buffers), what QUIC keeps of a stream on each side, gives back each byte that came, once and in order, and buffers no more than its window | **Proven** by Rattle, about its MIR, [as below](#quic-buffers) |
| `kuic_buffer` answers as moq's own `kuic` does | **Tested**, [as below](#quic-buffers) |
| [QUIC's frames, packet headers and transport parameters](#quic-wire) are read without a panic, an overflow or a read out of bounds, whatever a peer sends, and always to an end | **Proven** by Rattle, about their MIR, given what a crypto provider promises |
| A frame that `kuic_frame` writes reads back | **Proven** for [ACK, STREAM, CRYPTO, both closes and all transport parameters](#quic-wire), and **tested** for the rest |
| They do the same as moq's own `kuic` | **Tested**, [as below](#quic-wire) |
| [A QUIC key that seals](#the-key-that-seals) never gets one nonce twice, over all paths of a connection | **Proven** by Rattle, about the MIR of what uses it, given that a key and its AEAD do what we ask |
| [QUIC's connection IDs, tokens and settings](#quic-ids-and-settings): the peer's IDs always have one in use, an ID of ours that was retired never comes back, a token reads back, and a rate holds | **Proven** by Rattle, about their MIR, given what a crypto provider promises |
| They answer as moq's own `kuic` does | **Tested**, [as below](#quic-ids-and-settings) |
| [QUIC's loss recovery](#quic-recovery): a packet number is accepted at most once, those sent only grow, and the bytes in flight are the sum over the packets that are tracked | **Proven** by Rattle, about its MIR |
| It answers as moq's own `kuic` does | **Tested**, [as below](#quic-recovery) |
| [What a QUIC path sends](#quic-sending) fits the MTU, goes in flight beyond the congestion window only by a name that says why, and is at most 3 times what came from an address that isn't validated | **Proven** by Rattle, about its MIR, for each call. [A script](#quic-sending) reads the datagrams, but nothing compares them with `kuic` yet |
| [A QUIC connection](#quic-connection) on one path or several, from the handshake to its close, never panics whatever comes, stays closed once it is, and on each path sends no packet number twice and takes none twice | **Proven** by Rattle, about its MIR. That it does what `kuic` does is **tested**, [as below](#a-connection-for-rust) |
| [A QUIC endpoint](#an-endpoint-for-rust) gives a datagram to at most one connection, and none that ended, and strangers can't fill its tables | **Proven** by Rattle, about its MIR, [as below](#an-endpoint-for-rust). That it does what moq's own `kuic` and `kuic-sock` do is **tested** |
| [`qmux`](#qmux), QUIC's streams over a transport that keeps the order, never panics, never sends or takes more than was granted, and stays closed once it is | **Proven** by Rattle, about its MIR, [as below](#qmux) |
| `qmux` does the same as moq's own `kuic`, and two of its endpoints come to rest on every small schedule | **Tested**, [as below](#qmux) |
| [QUIC's streams](#quic-streams) over a network that loses, repeats and reorders packets never panic, never send or take more than was granted, and give a stream's reader each byte once and in order | **Proven** by Rattle, about their MIR, [as below](#quic-streams) |
| They do the same as moq's own `kuic`, and two endpoints get every byte across | **Tested**, [as below](#quic-streams) |
| [moq's wire codecs](#wire-codecs) never panic, overflow or read out of bounds, whatever a peer sends, and always end | **Proven** by Rattle, about their MIR |
| A message reads back as it was written | **Proven** for [22 of their messages](#wire-codecs), and **tested** for the rest |
| The codecs do the same as moq's own | **Tested**, [as below](#wire-codecs) |
| What [`moq_auth`](#authorization) lets a token do at a path, the scope of its key allows too, in the same role | **Proven** by Rattle, about its MIR, [as below](#authorization) |
| `moq_auth` decides the same as moq's own | **Tested**, [as below](#authorization) |
| [`moq_dialer`](#reconnecting), what moq decides about the connection to a peer, has one dial and at most two sessions at a time, waits between its walks over the addresses, and ends once, with nothing left behind | **Proven** by Rattle, about its MIR, [as below](#reconnecting) |
| `moq_dialer` decides the same as moq's own policy | **Tested**, [as below](#reconnecting), in moq's own tests and in every state of its model |
| [`moq_front`](#fronts), what moq decides about a broadcast that several routes reach, always has a route that serves, one that is asked, or a reason to wait, and so has each track that somebody reads | **Proven** by Rattle, about its MIR, [as below](#fronts) |
| `moq_front` decides the same as moq's own, but for three lines | **Tested**, [as below](#fronts), on random scripts and in moq's own tests |
| [moq's origin](#origins) serves a path by a route that stands, that the reader may see, and that no other such route comes before. Each front hears which of its routes are gone, and a listing's reader hears what the listing shows | **Proven** by Rattle, about the MIR of five crates, [as below](#origins) |
| That origin decides the same as moq's own, with the routes that a listing picks and what a judge concludes | **Tested**, [as below](#origins), on random scripts and in moq's own tests |
| What a track of an [MSF catalog](#msf-catalogs) is, and that a name stands for one track. Init data that is written is read again | **Proven** by Rattle, about [`moq_msf`](rattle/moq_msf)'s MIR, [as below](#msf-catalogs) |
| `moq_msf` decides the same as moq's Rust. moq's TypeScript [doesn't always](#where-moqs-rust-and-typescript-differ) | **Tested**, [as below](#msf-catalogs) |
| A reader of a [JSON track](#json-tracks) has the writer's value after each frame, from any snapshot on, whatever it lost before | **Proven** by Rattle, about the MIR of [`moq_json`](rattle/moq_json) and what it uses, [as below](#json-tracks). So has a reader of [a stream or a window](#streams-and-windows) the writer's entries, in order. That JSON text says the same as what they take is only **tested** |
| `moq_json` sends and reads the same as `moq-json` | **Tested**, [as below](#json-tracks), but for [two values](#what-differs-from-moq-json) and [a few frames of windows](#what-differs-for-windows) |
| [A relay that is replaced or stopped](#a-relay-that-leaves) gives each session one GOAWAY and one deadline, stops accepting only once its successor has confirmed all sockets, and ends a link's old connection only once the new one serves | **Proven** by Rattle, about its MIR, for any number of sessions, sockets and links |
| Two relays that hand sockets over never leave one without an owner, whichever of them is killed when | **Tested**, on every small schedule, [but for what no step can prevent](#a-relay-that-leaves) |
| It does the same as `moq-relay` | **Tested**, [as below](#a-relay-that-leaves) |
| [moq's archive core](#archive-core) gives each stored key one meaning, holds no more than its caps, and writes and reads an archive in an order that shows no wrong end | **Proven** by Rattle, about its MIR and [a model of the store](#archive-core) |
| That core does the same as moq's own | **Tested**, except for its loader and cuts, [which moq doesn't have yet](#archive-core) |
| [kodecs' H.264, H.265 and RTMP parsers and its Opus range decoder](#kodecs-parsers) never panic, overflow or read out of bounds, whatever the bytes, and always end | **Proven** by Rattle, about their MIR |
| They read the same as kodecs' own | **Tested**, [as below](#kodecs-parsers) |
| [moq-mux's media parsers](#media-parsers) never panic, overflow or read out of bounds, and always end. They rescale times exactly | **Proven** by Rattle, about their MIR |
| The parsers do the same as moq-mux | **Tested**, [as below](#media-parsers) |
| [moq-mux's fMP4 writer](#fragment-writer) writes fragments whose sizes and offsets are right, and our reader gives the same samples back | **Proven** by Rattle, about its MIR and that of the reader |
| [moq-mux's jitter buffer](#jitter-buffer) hands out or drops each frame once, keeps each track's frames in order, and none before it is due | **Proven** by Rattle, about its MIR, [as below](#jitter-buffer) |
| The writer and the buffer do the same as moq-mux | **Tested**, [byte for byte](#fragment-writer) and [step by step](#jitter-buffer) |
| [What moq's WebRTC gateway does itself to packets and SDP](#webrtc-gateway) never panics, whatever a stranger sends. A signed request and media reach at most one session, each session has at most 16 addresses, and none sends or takes more payload than its credit | **Proven** by Rattle, about its MIR, given that `str0m` checks signatures right |
| It does the same as `moq-webrtc` | **Tested**, [as below](#webrtc-gateway), also beside it in real WHIP and WHEP handshakes |
| [What moq-hls lists of a rendition](#hls-playlists): each group is in at most one segment, whose number follows from the group's timestamps, and numbers have no hole that a playlist shows, also when the publisher replaces the track. Each URL in a playlist finds its segment, each part belongs to one segment, and no text of a catalog leaves the quotes or the line that it is written in. A request for a multivariant playlist looks at no rendition of the broadcasts that it includes | **Proven** by Rattle, about its MIR, [as below](#hls-playlists) |
| It writes the same playlists and manifests as `moq-hls`, and answers a server's requests alike | **Tested**, [byte for byte](#hls-playlists), also beside it on live broadcasts |
| [`wait`](rattle/wait) wakes whoever waits for a change, exactly once, and nobody else | **Proven** by Rattle, [as below](#waiting) |
| [`rattle-wait`](wait), the same in safe Rust, loses no wake either | **Tested**, [as below](#waiting-in-rust) |
| [`hls`](#locks), the locks of moq-hls's fanout, can't deadlock, whatever the schedule | **Proven** by Rattle, about its MIR, [as below](#locks) |
| [`fanout`](#fanout), a log that many threads read without a lock, tells each reader exactly how many messages it missed, and never gives it one that isn't what the log has there | **Proven** by Rattle, about its MIR, [as below](#fanout) |
| `fanout` loses no wake, and calls a message missed only if it was evicted | **Tested**, [as below](#fanout) |
| [`lock_free`](#without-a-lock), an audio ring whose ends never wait or allocate, gives out each sample once and in order. A cell keeps what a key determines beside that key | **Proven** by Rattle, about its MIR, [as below](#without-a-lock) |
| Every sample that goes into that ring arrives | **Tested**, [as below](#without-a-lock) |
| [`snek_ledger`](#the-ledger-in-rattle) calls a crate `proven` only if a process finished on exactly the inputs of each step that this needs, and none was a trial. Or two texts that it names have the same SHA-256 | **Proven** by Rattle, about its MIR, for any history of runs, [as below](#the-ledger-in-rattle) |
| [`snek_plan`](#the-plan-in-rattle) calls it `proven` only if the plan is also a whole proof of the crates that it is given. So such a process read each of their files under `src/`, `specs/`, `lemmas/` and `proofs/` with the hash that the file has there, but for those of a library that only its own program has. Or two texts that it names have the same SHA-256 | **Proven** by Rattle, about its MIR, for any plan, [as below](#the-plan-in-rattle) |
| [`snek_schedule`](#the-schedule-in-rattle) starts each step of a plan at most once, and only after all steps below it passed or were found in the cache. It always ends, and then has said of each step above a failed one that it is blocked, and never started it | **Proven** by Rattle, about its MIR, for any plan that it takes and any answers, [as below](#the-schedule-in-rattle) |
| [`snek_standing`](#the-standing-in-rattle) calls a crate `conditional` only if the plan is also a whole proof of the crates that it is given, with the foreign code that was asked for, and names what that takes as given. No record of an earlier run makes a crate `proven` or `conditional` | **Proven** by Rattle, about its MIR, for any plan and any record, [as below](#the-standing-in-rattle) |
| Whether a crate declares functions without a body, and which files only its program has, it reads from their bytes. It misses no `extern`, not even one for Rattle's own functions, and marks no file that is outside of `src/` or that the library names | **Proven** by Rattle, about its MIR, for any bytes, [as below](#the-standing-in-rattle) |
| Where `SNEK_RUNNER` names [`snek_runner`](#the-runner-in-rattle), that decides with those crates, about the files that it reads and the steps that it starts itself. It says what the Rust `snek` does of every crate here, and calls no plan that lies `proven` | **Tested**, [as below](#the-runner-in-rattle). That it is safe is proven, given two axioms about its C |
| The ledger gives the same answers as the Rust `snek`, which decides by default, and so do `snek_plan` for the plans that `snek` makes, `snek_standing` and `snek_schedule` | **Tested**, [as below](#the-schedule-in-rattle) |
| `snek` alone proves a crate in [another repository](#in-another-repository), where none of our scripts are, and an edit of a script that is bundled in it reaches the keys of the proof | **Tested** on x86-64 Linux. The crate there is **proven** by Rattle, about its MIR |
| [`native_relay`](#native-relay), a relay loop on `epoll` with no foreign code, never panics. Before a worker hears of a peer it [gives its rights up](#locked-down), and then makes only [the system calls that it lists](rattle/native_relay/specs/Lib.antt) | **Proven** by Rattle, the panics down to its x86-64 executable, [as below](#native-relay) |
| Linux then refuses such a thread files, TCP connections and ports, but not UDP | **Tested** on Linux 6.18, [as below](#locked-down) |
| It forwards the bytes that it was sent, to those who asked for them | **Tested** over loopback, [as below](#native-relay) |
| [`slab`](#slabs), a store for moq's frames, never uses memory again that someone still reads, and never changes what they read | **Proven** by Rattle, about its MIR, [as below](#slabs) |
| [`worker`](#workers), a relay's state with an engine for each thread and no lock, never panics, loses no reference to its bytes, and counts each group that a reader misses | **Proven** by Rattle, about its MIR, [as below](#workers) |
| [`rattle-worker`](worker), the queues between those engines, has no data race, and every reader gets the newest group | **Tested**, [as below](#workers) |
| [`moq_model`](#groups-and-frames), what `moq-net` decides about groups and frames, never panics or overflows, always ends, and stays within its byte budgets | **Proven** by Rattle, about its MIR, [as below](#groups-and-frames) |
| `moq_model` answers as `moq-net` does | **Tested**, [as below](#groups-and-frames) |
| [`flate`](#deflate), a DEFLATE codec for the frames of a group, reads back every frame that it wrote, refuses what isn't DEFLATE, and keeps at most 64 KiB of a group | **Proven** by Rattle, about its MIR, [as below](#deflate) |
| `flate` and `zlib-rs` read what the other writes, and refuse the same frames but for one kind | **Tested**, [as below](#deflate) |
| [`moq_track`](#tracks), an engine for a worker's tracks and their cache, strands no reader that waits for a chunk or a group, and never costs more than its maximum | **Proven** by Rattle, about its MIR, [as below](#tracks) |
| `moq_track` evicts the same groups as `moq-net`'s cache, and gives its readers the same ones | **Tested**, [as below](#beside-moq-net) |
| [`moq_session`](#sessions), one path of a moq-lite session, with its announcements, datagrams and lists of tracks, as steps without IO, never panics whatever a peer sends, has a bound on what it buffers, sends no message where the protocol has none, ends each stream once, and gives no reader more of a compressed frame than was declared and allowed | **Proven** by Rattle, about its MIR, [as below](#sessions) |
| A session of `moq_session` ends by its deadline, never asks to be woken in the past, and sends nothing of a track without a permit of the rights that its peer has now | **Proven** by Rattle, about its MIR, if the driver comes back at each deadline, [as below](#sessions) |
| Two of these come to rest and show what the other announces and which tracks it has, also as time passes and rights end, and one talks with `moq-net` | **Tested**, [as below](#sessions) |
| [`moq_ietf_session`](#one-path-of-moq-transport), one path of a moq-transport session as steps without IO, never panics whatever a peer sends, has a bound on what it buffers and on the groups that wait for their track's name, sends no message where the protocol has none, and ends each stream once | **Proven** by Rattle, about its MIR, [as below](#one-path-of-moq-transport) |
| Two of these come to rest, and one talks with `moq-net` | **Tested**, [as below](#one-path-of-moq-transport) |
| [`cancellation`](#cancellation), one subscriber as an `async fn` and as steps, leaves no piece of a slab behind and stops its stream, wherever its executor drops it | **Proven** by Rattle, about its MIR, [as below](#cancellation) |
| [`mir2wasm`](#straight-to-webassembly), a spike of a compiler in Rattle, always ends, and gives only valid modules of WebAssembly | **Proven** by Rattle, about its MIR, [as below](#straight-to-webassembly) |
| Those modules compute what the MIR says, for functions without floats such as all of `spike` and `varint` | **Proven** by Rattle, against its own semantics of MIR and ours of WebAssembly, for what our parser makes of the MIR, [as below](#what-the-modules-compute) |
| So do the rest, such as `comb`, and that parser and our semantics are right | **Tested**, [as below](#what-the-modules-compute) |
| [`mir2llvm`](#straight-to-llvm) writes LLVM's IR without `rustc`, and its objects compute what the MIR says | **Tested**, [as below](#straight-to-llvm) |
| That IR, before LLVM optimizes it, means what the MIR does, for each function of ten crates | **Validated** by [`mir2llvm-tv`](#each-function-against-its-mir) with Z3 and Bitwuzla. That is no proof of Rattle's, and trusts more, [as below](#each-function-against-its-mir) |
| [`c_abi`](#a-library-that-c-calls), functions that C calls and that call others in C, never panics, overflows or goes out of bounds, and gives what its contracts say | **Proven** by Rattle, about its MIR, for any C that keeps [six contracts](rattle/c_abi_models/imports.axioms), and if its callers keep each `requires` |
| `mir2llvm` makes a library of it that C calls as `clang` would, and that shows only the names on a list | **Tested**, [as below](#a-library-that-c-calls), on [each platform](#every-platform) but iPhones and ARM64 Windows |
| With `--debug`, debuggers and crash reports show the lines of the `.rt` source in it, and the names of parameters | **Tested**, [as below](#lines-for-a-debugger). No proof covers a line |
| [`cpython_bytes`](#cpythons-rules-as-types), functions that Python calls and that call CPython's own, never panics, and gives what its contracts say | **Proven** by Rattle, about its MIR, for a CPython that keeps [seven contracts](rattle/cpython_models/imports.axioms) |
| It gives each reference back once, asks for the GIL and handles each failure | Checked by the types of Rattle's compiler, and **tested** in a real CPython, [as below](#cpythons-rules-as-types) |
| [`ffi_runtime`](#who-may-use-a-handle), rules for values that C has a handle of, gives each value one exclusive user or any number that share it, and refuses a borrow whose value changed, moved or was freed. C, C++ and Go use it | **Proven** by Rattle, about its MIR, for any number of threads, [as below](#who-may-use-a-handle) |
| A C program gets the right answers of it, and each value is dropped once | **Tested**, [as below](#who-may-use-a-handle) |
| [`h264_transform`](#kernels-on-vectors), H.264's 4x4 SATD, transform and quantization with `Simd`, gives what the matrices say, and so does the same without vectors | **Proven** by Rattle, about its MIR, [as below](#kernels-on-vectors) |
| [`h264_mc_spike` and `h264_cabac_spike`](#an-h264-decoders-kernels), H.264's motion compensation with `Simd` and its CABAC engine, never panic or go out of bounds. The first gives what the standard's equations say, and a decision of the second gives the bin, context and range of its tables | **Proven** by Rattle, about their MIR, [as below](#an-h264-decoders-kernels). Which `codIOffset` follows a decision, and the values of `bypass` and `exp_golomb`, are only **tested** |
| [`aac_bits_spike` and `aac_dsp_spike`](#an-aac-decoders-kernels), AAC's configs, headers and Huffman codes, and its filterbanks in `f32`, never panic or go out of bounds, and what is read is inside its limits | **Proven** by Rattle, about their MIR, [as below](#an-aac-decoders-kernels). What the numbers are is only **tested** |
| [`wire_simd`](#kernels-on-vectors), runs of QUIC varints and repeating masks with `Simd`, reads and writes what its scalar versions do | **Proven** by Rattle, about its MIR, [as below](#kernels-on-vectors) |
| [`rbsp`](#a-start-code-and-the-low-level-helpers) finds the first `0 0 1` of a buffer with `Simd`, 32 places at a time | **Proven** by Rattle, about its MIR, [as below](#a-start-code-and-the-low-level-helpers) |
| Those vectors become the right SSE2, AVX2, NEON and `simd128` instructions | **Tested**, [as below](#kernels-on-vectors) |
| [`mir2wasmgc`](#straight-to-webassembly-gc), behind `snek js`, translates MIR to WebAssembly that has the engine collect its garbage | **Tested**, [as below](#straight-to-webassembly-gc), against Rattle's interpreter and `mir2rs` |

| [A package for crates.io](#a-proven-crate-on-cratesio) that `snek rs materialize` fills answers as Rattle's interpreter does, and builds without `snek` | **Tested**, [as below](#a-proven-crate-on-cratesio). No proof covers the Rust in it |
| [`snek ffi`](#other-languages-without-rust2) gives C, C++, [Go](#go) and [Python](#python) the functions of a proven crate, and says which of them [never wait](#leaf-calls) | That the functions which C and Python call keep the crate's `requires`, and that C's add no panic, is **proven** by Rattle, about their MIR. All of it is **tested**, [as below](#other-languages-without-rust2), against Rattle's interpreter |
| [`native_ffi`](#foreign-calls), a program that calls `rustls`, `rind` and UDP in C, never panics, overflows or goes out of bounds | **Proven** by Rattle, about its MIR, if [46 axioms](rattle/native_ffi/native_ffi.verdict.axioms) about that foreign code hold |
| Those axioms hold | **Tested**, [as below](#foreign-calls) |

**Rattle's proof ends at its MIR**, and is about a 64-bit `core` and `alloc`. Everything after that, `mir2rs`, `mir2llvm`, `mir2wasmgc`, the safe functions, the stand-ins, `rustc` and LLVM, is only tested, but for one step: SMT solvers [check what `mir2llvm` writes](#each-function-against-its-mir) for ten crates against the MIR. On 32-bit machines there is no whole proof, so there arithmetic that Rattle proved can't overflow is still checked, and aborts if it does. [What stands in the way](rattle/stdlib32) is 31 functions of `core`, and that Rattle has no 32-bit host.

`tally` and [`boundary`](rattle/boundary) only exist to test the translator. The inputs are short, so no test sees a sum above 32 bits. Nothing compares the printed MIR of `width` and `route` with anything, since we don't translate them.

## From Rattle to Rust

<table>
<tr><th>Rattle</th><th>MIR</th><th>Rust</th></tr>
<tr valign="top"><td>

```rust
#[total]
pub fn sum(bytes: &[u8]) -> u64
    requires { specs.total bytes.now < 2 ^ 64 }
    ensures { result ≡ specs.total bytes.now }
{
    let mut total = 0;
    let mut i = 0;
    while i < bytes.len() {
        total += bytes[i] as u64;
        i += 1;
    }
    total
}
```

</td><td>

```
fn spike::sum(_0: t1) -> u64 {
    term t0 = u8
    term t1 = core::slice::RefSlice<t0>
    let _1: u64
    let _2: u64
    let _3: usize
    let _4: bool
    let _5: usize
    let _6: usize
    let _7: u64
    let _8: usize
    let _9: u8
    let _10: non_null
    let _12: usize
    let _16: non_null
    _2 = 0:u64
    _3 = 0:usize
    block {
        loop {
            _5 = _3
            _6 = call "core::slice::impl-RefSlice-a-T-3::len"<t0>(_0)
            _4 = lt usize _5, _6
            cond _4 {
                _8 = _3
                _12 = extract _0.0.1
                _10 = extract _0.0.0
                _12 = sub.strict usize _12, _8
                _12 = sub.strict usize _12, 1:usize
                _16 = address_of *(_10: u8).further(_8)
                _9 = load *(_16: u8)
                _7 = cast u8 -> u64 _9
                _2 = add.strict u64 _2, _7
                _3 = add.strict usize _3, 1:usize
            } else {
                exit 1
            }
        }
    }
    _1 = _2
    return _1
}
```

</td><td>

```rust
pub unsafe fn f3_sum(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: u64;
    let mut _8: usize;
    let mut _9: u8;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = 0u64;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _6 = f4_len(_0);
            _4 = _5 < _6;
            if _4 {
                _8 = _3;
                _12 = _0.f1;
                _10 = _0.f0;
                _12 = rt::Int::sub(_12, _8);
                _12 = rt::Int::sub(_12, 1usize);
                _16 = _10.wrapping_add(_8);
                _9 = _16.read();
                _7 = _9 as u64;
                _2 = rt::Int::add(_2, _7);
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _1 = _2;
    return _1;
}
```

</td></tr>
</table>

The proof is [one invariant and one measure](rattle/spike/proofs/Invariants.antt) for the loop, and [a set of lemmas](rattle/spike/proofs/Lib.antt) for Rattle's tactic. The MIR on this page leaves out variables that are listed and never used. `rt::Int::sub` is `unchecked_sub` on a 64-bit machine, where a debug build checks it, and aborts on overflow on a 32-bit one.

## A drop flag

`route` moves its packet on only one branch, so its MIR keeps a flag, `_7`, for whether there is still a packet to drop. [The full MIR](rattle/spike/mir/shown.mir) of all three functions is what Rattle's verdict covers.

```rust
pub fn route(packet: Packet, is_ours: bool, inbox: &mut Vec<Packet>) {
    if is_ours {
        inbox.push(packet);
    }
}
```

```
fn spike::route(_0: t0, _1: bool, _2: non_null) -> unit {
    term t0 = spike::Packet
    term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global"
    term t3 = alloc::vec::Vec<t0, t1, t2>
    term t4 = impl "spike::Packet::impl-Drop"
    let _3: non_null
    let _4: non_null
    let _5: unit
    let _6: t0
    let _7: bool
    let _8: non_null
    let _12: unit
    with_storage _3: t0 {
        _7 = 0:bool
        store *(_3: t0) = _0
        _7 = 1:bool
        cond _1 {
            _4 = address_of *(_2: t3)
            _6 = load *(_3: t0)
            _7 = 0:bool
            _5 = call "alloc::vec::impl-Vec-T-A::push"<t0, t1, t2>(_4, _6)
        }
        cond _7 {
            _8 = address_of *(_3: t0)
            _12 = call "spike::Packet::impl-Drop::drop"(_8)
        }
        _7 = 0:bool
        return 0:unit
    }
}
```

A getter such as `fn width(&self) -> u32` is one load:

```
fn "spike::impl-Rect::width"(_0: non_null) -> u32 {
    term t0 = spike::Rect
    let _1: u32
    _1 = load *(_0: t0).0.0
    return _1
}
```

## What the translator covers

- **Types**: integers, floats, `bool`, pointers, structs, arrays, vectors, enums with their niches, closures and `dyn`.
- **Values**: arithmetic, comparisons, casts, `load`, `store`, addresses, atomics, and [`Mutex`](rattle/boundary/src/main.rt) with or without a level.
- **Vectors**: [`simd.rs`](mir2rs-rt/src/simd.rs) has instructions for SSE2, AVX2, NEON and wasm32's `simd128`, as the compiler's `target-feature`s say, and a loop over the lanes for everything else. A crate can also [pick AVX2 and FMA as it runs](#avx2-and-fma-in-a-build-for-any-x86-64). `--cfg mir2rs_scalar` leaves only the loops. It refuses gathers, masked loads and stores, a lane at an index that varies, swizzles within blocks, and SHA-256.
- **Generics**: one instance for each use, so `Vec`, `Box`, closures and traits work. Those that differ only in names [are written once](#size).
- **Platforms**: little-endian ones with 64 bits, wasm32 and armv7. The compiler works out each layout, and refuses a crate that Rattle proved with `#![targets("x86_64-linux")]` on 32-bit ones. Rust aligns a `u128` to 8 bytes on armv7 and Rattle to 16, so there we align it ourselves, and a function that takes a `&[u128]` doesn't compile.
- **Futexes**: Rattle's locks sleep by Linux's own on x86-64, ARM64 and 32-bit ARM, where our tests ran. Elsewhere, and in Miri, 64 condition variables of `std` stand in for them, so a wake may reach threads that wait for another address.
- **Hints**: `#[inline]`, `#[cold]` and `select_unpredictable`, as the Rattle source has them. A crate that Cargo builds [for size](#size) has `#[inline]` for `#[inline(always)]`.

It refuses anything else and names it, such as spawning a thread, files, the network and other system calls, coroutines, foreign functions, and code that needs a copy for each of endlessly many types.

All 26 of [Rattle's first programs](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/first_programs) translate, so `mir2rs` refuses none, and each prints what Rattle expects. Six of them are meant to panic, and those abort.

Some of its rules guard against Rust's own undefined behavior:

- MIR has no aliasing rules, so there are only raw pointers and no references.
- A Rattle `Relaxed` atomic promises more than Rust's, so it becomes `Acquire`, `Release` or `AcqRel`.
- Rattle proved most arithmetic can't overflow, so on 64-bit machines it is `unchecked_add` and the like.
- MIR may point anywhere as long as it doesn't read there, so an address is a `wrapping_add`. An `add` counted no fewer instructions.
- Rattle proved that each float fits the integer it is cast to, so on 64-bit machines it is `to_int_unchecked`. Debug and 32-bit builds check it first and abort.
- Only a variable that might be read before it is written starts as zeros. `rustc` refuses the others if we are wrong.

### Size

What each crate adds to a `wasm32-wasip1` program at `opt-level = "z"`, in bytes, by `just size`:

| | Before, and gzipped | Now, and gzipped | What it ports, and gzipped |
|---|---|---|---|
| [`moq_wire`](#wire-codecs) | 449,104 and 157,326 | 411,603 and 145,351 | 1,099,175 and 278,737 |
| [`moq_route`](#routes) | 1,192,263 and 369,617 | 831,062 and 249,822 | 941,583 and 344,548 |
| [`rangemap`](#ranges) | 88,794 and 23,336 | 47,095 and 15,836 | 68,955 and 19,337 |
| [`wait`](#waiting-in-rust), with a channel | 7,936 and 3,616 | 7,876 and 3,597 | 15,989 and 6,042 |
| [`slab`](#slabs), its store | 6,647 and 3,016 | 6,639 and 3,023 | 2,909 and 1,286 |

At `"s"`, `moq_wire` went from 501,300 to 466,063, `moq_route` from 1,310,905 to 1,001,784, and `rangemap` from 67,225 to 51,846. moq's side of `moq_wire` also describes each message for its fuzzer, so it is larger than it has to be. Both sides of `moq_route` run the scripts that test it, which are part of these sizes. What `moq_route` was before is a port of an older `kixel-net`, which these two changes took to 763,378.

- **Types and functions that differ only in names are written once**, at any level. LLVM merges such functions too, but not if their types have other names.
- **At `"s"` and `"z"`, `#[inline(always)]` becomes `#[inline]`.** Rattle's `BTreeMap` has it on what each caller would then have a copy of. In wasmtime, moq's codecs then take 18% longer. Level 3 keeps it, also for one crate by `[profile.release.package.NAME]`, and there `swole` counts the same instructions as before, within 0.3%.

A `BTreeMap` still has code of its own for each size of key and value. Checking arithmetic, which Rattle proved only for 64 bits, is another sixth of `moq_wire`.

## What safe Rust can call

`mir2rs` writes a safe function only if a caller can't break what Rattle's proof takes for granted. Otherwise it refuses, and says why:

| In Rattle | In Rust |
|---|---|
| Integers, floats, `&[u8]`, `&mut [u8]`, `&str`, `[u8; 4]`, tuples, `Option`, `Result` | The same. An array's length has to be a number in the source |
| `requires { ... }` | Refused. Take a type that has the condition as an invariant, such as [`Summable`](rattle/spike/src/main.rt) |
| A public struct whose fields are all `pub`, with no invariant and no destructor of its own | [A Rust struct](#plain-structs) with the same `pub` fields |
| Any other public `Copy` struct | A type with private fields, which only proven code can make, such as its `TryFrom`, whose error can be a type of the crate too |
| `&[T]` and `&mut [T]` of a `Copy` struct | The same, with no copy |
| A public `enum` | [A Rust enum](#enums-and-buffers) with the same variants, whose data can be anything in this table but a callback or a reference to a type of the crate. One with an invariant is refused |
| `Vec<T>`, `String`, `&mut Vec<T>`, `&mut String` | [The same](#enums-and-buffers), with no copy if both lay out a `T` in one way |
| `&mut (dyn FnMut + Unconditional)`, `&(dyn Fn + Unconditional)` | `&mut dyn FnMut`, `&dyn Fn`. If the callback panics, the process aborts, since Rattle can't unwind. It can take and give any type here by value, but no reference to a type of the crate. A function that could keep it is refused |
| A public struct with `Drop`, its methods, and `&T` and `&mut T` of it | [The same](#owned-types), with private fields |
| A public type with neither `Copy` nor `Drop` | Refused, since safe Rust can forget a value |
| `Box`, `Duration` and others of the library | Refused |
| A public type of another Rattle crate | [The same type](#types-of-other-crates), by the rules above |
| The name of a parameter, and each doc comment | [The same](#names-and-docs) |
| `TryFrom` and `From` for a type of the crate | The same. For a type of another crate, export a function that calls it |
| `From` and `TryFrom` for a type of the crate, from one of another crate that no export has | Not written, as Rust has no such type |
| Any other `impl` of a trait, such as `Display` | Not written, but for the derives of a [plain struct](#plain-structs) or an enum |
| A generic function or a trait whose laws a proof uses | Refused |

```rust
let column = boundary::Column::try_from(5)?; // fails for 8 and above
boundary::mask(column); // 32, with nothing left to check
```

### Enums and buffers

```rust
let mut out = Vec::with_capacity(100); // Rust's block, which proven code fills or grows
boundary::encode(Signal::Span { start: 1, len: 2 }, &mut out);
match boundary::decode(&out)? {
    Signal::Level(level) => use_it(level),
    _ => {}
}
```

- **An enum has no secrets in Rust**, since anyone can make any of its values. So `mir2rs` refuses one with a `ghost` field, an `Owns` or a destructor of its own, and names it. Put an invariant in a struct, which an enum can hold.
- **Its value is converted variant by variant**, as Rust lays out an enum in its own way. So there is no slice of an enum.
- **A `Vec` or a `String` keeps its block.** Rattle's allocator is Rust's here, and both give it the same size and alignment, so either side can grow or free what the other made. Only a `Vec` of what Rust lays out in its own way, such as a `Vec<String>`, has each element converted, when it crosses by value.
- **A `&` or `&mut` to an enum, a `Vec` or a `String` lasts for one call**, in which MIR has a value of its own in its place. That moves a few words and copies no block. A function that could keep one is refused, and so is a `&` to something that could change behind it.

### Plain structs

```rust
let mut message = boundary::Message::new("track", [1, 2, 3, 4]);
message.body = vec![5, 6]; // Rust's block
message.push(7);           // which proven code grows
assert_eq!(message.body, [5, 6, 7]);
```

- **It has nothing to hide**, so anyone can make one, and rust2 can make it a record in each language. It derives `Clone`, `Debug`, `PartialEq`, `Eq` and `Hash` where its fields allow that. If Rattle's type has one of these that it doesn't derive, Rust's lacks it, as a derived one could answer differently.
- **Any other struct stays opaque.** If all its fields are `pub`, its doc comment says why.
- **Rust has the fields in Rattle's order** if it can lay out each as MIR does, and would still drop them in the order of the source. Then a `&T`, a `&mut [T]` and a `Vec<T>` need no conversion, and the build checks the size and each offset. Any other struct crosses as an enum does.

Rattle **proved** the MIR behind these functions, for any value of these types. That the values cross intact is only **tested**: [the same operations](generated/boundary/tests/crossing.rs) from safe Rust and in Rattle's interpreter agree on [its inputs](rattle/boundary/mir/cases.txt), on each target [below](#what-is-tested).

### Types of other crates

```rust
let weight = boundary::weighed(1_200)?; // a `parcel::Weight`, whose invariant `parcel` declares
boundary::price(weight);
```

- **The crate that declares a type says what it is**: its fields, its docs, and whether it has an invariant or a destructor.
- **It is one type in each generated crate that uses it.** Two generated crates each have their own, which Rust doesn't mix. [A library of several crates](#a-library-of-several-crates) is one generated crate, so there they share it.
- **An alias stands for the type behind it**, as Rattle's compiler resolves it, also if it takes arguments: `Result<Route>` of [`aliases.rt`](rattle/boundary/src/aliases.rt) is a `Result<Route, (u16, bool)>` in Rust. So does a callback that takes one. What we refuse of a type, we refuse behind an alias too, by its own name: `Raw` there is a `*const u8`.
- **Refused, by name:** a type of a crate that a [stand-in](#stand-ins) replaces, one with generic arguments, one that its crate doesn't make public, and two types with one name in one generated crate.

### Names and docs

- **A parameter keeps its name**, since Python and TypeScript show it. One without a plain name is refused: a pattern, `_`, `__` or `r#type`.
- **A name that another language reserves gets changed by rust2**, never by `mir2rs`. TypeScript has `isWhole` for `is_whole`. C and Python put `_` behind a reserved word.
- **Doc comments go along**, on functions, types, fields and variants. Code in them is marked as text, since it is Rattle's and Rust would run it as a test. A line on what Rattle proved follows.
- **[The package](#the-package-of-a-crate) says which functions end**, with `is_total` for each that `#[total]` or its crate's `#![total]` has Rattle prove. That is false for one that only ends under a condition (`total_if`), or that is `#[partial]`. The function's doc comment in Rust says it too.

### Owned types

`Drop` in Rust calls the destructor that Rattle proved, which also drops what the value holds:

```rust
let vault = boundary::Vault::new(); // a `Mutex<Vec<u64>>` in Rattle
std::thread::scope(|scope| {
    for amount in 0..4 {
        let vault = &vault;
        scope.spawn(move || vault.deposit(amount)); // it is `Sync`
    }
}); // `vault` is freed at the end of its scope
```

| Claim | How we know |
|---|---|
| A destructor and each method have no undefined behavior, on any value that proven code made | **Proven** by Rattle, about their MIR |
| Forgetting a value is safe | Rattle's own `forget` is a safe function of any type, so its proofs allow that |
| A type is `Send` or `Sync` where Rust says so | By Rattle's compiler, from the type's fields. An `unsafe impl` of it is **proven**. A type that gets neither from there has neither in Rust |
| `mirtext` copies that, and what each reference leads to, from [the compiler's file](rattle/mirtext/src/checked.rt), and `mir2rs` writes the right wrapper | **Tested**: the same operations [from safe Rust](generated/boundary/tests/owned.rs) and in Rattle's interpreter agree on [its inputs](rattle/boundary/mir/cases.txt), with threads, and for leaks and double frees |

### Stand-ins

A crate can use another that only its proof needs in Rattle. [`boundary`](rattle/boundary/snek.toml) is proven with [`rattle/clock`](rattle/clock) and [`rattle/codec`](rattle/codec), and runs with [`stand-ins`](stand-ins/src/lib.rs): `kio`'s clock, and Rust that works on buffers, as a cipher or a compressor does. [`kuic_connection`](#a-connection-for-rust) takes its TLS that way.

```rust
pub fn write_hex(bytes: &[u8], out: &mut [u8]) -> Result<usize, usize>
```

A stand-in takes numbers, `bool`, `&[u8]`, `&mut [u8]`, `String`, and arrays, tuples, `Vec`, `Option` and `Result` of what isn't a slice. It gives the same but a slice, as nothing says how long that lives. A pointer, a float or a type of a crate is refused by name. **The proof trusts the Rattle crate's contracts**, so what the Rust does is only tested.

## What is tested

**Each export has recorded calls**, which any language can replay without Rattle. A script, such as [`boundary`'s](rattle/boundary/src/calls.rt), calls them in Rattle's interpreter, and [`calls.txt`](rattle/boundary/mir/calls.txt) has each call on a line, with what it took and gave:

```json
{"call":"Journal::push","args":[{"object":"journal"},65],"result":null}
{"call":"reverse","args":["010203"],"result":null,"after":["030201"]}
```

[`calls.rt`](rattle/record/src/calls.rt) says how each value is written. The tests of the Rust [compile the same script](generated/boundary/tests/calls.rs) and compare line by line, so a failure names the call. `calls` in a crate's `snek.toml` turns this on, for twelve crates so far, and then `just mir` and `just ci` refuse an export that neither a line nor an `interpreted` script calls. Most have only a call or a few, for which they answer the same: the whole scripts below cover far more inputs.

| | `sum`, `tally` | `boundary`, with and without owned types | `kongest` | Wire codecs | Rattle's first programs |
|---|---|---|---|---|---|
| In debug, where `rustc` checks for undefined behavior | [All cases](#recorded-cases) | All | All | All | 26 |
| In release | All | All | All | All | 26 |
| AddressSanitizer, also for leaks | All | All | All | All | 26 |
| Miri, also for leaks | [Some](#which-cases-miri-runs) | Some | Some | Some | |
| wasm32 | Refused, as it is pinned to x86-64 | All, in wasmtime | All, in wasmtime | All, in wasmtime | 26, only compiled |
| armv7, with debug checks | Refused, as above | All, in QEMU | All, in QEMU | All, in QEMU | |
| aarch64 Linux, by hand, in debug | | All | All | | |

`just ci` runs all columns but the last, except for Miri, which needs a nightly Rust, and aarch64, which needs such a host (`just on azure-arm ci`). [A Mac](#on-a-mac) runs most of it too. On x86-64 Linux it also has Rattle prove what changed. Git has only [the hash of each crate's MIR](rattle/boundary/mir/rpkg.sha256), and [each crate's build](generated/build.rs) translates the MIR with that hash, which other hosts [fetch](#mir-for-hosts-without-rattle).

`snek test` runs these targets. **It doesn't try again what passed before on the same host with the same Rust, tests, tools and flags.** So an edit of one crate tests that crate and those that use it, and one of `mir2rs` those whose Rust it changes. An edit of [the code that decides what passes](snek/src/tester/passes.rs) tests all again.

- **What shows that a key lacks nothing**: for each pass, no list that rustc leaves of the files that it read may have one of ours that the key lacks, and the Rust that the build wrote has to be, byte for byte, what the key is of.
- **What else fails**: a target that no `snek.toml` has, a crate of which no test ran, `spike` if it builds for 32 bits, and a target that you name and this host can't run. A crate that no `snek.toml` names is tested on every target but those for threads and vector registers, and only built for 32 bits.
- **To run less**: `just test slab --target asan,armv7` tests one crate on two targets, and `RATTLE2_NO_CACHE=1` takes no earlier pass. `rattle/snek.sh test --target asan -- test -p slab` runs Cargo with your own arguments as that target does.
- **While you edit**: `just check-changed`, `just prove-changed`, `just clippy` and `just fmt-check` take only what isn't as on `origin/main`, and not what uses it. `just test-fast`, `just emit`, `just tv`, `just wasmgc-test`, `just snek-ffi-c`, `just snek-ffi-libraries` and `just ffi-test` take names. None of them stands in for `just ci`.
- **`--target interp`** has Rattle's interpreter give again the answers that these tests compare with, as `snek prove --check` does in `just ci`.

**`just miri` skips what passed before in the same way**, for each crate by its Rust, its tests and what they read, the crates below it, Miri's version and the flags. Miri interprets x86-64 on every host, as it lacks NEON's shifts, so it never sees the code for NEON. Two targets have that instead: `neon`, and `debug` on an ARM64 host. A test that would take Miri hours has fewer cases there, as its `cfg!(miri)` or [the marks of its cases](#which-cases-miri-runs) say.

### Which tests run on 32 bits

On wasm32, in wasmtime, and on armv7, in QEMU, `just ci` **runs the tests of 11 crates**: `boundary`, `h264_transform`, `kongest`, `kuic_base`, `moq_auth`, `moq_mux_core`, `moq_mux_fmp4`, `moq_wire`, `rbsp`, `slab` and `wire_simd`. They reach what `mir2rs` writes differently there, or ship there. **All others only have to build there**, which shows that their layouts and constants fit, and not what they answer. `just test qmux --target wasm32,armv7` still runs the tests of any crate that you name.

**Debug, wasm32 and armv7 take few random inputs**, as `snek test` sets `SNEK_SMOKE` when it compiles these tests. They still take every recorded one. Release, AddressSanitizer and each set of vector registers have all random inputs, and the last two the debug checks too. So has `cargo test` by itself.

### Recorded cases

Each program that Rattle's interpreter runs has one file of cases, such as [`moq_wire`'s](rattle/moq_wire/mir/cases.txt), with a line for each: the function, its input as hexadecimal, and what it answers. The tests of the Rust, TypeScript (by rust2), WebAssembly, C, C++, Go and Python all read it.

```
lite_cases 010700 31 oracle miri
```

- **`oracle`** says that the answer is the original's, such as moq-net's. `just record moq_wire` writes it, and nothing else may. `just mir` has the interpreter answer the same input, and fails if it says anything else. `just ci` does so too on x86-64 Linux.
- **Without it**, the answer is the interpreter's own, which `just mir` writes and `just ci` checks. Hosts without Rattle replay both kinds.
- **A name that no function of the interpreter has**, such as `stream` in [`kodecs_h264`](rattle/kodecs_h264/mir/cases.txt), is of cases that only the original answered, for [a test by hand](generated/kodecs_h264/tests/kodecs.rs). What would take the interpreter hours has a name that ends in `_long`.

**`just record` picks the cases** by [`choose.py`](record/choose.py), for each function its own, from all inputs that a harness or a crate's `cases.py` has for any function. They reach each region and each side of each branch that all of those reach, in debug, once for each function that rustc makes of a generic one, in both a build with vector registers and one with `--cfg mir2rs_scalar`. It fails if they don't. It adds the shortest and the longest input, those marked `keep`, such as moq-net's fuzz regressions, and then some that run code another number of times, for up to 48 cases if the first need no more.

- **That the picked cases reach as much is measured, and not proven.** Two inputs through the same code can still differ in what they show. So a mistake can be one that only an input which was left out would show. `just parity` still compares millions of random inputs, which nothing picks.
- **What picking cost, measured once**: we planted 2,513 mistakes in the translated Rust of nine crates, such as `<=` for `<` or another constant. The 36,808 cases from before saw 955 of them, and the 1,268 picked ones 929, or 97%. Nearly all of the 26 others move a limit by one, which only an input right at the limit shows. Where this file counts the planted mistakes that recorded answers saw, that was with the cases from before.
- **What nothing checks** is that the cases still reach all code after an edit that adds some. Run `just record` for the crate then.
- **How it counts**: LLVM's counters, which it reads from the test program itself. For one input of each crate it compares them with `llvm-cov`, and fails if that counts anything otherwise.

### Which cases Miri runs

Miri runs those with `miri` at the end of their line, and **all other targets run every case**. `just record` marks them: those that reach the most code for their cost, until a function has cost about 90 seconds. Most functions reach all that their cases do in less. Some reach only a part, and `just record` prints how much.

- **"The same code" isn't all that Miri could see.** Two inputs through the same regions can differ to it in how a pointer is aligned, or in an offset at the end of a buffer. Code only for Miri, such as the condition variables in place of futexes, isn't counted either.
- **Tests of threads and of random schedules** have no such marks.

### On a Mac

`just ci` also passes on an ARM Mac. It names what it skips:

- **armv7, and NEON on Linux**: QEMU runs Linux programs only on Linux. The debug tests use the Mac's own NEON, and the crates are still built for armv7.
- **AVX2**, as on any ARM host, and so also the emulated CPUs [that lack it](#avx2-and-fma-in-a-build-for-any-x86-64).
- **Three contracts of [`native_udp`](rattle/native_udp/src/foreign.rt)**: the [C behind them](native/src/udp.c) needs Linux's `UDP_SEGMENT` and `UDP_GRO`.
- **AddressSanitizer in [Go](#go)**, which has none there. Go's tests run without it. The Go of [a library of several crates](#a-library-of-several-crates) isn't tested there.
- **A run that is killed as it unpacks a proof**: the test locks a FIFO, which macOS can't.
- **How many threads a futex wakes**: only Linux's own say it. The tests there run on the condition variables that [stand in for them](mir2rs-rt/src/rt.rs).

### Rattle's own tests

`just mir2rs-corpus` runs Rattle's `language`, `library` and `programs` tests through `mir2rs`, and random programs from its generator, 15 for each of 21 topics. `rustc` compiles each with debug assertions. Its status and all it writes have to be what [Rattle's interpreter](rattle/corpus/answers.py) gives with three seeds. This is **tested**, and proves nothing: the programs are compiled without their proofs.

| | Programs | The same | Refused by name | Skipped | Wrong |
|---|---|---|---|---|---|
| `language` | 157 | 133 | 24 | | 0 |
| `library` | 353 | 276 | 77 | | 0 |
| `programs` | 128 | 71 | 55 | 2 | 0 |
| Random | 315 | 254 | 56 | 5 | 0 |
| All | 953 | 734 | 212 | 7 | 0 |

- **The same**: for 6 of them the interpreter lacks a system call or takes too many steps. Those are compared with the status and output that Rattle's own test expects.
- **Refused**: 81 for spawning a thread, 58 for a system call, 38 for a coroutine and 35 for the rest. [`corpus.py`](rattle/corpus.py) lists every reason it allows, and fails on any other.
- **Skipped**: Rattle refuses five random programs, and two link C.
- **Files**: these are 714 of the 821 sources. The others are never run: they have to fail to compile, or are libraries that are only proven.

It found four bugs in `mir2rs`, all fixed, each with a [test](mir2rs/tests/runs.rs) or a [refusal](mir2rs/tests/refuse.rs):

- **Wrong answers**: a program's own `#[global_allocator]` was ignored, and Rust's used instead.
- **Endless work**: a type's name could double with each level, and a function could need a copy for each of endlessly many types. The first now has a bound, and the second is refused.
- **Refused for nothing**: a `dyn` whose code is written for each table that could be behind it, also calls what only some of them have. The others are now left out.

### Programs that others wrote

`just mir2rs-third-party` does the same with Rattle programs that neither we nor Anthropic wrote: [`rattle-http1`](https://github.com/mikekelly/rattle-http1), [`rattle-cat`](https://github.com/mikekelly/rattle-cat) and the ten repositories that it uses, each at [a pinned commit](rattle/corpus/third_party.tsv). They are MIT. None of their code is here, only some of [what their tests send](rattle/corpus/requests).

| | Programs | The same | Refused by name | Skipped | Wrong |
|---|---|---|---|---|---|
| As they are | 17 | 0 | 17 | 0 | 0 |
| With their input in constants | 14 | 14 | 0 | 0 | 0 |

- **As they are**, `mir2rs` runs none, because it translates only one system call, `write`. It stops 13 times at `read`, twice at the program's arguments, and once each at `close` and `getrandom`.
- **With their input in constants**, all 14 that read stdin give the interpreter's answers, with three seeds. [`patch.py`](rattle/corpus/patch.py) puts a module of ours in the place of `io::stdin()`, and changes nothing else but one use of `OsEntropy`. Their own code still parses each request and answers it. So `mir2rs` gets these right: HTTP/1.1, a TLS 1.3 handshake of both sides with data, X.509, JOSE, an ACME server, ML-DSA, ML-KEM, X25519, AES-GCM, SHA-2 and SHA-3.
- **The requests** are what the repositories' own tests sent. [`requests.py`](rattle/corpus/requests.py) takes a short and a middling one for each command and kind of answer, or one whole run of a program that keeps state. It leaves out the few that repeat an operation until the interpreter runs out of its 2 billion steps.
- **The other three** take arguments or the network, so they have no such copy.

It found no bug in `mir2rs`. It sees one that we plant: with `rotate_right` for `rotate_left`, SHA-3 and JOSE come out wrong. What the authors proved is about their MIR, and doesn't carry over to our Rust.

We don't trust these programs, or their `BUILD.bazel` files, which run as Python. So they are compiled, translated and run only in [the sandbox](rattle/sandbox.sh), with no network, home directory or credentials, and can't write to our proofs. Outside it, `git` fetches them and `patch.py` copies them, and neither runs any of their code. A verdict on them does trust their `BUILD.bazel` files, which run in the same process as [what writes it](rattle/corpus/prove.py).

## Cryptography in Rattle

Could a relay's TLS and token checks run on cryptography written in Rattle, with no axiom? [`rattle-cat`](https://github.com/mikekelly/rattle-cat) is the most complete there is, so we audited it at [the pinned commits](rattle/corpus/third_party.tsv).

- **TLS: no.** Calls to foreign cryptography stay. It has no QUIC, no browser could connect to it, it encrypts 80 to 230 times slower, and the time it takes depends on its secret keys.
- **Token checks: not yet, but this is where to start.** It has none of the algorithms or the format that moq's tokens use. A signature's check has no secret, though, so what Rattle can't prove about timing does no harm there.

### What its contracts say

`just third-party-prove` proves all 17 programs, and every crate that they use, with our pinned Rattle. Each gets a verdict for its executable at `-O3`. [It allows](rattle/corpus/prove.py) no axiom and no unproven module, and there is none. It refuses X25519 with an 18 for a 19 in one carry, and an axiom that nothing uses.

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

### What we tested

All of this ran on the executables that have a verdict:

- **Their own tests**: 69 of 69 pass (`just third-party-tests`), with NIST's vectors and handshakes with OpenSSL 3.5.5.
- **[Ours](parity/crypto/src)** (`just crypto-check`) share no code with theirs:
  - Wycheproof, from [its own repository](parity/crypto/fetch.sh): all 1,076 tests of X25519, HMAC-SHA-384 and 512 and ML-DSA-65, and the 66 of AES-GCM with a key, nonce and tag of the sizes that it takes.
  - 4,500 random inputs of X25519, SHA-2, HMAC and AES-GCM, and 25 keys of ML-DSA-65 with damaged signatures too. [`rind`](https://github.com/kixel-ai/rind) and [`aws-lc-rs`](https://github.com/aws/aws-lc-rs) give the same answers.
  - 150 JWS that we signed, damaged or wrote another way.
  - Handshakes with `rustls` in both directions, on `rind` and on `aws-lc`, with several records each way and a clean end. Rattle's client refuses a wrong name, an expired chain, a damaged certificate and a damaged record. Its server refuses a name that isn't its own, and `rustls` refuses an expired chain or a damaged record from it. Neither direction connects if `rustls` offers only X25519.

### What it costs

`just crypto-bench`, in µs on one core of an Intel Core Ultra 7 270K Plus. It is the CPU time of many operations, the least of 7 rounds, and other runs gave the same within 2%. [The benchmark](rattle/corpus/bench/src/main.rt) has a verdict too. A handshake is both sides, with `rustls` on `rind` and on `aws-lc`, and the same suite, keys and certificates.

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

### Timing, and a server's private keys

**[Rattle claims nothing about time](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) or side channels, so no proof here says that a secret can't leak.** A program can compute the right answer for every input and still give its key away by how long it takes, to a peer on the network or to another program on the same CPU.

- **We know of one such place.** AES looks up its S-box by secret bytes, in the key's expansion and in every block. That is the classic cache attack, and it exposes the traffic keys.
- **Elsewhere we don't know.** X25519 and SHA-2 have no branch or index that depends on a secret, but that is only how the source reads. Neither compiler promises to keep it so, and nobody checked the executables.
- **So don't give any of it a real server's private key.** The key of the certificate is the worst to lose, since whoever has it can pose as the server until the certificate ends.

### What would change this

**For TLS**, all of these:

- The CPU's instructions for AES and GCM in Rattle, with contracts. They fix both the speed and the known leak.
- Evidence about the executable's timing from outside Rattle, such as a check of its machine code for branches and addresses that depend on secrets, on each release.
- What browsers and QUIC need: a handshake without records, transport parameters, exporters, SHA-256 suites, header protection, ECDSA certificates and plain X25519.
- Keys that are erased, and an audit by someone else of the definitions against the standards.

Until then, [foreign calls](#foreign-calls) to `rustls` and `rind` are the way, and their contracts are axioms.

**For token checks**, much less: a proven check of ES256 or Ed25519, the compact form of a JWT, and JSON with numbers. ML-DSA-65 shows that the speed is fine, at 79 µs once for each session, and [`moq_auth`](#authorization) already has the paths. Tokens with a shared key, such as HS256, wait for the evidence about timing, as their check handles the secret itself.

## The comb filter

[`rattle/comb`](rattle/comb/src/main.rt) is the pitch filter of [`kodecs-opus`](https://github.com/moq-dev/kodecs/blob/6fd4959dda2f60ad68ff2d06033ee9b54bdd8178/kodecs-opus/src/safe/celt/comb.rs), whose indices depend on two pitch periods, an offset and a length. A caller checks those once, for all channels, and then the [generated Rust](generated/build.rs) checks only how long the slices are:

```rust
let fade = comb::fade(old, new, Some(Window::try_from(&weights[..])?));
let comb = comb::comb(fade, at, n).ok_or(TooShort)?; // both periods fit before `at`
comb::filter_in_place(&mut left, comb)?;             // fails only if a slice is too short
comb::filter_in_place(&mut right, comb)?;
```

**Proven**: every index is in bounds, nothing overflows, and both filters end. [The proof](rattle/comb/proofs/Invariants.antt) is one bound and one measure per loop, and Rattle's tactic does the rest. It says nothing about which samples come out.

**Tested**: the samples are the same bits as Rattle's interpreter gives on [recorded inputs](rattle/comb/mir/cases.txt) and as [`kodecs`' own source](generated/comb/tests/original.rs) gives on 9,000, of music, noise and any floats, [a few of them in debug](#which-tests-run-on-32-bits). Only which NaN it is may differ, as Rust leaves that open. That holds in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and in Miri for [some of the first](#which-cases-miri-runs) and a few of the others. Inside `kodecs-opus`, all of its tests pass, which compare it with C libopus bit for bit.

| [`swole`](generated/comb/kodecs.sh), against today's `kodecs-opus` | Instructions | Time |
|---|---|---|
| `kernel/comb_filter`, 20 ms into another slice | 14,887 to 8,343 (-44%) | 407 to 303 ns (-26%) |
| Decoding `celt-fb-stereo`, which filters in place | -0.5% | No change that we can measure |
| Encoding `celt-fb-stereo` | -0.7% | No change that we can measure |

With no bounds checks to stop at, LLVM filters four samples at a time, in both the cross-fade and the rest. The filter was under 2% of the decoder's instructions, and takes about 38% fewer.

## Kernels on vectors

[`rattle/h264_transform`](rattle/h264_transform/src/main.rt) has the SATD, the forward transform and the quantization of a 4x4 block from [`kodecs-h264`](https://github.com/moq-dev/kodecs/blob/df83e17e3e0e6193c0e7d907cd8e5b763989aae9/kodecs-h264/src/encode/transform.rs). [`rattle/wire_simd`](rattle/wire_simd/src/main.rt) reads runs of QUIC varints, and does the XOR with four repeating bytes that masks a WebSocket payload or a QUIC packet number. Only the payload is long enough for vectors. Each kernel is there twice, with `Simd<T, N>` and one element at a time. Those of H.264 also take four blocks side by side on `Simd<i16, 16>` (`satd16x4`, `forward16x4`, `quant16x4`), and `satd16x16` sums the cost of a macroblock, as `kodecs-h264` now does by hand.

| Claim | How we know |
|---|---|
| No kernel panics, overflows or reads out of bounds, and each ends (`#![never_panics]`, `#![total]`) | **Proven** |
| **SATD, transform and quantization give what [the matrices](rattle/h264_transform/specs/Lib.antt) say,** with vectors and without, and four at once, so all are equal. `satd16x16` is the sum over its 16 blocks | **Proven** |
| **A run of varints** has as many values as fit, each as `kuic_varint` [specifies it](#quic-base), and stops only at the end of either slice, with vectors and without | **Proven** ([`ReadsAll`](rattle/wire_simd/specs/Lib.antt)). The values after the run can be anything |
| **A mask** changes each byte by the right one of the key, with vectors and without | **Proven** (`masked`) |
| The Rust does what Rattle's interpreter does, on each set of registers | **Tested** on 192 and 254 inputs with SSE2, [AVX2 and FMA](#avx2-and-fma-in-a-build-for-any-x86-64), NEON in QEMU, `simd128` and loops, with debug checks. SSE2 also runs in release, AddressSanitizer and Miri, and the loops in Miri and on armv7 |
| It does what the original does | **Tested** against `kodecs-h264`'s source on 200,000 random blocks and 20,000 macroblocks, and against other varint and mask code on 50,000 runs and 2,000 lengths, [with fewer in debug and on 32 bits](#which-tests-run-on-32-bits). The RFCs' examples pass too |

**Rattle's proof says nothing about the instructions.** They are ours, and only tested.

A script that `just rs-bench` has replaced compared them with loops over the lanes (`--cfg mir2rs_scalar`), many of which LLVM still turns into vectors. Each is the median of five runs in turn, with their range. Both hosts also did other work, but the counts of instructions never changed. The rows of varints and of SATD of all 16 are from a later day, of the code as it is now. All are of a macroblock, which is 16 blocks, or of a run of 1,000 varints. "By hand" is the scalar source of `kodecs-h264` that we ported, or, for all 16 and for both steps, what [replaced it](https://github.com/moq-dev/kodecs/pull/456), which picks AVX2 as it runs. For varints it is the usual `match` on the length, and for the mask [tungstenite](https://github.com/snapview/tungstenite-rs)'s.

| x86-64, Ryzen 9 9950X, ns | Loops | SSE2 | Loops, AVX2 | AVX2 | By hand |
|---|---:|---:|---:|---:|---:|
| SATD, a block at a time | 152 (151–155) | 62 (62–63) | 93 (93–150) | 56 (56–57) | 180 (177–182) |
| SATD, 4 blocks | 161 (160–164) | 43 (42–60) | 33 (32–54) | 18.4 (18.3–18.4) | |
| SATD, all 16 | 89 (87–139) | 28 (25–35) | 42 (41–47) | 10.4 (10–10.5) | 12.5 (12.2–14) |
| Transform, a block at a time | 210 (208–212) | 70 (70–71) | 99 (97–100) | 70 (69–71) | 160 (160–161) |
| Transform, 4 blocks | 96 (96–98) | 32 (31–34) | 55 (54–56) | 18.8 (18.6–19) | |
| Quantization, a block at a time | 187 (183–190) | 111 (110–114) | 122 (121–126) | 85 (85–97) | 195 (189–198) |
| Quantization, 4 blocks | 187 (186–190) | 104 (104–106) | 63 (63–102) | 49 (49–50) | |
| Both steps, a block at a time | 529 (521–594) | 267 (264–271) | 278 (269–435) | 190 (189–191) | |
| Both steps, 4 blocks | 299 (295–305) | 156 (154–156) | 131 (131–136) | 90 (89–136) | 185 (182–193) |
| Varints, all of one byte | 477 (462–486) | 120 (114–203) | 324 (321–327) | 92 (91–93) | 423 (420–433) |
| Varints, 95% of one byte | 485 (482–691) | 196 (190–205) | 542 (336–575) | 179 (176–184) | 554 (540–703) |
| Varints, half of one byte | 591 (585–883) | 386 (381–486) | 530 (525–570) | 382 (379–385) | 634 (610–715) |
| Mask of 1,200 bytes | 16.7 (16.7–16.8) | 15 (14.5–25.4) | 13.2 (13–13.3) | 12.8 (12.7–13.1) | 15.5 (13–24) |

| | ARM64, Neoverse-V3, ns: loops | NEON | By hand | wasm32, in wasmtime, cycles: loops | `simd128` | By hand |
|---|---:|---:|---:|---:|---:|---:|
| SATD, a block at a time | 187 (187–192) | 80 | 187 (186–187) | 1,577 (1,577–1,591) | 1,364 (1,343–1,370) | 1,399 (1,384–1,402) |
| SATD, 4 blocks | 190 (190–191) | 56 | | 1,018 (999–1,030) | 420 (408–424) | |
| SATD, all 16 | 159 (158–159) | 49.5 (49–50.5) | 46.8 (46.5–47.5) | 2,377 (2,186–2,434) | 196 (194–197) | 227 (225–232) |
| Transform, a block at a time | 190 | 99 | 217 (216–217) | 1,417 (1,408–1,452) | 1,459 (1,450–1,465) | 1,426 (1,415–1,446) |
| Transform, 4 blocks | 190 | 67 (66–67) | | 1,007 (967–1,080) | 495 (484–508) | |
| Quantization, a block at a time | 264 | 175 (123–209) | 245 (245–249) | 1,553 (1,544–1,558) | 573 (565–593) | 1,574 (1,534–1,601) |
| Quantization, 4 blocks | 309 | 130 (130–131) | | 1,520 (1,504–1,568) | 448 (437–454) | |
| Both steps, a block at a time | 553 (552–554) | 245 (245–251) | | 3,077 (3,065–3,177) | 2,654 (2,629–2,656) | |
| Both steps, 4 blocks | 503 (503–504) | 206 | 362 (362–367) | 2,847 (2,828–3,243) | 1,242 (1,075–1,261) | 2,632 (2,592–2,815) |
| Varints, all of one byte | 217 (215–218) | 170 (170–171) | 478 (478–603) | 2,334 (2,269–2,703) | 1,136 (1,131–1,233) | 3,856 (3,178–6,746) |
| Varints, 95% of one byte | 365 (364–373) | 263 (261–271) | 481 (481–482) | 3,180 (2,909–4,500) | 2,901 (1,917–3,806) | 7,691 (5,337–8,256) |
| Varints, half of one byte | 817 (806–821) | 788 (778–828) | 901 (884–902) | 5,887 (4,754–8,301) | 4,044 (4,018–4,059) | 6,223 (5,774–6,657) |
| Mask of 1,200 bytes | 28.5 (28.2–28.6) | 26.5 (26.5–26.6) | 19.4 | 2,188 (1,991–2,206) | 143 (135–148) | 88 (75–91) |

| Instructions | SSE2 | By hand | AVX2 | By hand | NEON | By hand | `simd128` | By hand |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| SATD, a block at a time | 1,796 | 6,356 | 1,588 | 5,556 | 1,165 | 4,285 | 4,105 | 8,554 |
| SATD, 4 blocks | 906 | | 486 | | 596 | | 1,480 | |
| SATD, all 16 | 745 | 536 | 242 | 534 | 405 | 552 | 1,013 | 1,324 |
| Transform, a block at a time | 2,111 | 5,020 | 1,982 | 4,972 | 1,518 | 3,911 | 4,187 | 7,771 |
| Transform, 4 blocks | 978 | | 502 | | 643 | | 1,640 | |
| Quantization, a block at a time | 2,640 | 4,902 | 1,760 | 4,786 | 1,498 | 5,066 | 2,914 | 8,840 |
| Quantization, 4 blocks | 2,213 | | 1,205 | | 1,090 | | 2,407 | |
| Both steps, a block at a time | 4,625 | | 3,634 | | 2,926 | | 6,825 | |
| Both steps, 4 blocks | 3,270 | 3,782 | 1,669 | 3,556 | 1,682 | 3,231 | 4,254 | 12,175 |
| Varints, all of one byte | 4,433 | 15,021 | 3,048 | 15,021 | 3,042 | 13,018 | 9,382 | 24,025 |
| Varints, 95% of one byte | 7,551 | 15,347 | 6,522 | 15,347 | 6,342 | 13,355 | 14,698 | 24,820 |
| Varints, half of one byte | 14,334 | 18,340 | 14,017 | 18,340 | 12,846 | 16,511 | 29,679 | 32,960 |
| Mask of 1,200 bytes | 421 | 400 | 255 | 180 | 473 | 316 | 1,223 | 689 |

`just rs-bench h264_transform wire_simd` counts the instructions of ours and of those by hand, and `--wall` takes the time.

- **Four blocks at once keep up with `kodecs-h264`,** but for some SATDs. Both steps together take from about half to 84% of its time. SATD takes 83% of its time in a build for AVX2, 86% of its cycles on wasm32, and 1.06 times as long on ARM64. A build for any x86-64 [picks AVX2 as it runs](#avx2-and-fma-in-a-build-for-any-x86-64), and is as fast but for that.
- **Checked numbers are what wasm32 pays for.** Rattle proved `core` for 64 bits, so on 32 `mir2rs` checks arithmetic, and will until there is a proof. LLVM leaves more small functions with checks in them as calls, and their vectors then go through memory. `satd16x16` is `#[inline]`, so where the caller's strides are constants, as in this benchmark, LLVM folds most checks, and it takes 1,013 instructions, not 1,745. With strides that LLVM can't see, it takes 1,512, still 14% more than by hand (1,325), and by a noisier measure about 13% more cycles.
- **The transform of one block is no faster than a loop on `simd128`.** It runs half the instructions, but wasmtime stores some arguments of each call as 4 bytes and loads them as 8, for which the CPU waits, in the loops too. With four blocks at once there are a quarter of the calls, and it takes half the time of the loops.
- **Varints of mixed lengths** beat the code by hand on each target. Any eight fit in 64 bytes, so where that many are left, one check of the bytes is enough for all eight. Each is then a tree of two branches on its first byte and a load of 1, 2, 4 or 8 bytes, whose tag is masked off, not subtracted, as a subtraction is checked on 32 bits. Before, it was a chain of three branches, which LLVM unrolled, and half of one byte took 1,161 ns on ARM64.
- **At 95% of one byte, x86-64 paid for that.** The new loop runs 6 to 10% fewer instructions than the one before, but took 7 to 15% more cycles in this benchmark on a quiet core. ARM64 took 22% fewer.

**Why some lost to the loops**, as they did before:

- **AVX2 waited for its own stores.** LLVM stored 32 bytes as the two halves they came from, and the caller then loaded all of them, which a CPU can't forward: 25 times for a macroblock's transform. `mir2rs` now keeps what a shuffle gives in one register, with an `asm!` of no instructions. LLVM doesn't unroll a loop with an `asm!`, so nothing else has one but a cast that widens on AVX2.
- **wasm has no shift by a different amount for each lane,** and LLVM makes such shifts from a multiplication by powers of two, one lane at a time. It also stored some vectors lane by lane. An instruction that changes nothing hides both from it.
- **NEON had too many instructions, not slow ones.** The Neoverse-V3 ran two vector instructions in a cycle, and eight varints took 19, to look at their lengths and widen them to 64 bits. A table lookup for each register does it now, and a multiplication gathers the eight top bits. LLVM also added moves that change nothing to shuffles of pairs and fours of lanes, so `mir2rs` picks the instruction itself where each register takes turns from two others.

### A start code, and the low-level helpers

Two loops gained from Rattle's less known helpers. [`rattle/rbsp`](rattle/rbsp/src/start_code.rt) searches for `0 0 1`, which starts each unit of H.264 and H.265. `kodecs_h264`, `kodecs_h265` and `moq_mux_core` [all find their units by it](#whole-streams). [`rattle/loudness`](rattle/loudness/src/levels.rt) has the decibels and gains that [moq-audio's compressor](https://github.com/moq-dev/moq/blob/da3c0153f2554a0b0aa4e2e6bf4fc0e09675f284/rs/moq-audio/src/filter/dynamics.rs#L174) works out for each sample. Nothing calls that one yet, and it is only worth it on a CPU with FMA.

| Claim | How we know |
|---|---|
| Neither panics, overflows or reads out of bounds, and both end | **Proven** |
| **`find` gives the first place where `0 0 1` begins,** or `None` if there is none | **Proven** ([`IsFirstCode`](rattle/rbsp/specs/Lib.antt)) |
| Each logarithm and power is one of the two floats around the true value | **Proven** in Rattle's `core`. We prove nothing of the product around it |
| The Rust does what Rattle's interpreter does | **Tested** on 88 and 39 inputs, against `memchr` on 100,000 random buffers, [fewer in debug and on 32 bits](#which-tests-run-on-32-bits), and against `f64` maths on 2,000 lengths. The search runs on wasm32, armv7 and each set of vector registers too, and `loudness` only on 64-bit hosts |

Instructions, and the median time of five runs, on a shared Xeon 6973P-C. "Loop" is what `moq_mux_core` had, and moq calls [`memchr`](https://github.com/BurntSushi/memchr), which picks AVX2 as it runs:

| | SSE2 | AVX2 | AVX2 and FMA | By hand, in a build for any x86-64 |
|---|---:|---:|---:|---:|
| Start code after 30,000 bytes | 23,534, 1,476 ns | 13,229, 1,165 ns | the same | loop: 110,375, 6,631 ns; `memchr`: 9,817, 899 ns |
| After 1,200 bytes | 1,034, 75 ns | 629, 59 ns | the same | loop: 4,463, 291 ns; `memchr`: 805, 70 ns |
| After 24 bytes | 124, 7 ns | 126, 8 ns | the same | loop: 129, 8 ns; `memchr`: 316, 38 ns |
| None in 30,000 bytes of 1 | 23,523, 1,757 ns | 13,218, 1,102 ns | the same | loop: 130,036, 8,608 ns; `memchr`: 9,774, 942 ns |
| Decibels of 480 samples | 65,319, 10,640 ns | 60,821, 10,912 ns | **3,418, 406 ns** | `log10`: 29,456, 2,376 ns |
| Gains of 480 levels | 43,416, 7,922 ns | 41,774, 7,971 ns | **2,491, 235 ns** | `powf`: 36,536, 3,534 ns |

- **`*_faithful` needs FMA.** Without it each `mul_add` of a lane is a call to libm, which is 2 to 4 times slower than `log10` and `powf` themselves. A build for any x86-64 [picks it as it runs](#avx2-and-fma-in-a-build-for-any-x86-64), so only a CPU without it has the slow ones.
- **ARM64 always has it.** There the default build takes 884 ns for the decibels and 559 ns for the gains, against 4,608 ns and 4,081 ns with musl's `log10` and `powf`, on Azure's Neoverse V3. The start code after 30,000 bytes takes 2,641 ns, the loop 6,316 ns, and `memchr` 1,486 ns.
- **No 32-bit target can build it, wasm32 included.** Rattle proves its MIR for 64 bits, where `core`'s `*_faithful` on lanes uses `usize::MAX`. `mir2rs` refuses a number that doesn't fit, so a browser can't have these loops.
- **An `asm fn` gained nothing.** [The same search in AVX2 by hand](https://github.com/kixel-ai/rattle2/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/rattle/start_code_asm/src/main.rt) is **proven** to meet the contract of the `Simd` one. It runs 12 instructions for 32 places and not 16, but takes 1,275 ns for 30,000 bytes, and `Simd` 1,150 ns in the same executable. Native Rattle assumes AVX2 and FMA, so its `Simd` has both already. Rattle also can't write a program with an `asm fn` to a file of MIR, so `just prove` fails on it.
- **`find_byte` alone is a trap.** A search for each 1 takes 21,920 instructions for the 30,000 random bytes, but 779,994 if all are 1, which is 6 times the loop's.

[The guide](rattle/GUIDE.md#cores-low-level-helpers) says which of the other helpers are worth it. `just rs-bench rbsp loudness --wall` repeats its last two columns, but for picking the registers, and [an older commit](https://github.com/kixel-ai/rattle2/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/generated/kernels/benches/helpers.rs) has the experiments that we didn't keep.

#### Whole streams

Both readers had a loop over bytes that skips three at a time: `split` in `rbsp`, and `next_unit` in `moq_mux_core`. Cycles of the search for each 100 of that loop, to read all units of a stream:

| | SSE2 | AVX2 | ARM64 | `simd128` | wasm32 without it |
|---|---:|---:|---:|---:|---:|
| **`split`**, a keyframe of 60,000 bytes | 25 | 22 | 73 | 29 | 218 |
| A frame of 1,200 bytes | 35 | 36 | 80 | 38 | 222 |
| Frames of 20 to 275 bytes, each after a delimiter | 65 | 64 | 94 | 59 | 174 |
| Units of 1 to 4 bytes | 67 | 68 | 120 | 76 | 144 |
| Units of 1 byte | 221 | 225 | 313 | 166 | 313 |
| 30,000 bytes of `0 0 1` | 64 | 73 | 91 | 99 | 109 |
| 30,000 bytes of `0 0 2` | 33 | 26 | 76 | 27 | 244 |
| 30,000 bytes of 1 | 13 | 12 | 42 | 30 | 196 |
| **`next_unit`**, a keyframe of 60,000 bytes | 19 | 12 | 10 | 18 | 144 |
| A frame of 1,200 bytes | 25 | 25 | 12 | 31 | 155 |
| Frames of 20 to 275 bytes, each after a delimiter | 66 | 64 | 28 | 45 | 139 |
| Units of 1 to 4 bytes | 88 | 90 | 141 | 65 | 121 |
| Units of 1 byte | 319 | 337 | 197 | 188 | 368 |
| 30,000 bytes of `0 0 1` | 91 | 80 | 126 | 213 | 422 |
| 30,000 bytes of `0 0 2` | 19 | 12 | 10 | 19 | 160 |
| 30,000 bytes of 1 | 20 | 15 | 42 | 18 | 148 |

Medians of three runs in turn, by `perf`, on a shared Core Ultra 7 270K, with wasm32 in wasmtime, and on a shared Neoverse V3. Cycles varied by up to half from run to run, and instructions by almost none.

- **False starts are the search's best case.** It tests 32 places for the same price whatever is in them, so no bytes without a code cost more than others. A peer's worst is many units: in 30,000 bytes, 10,000 empty ones take `next_unit` 80,000 to 470,000 cycles with vectors, from 0.8 to 2.1 times the loop's.
- **Many tiny units in a row are where the loop wins,** most when all are alike: the CPU then guesses each branch of the loop right, but has to wait for the place that the vectors give. That is about 26 cycles more for a unit at most. A real stream has one or two of those for each frame, so it stays without a loop of its own.
- **`split` looks at the front first,** since each unit but the first is right behind its code. Without that it took twice the cycles on small units.
- **Without vector registers it loses:** 1.4 to 2.2 times the loop's cycles on frames on wasm32, and we didn't time armv7. So [the .wasm for browsers](#other-languages) has `simd128` on. Another build for wasm32 needs `-Ctarget-feature=+simd128`, until [`mir2rs` can call a loop there](https://github.com/kixel-ai/rattle2/issues/239).
- **To compare only the third byte first** takes up to half off the cycles on frames with registers. But it takes 10 to 34% more on frames of 20 to 275 bytes, about a third more for `split` on small units on ARM64, and nearly twice as many without registers. So each block compares all three.

`just rs-bench rbsp` counts the instructions of both readers beside that loop on five such streams. Both gave the same answers as before on 4 million random ones, once. kodecs' own streams of H.264 take 2 to 14% fewer instructions to parse.

### AVX2 and FMA in a build for any x86-64

With `avx2 = true` in the `[rs]` of [a crate's `snek.toml`](#a-crates-snektoml), `mir2rs` writes each export that reaches a vector or a `mul_add` twice, with all that it calls: once for the build's own registers, and once with `#[target_feature(enable = "avx2,fma")]`. The export picks one at each call, and callers change nothing. A build that has AVX2 and FMA already, any other architecture and `--cfg mir2rs_scalar` have no second copy and no choice. An export that takes a callback keeps the build's own registers.

| Claim | How we know |
|---|---|
| Both copies give what Rattle's interpreter gives, bit for bit | **Tested** on the recorded inputs of all six crates that opt in, with both copies in one build, in debug, release and AddressSanitizer. The tests switch by `allow_avx2`, which only their Cargo feature `sets` exports |
| A CPU without AVX2, or with AVX2 and no FMA, never reaches the second copy | **Tested** on the same inputs in QEMU, as `qemu64` and as Haswell without FMA (`--target no-avx2,no-fma`), which stop at any such instruction |
| The second copy has the instructions, and the first has none of them | **Tested** by [reading the assembly](mir2rs/tests/sets.rs) of `rbsp` and `loudness` |

Instructions on a Ryzen 9 9950X, by `just rs-bench`:

| | SSE2, before | Picked as it runs | Built for AVX2 and FMA | By hand |
|---|---:|---:|---:|---:|
| SATD, a block at a time | 1,803 | 1,659 | 1,596 | 6,363 |
| SATD, all 16 | 885 | 360 | 336 | 552 |
| Transform, a block at a time | 2,121 | 2,089 | 1,993 | 4,756 |
| Transform, 4 blocks | 990 | 590 | 515 | 4,756 |
| Quantization, a block at a time | 2,680 | 1,849 | 1,802 | 4,962 |
| Quantization, 4 blocks | 2,273 | 1,409 | 1,232 | 4,962 |
| Both steps, 4 blocks | 3,380 | 2,008 | 1,672 | 3,792 |
| Varints, all of one byte | 4,545 | 3,312 | 3,297 | 15,039 |
| Varints, half of one byte | 17,441 | 17,623 | 17,309 | 18,358 |
| Mask of 1,200 bytes | 438 | 280 | 271 | 418 |
| Mask of 4 bytes | 69 | 81 | 72 | 62 |
| Start code after 30,000 bytes | 23,534 | 13,236 | 13,229 | 9,817 |
| Start code after 24 bytes | 124 | 133 | 126 | 316 |
| All units of a keyframe of 60,000 bytes | 47,357 | 22,966 | | |
| All units of frames of 20 to 275 bytes | 250,217 | 178,114 | | |
| Decibels of 480 samples | 65,263 | 3,491 | 3,297 | 29,456 |
| Gains of 480 levels | 43,418 | 2,501 | 2,492 | 36,536 |

- **The choice takes 7 to 12 instructions a call**, which is all that a call of a few bytes notices. It is one load of a byte that the first call sets.
- **The four-block kernels stay up to 20% behind a build for AVX2** in instructions. Each call takes a few hundred bytes, which the caller, still compiled for SSE2, copies 16 at a time. The rest is within 5%, but for the two shortest inputs.
- **It isn't the default, since it costs size.** The code grows from 278 to 593 bytes (the search in `rbsp`), 14,348 to 18,188 (`loudness`), 11,759 to 16,317 (`h264_transform`) 2,610 to 4,781 (`wire_simd`), and 53,028 to 63,860 (`moq_mux_core`, for the search in it). Of 50 crates 27 reach a vector, 19 of them only as they compare slices, look for a byte that isn't ASCII, or take a cube root. There it grew `moq_wire` from 616 to 1,155 KB and took 1.9 times as long to compile, and most of moq's benchmarks got slower, by up to 3.9%.
- **`kodecs_h264` and `kodecs_h265` don't opt in.** Their parser is one export, so the search in it would double all of it: from 84 to 167 KB for H.264, which also takes 1.4 times as long to compile. The search itself halves on a keyframe, but we estimate that a whole parse gains no more than 2.5%.
- **What only the first copy calls stays small** because the copies share no function. When they shared those without a vector, LLVM no longer inlined them, and the varints took a fifth more instructions in both.

## Ranges

[`rattle/rangemap`](rattle/rangemap) has the `RangeSet`, `RangeMap`, `RangeInclusiveSet` and `RangeInclusiveMap` that moq uses from Rust's [`rangemap`](https://github.com/jeffparsons/rangemap), written in Rattle over one `BTreeMap`. Its keys are `u64`, as moq's are, and its values are anything with `Eq`.

| | How we know |
|---|---|
| **Each key has the value it should** after `insert`, `remove` and `clear`, up to `Eq`, and `get`, `contains` and `overlaps` tell which | **Proven** ([`map.rt`](rattle/rangemap/src/map.rt), [`set.rt`](rattle/rangemap/src/set.rt)) |
| **Ranges are sorted and disjoint, and two that touch have different values** ([`Sorted`, `Disjoint`, `NonAdjacent`](rattle/rangemap/specs/Ranges.antt)) | **Proven**, as an invariant of the type |
| **`gaps` gives the keys with no value,** in order, and no two gaps touch. `iter` and `overlapping` give the ranges in order, from either end | **Proven** ([`Queries.antt`](rattle/rangemap/specs/Queries.antt)) |
| No operation panics or overflows, also at `u64::MAX`, and each ends. `==`, `extend` and `from_iter` are only proven not to panic of themselves | **Proven** |
| What `extend` and `from_iter` leave in the map | **Tested** |
| The Rust that we translate it to does what Rattle's interpreter does | **Tested** on [its inputs](rattle/rangemap/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri |
| It answers as Rust's `rangemap` 1.10 does | **Tested** on the same inputs and on [3,000 random ones](generated/rangemap/tests/cases.rs) of up to 200 operations each, 200 of them in debug |

The goals hold for a 32-bit and a 64-bit `usize`, but `core`'s proof is only about 64 bits.

It differs from Rust's `rangemap` in what it does with an empty range, which has no keys: Rust's panics. It gives ranges by value, and has no `union`, `intersection` or `into_iter`, which moq doesn't use. Rattle crates use it directly. `mir2rs` exports no type parameters, so [`generated/rangemap`](generated/rangemap) has only the test cases for Rust to call, and a Rust user would need a concrete wrapper first.

**For any `BTreeMap`:** [`one_sided.rt`](rattle/rangemap/src/one_sided.rt) finds the entry at a key, or next to it, with a contract that says which, and for `before_mut` also what writing to it does to the map. [Its lemmas](rattle/rangemap/specs/Lemmas/OneSided.antt) also say that `range(k..)`, `range(..=k)` and `range_mut(..k)` never panic, though `auto` proved that by itself wherever we tried.

## QUIC base

[`rattle/kuic_base`](rattle/kuic_base) and [`rattle/kuic_varint`](rattle/kuic_varint) are the bottom layer of `kuic`, moq's QUIC stack, at [`2e5af74`](https://github.com/moq-dev/moq/tree/2e5af74809cea837435169bdcf2351b4b88d3d07/rs/kuic): its two sets of ranges, and below them its varints and the primitives of its wire. Crates that only read or write numbers use `kuic_varint` alone, so an edit to a set proves none of them again. `kuic_base` is the program that Rust calls, with both. [KUIC_PORTING.md](rattle/KUIC_PORTING.md) has the plan for the rest.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever the bytes and ranges, and all but formatting always ends (`#![never_panics]`, `#[total]`) | **Proven** |
| **A value reads back as it was written, in the fewest bytes,** and bytes start with at most one value ([`Codec`](rattle/kuic_varint/src/coding.rt), [`unique`](rattle/kuic_varint/lemmas/Varints.antt)). A varint is below 2^62 and takes at most 8 bytes | **Proven** |
| **`insert` and `remove` are union and difference,** and return whether anything changed. `contains`, `len`, `min`, `max`, `pop_min`, `iter` and `overlapping` answer for those numbers | **Proven** ([`Inserts`, `Removes`](rattle/kuic_base/specs/Sets.antt)) |
| **Ranges are in order, not empty, and have a gap between any two** (`Apart`). So both sets have the same ranges for the same numbers ([`same`](rattle/kuic_base/lemmas/Ranges.antt)) | **Proven**, as an invariant of both types |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](rattle/kuic_base/mir/cases.txt) in debug, release, AddressSanitizer, wasm32 and armv7, and by `just parity kuic_base` on 2 million random inputs of each kind |

**It differs from `kuic` inside, not in its answers.** The array finds the ranges that change by two binary searches and moves the others once, where `kuic` merges one at a time. The tree is [`rangemap`](#ranges)'s, and like `kuic`'s needs no heap until it has a second range. A decoder reads from a `&[u8]`, not any `bytes::Buf`. `elts` isn't ported, nor `VarInt::from_u64_unchecked`. [`plain.rt`](rattle/kuic_base/src/plain.rt) is what Rust can call: both sets, as `Offsets` and `Packets`, and varints as numbers. That it ends and doesn't panic is **proven**. That it answers as the types below it is only **tested**, by its recorded calls.

**A varint is loaded in one piece,** of 1, 2, 4 or 8 bytes. That took 18% off the instructions of our recorded varints, 8% off those of [`kuic_wire`](rattle/kuic_wire)'s written frames, 3% off its frames and parameters that are read, and under 1.5% off all else that uses it. Nothing took more. We haven't compared speeds with `kuic`.

## QUIC buffers

[`rattle/kuic_buffer`](rattle/kuic_buffer) is what `kuic` keeps of each stream, for one owner, on [`rattle/slab_store`](#slabs). [`assembler.rt`](rattle/kuic_buffer/src/assembler.rt) puts what a peer sends back in order, and [`send_buffer.rt`](rattle/kuic_buffer/src/send_buffer.rt) keeps what the peer doesn't have yet and says what to send next. Neither does IO.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer sends, and every method always ends (`#![never_panics]`, `#[total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **`insert` adds exactly the bytes that are new** and in the window, and changes no other. What comes twice counts once. If it is beyond the window, nothing changes | **Proven**, for each offset ([`stored`](rattle/kuic_buffer/specs/State.antt)) |
| **`read` gives the next bytes in order,** moves by as many, and stops only at a gap, the end of a piece or page, or `max`. `read_into` does the same into a reader's own buffer, leaves what is after them as it was, and stops only at a gap or once that is full | **Proven** (`Reads`) |
| **`buffered` is exactly how many bytes came** and weren't read, each once, and at most the window | **Proven** (`counted`) |
| **The send buffer has every byte from `acked` to `offset`,** with no gap, and `ack` frees only what it covers | **Proven** (`Tiles`) |
| **A range is sent again only if it was lost** and the peer lacks it, what is lost stays until it is sent, and a frame's bytes, offset and length fit in the space that its caller gives, if that is 16 bytes at least. The caller leaves room for the type and the stream's ID | **Proven** |
| **What comes after a gap is in pages of 1 KiB,** each of which has a byte that wasn't read, and which together cover at most the window and the rest of a page at each end. Both hold between any two calls | **Proven** ([`Used`](rattle/kuic_buffer/specs/State.antt), and `bounded` of [`Assembler`](rattle/kuic_buffer/src/assembler.rt)) |
| **A frame costs its own bytes** and a look-up for each page of them, whatever gaps a peer left and however far ahead it writes | **Measured** below. Rattle proves nothing about time |
| What an assembler keeps of a peer's bytes takes at most the window, an eighth of it for bits, and a few pages and slabs, not counting its list of pieces and its map of pages. A single byte after a gap takes a page of 1,160 bytes. A send buffer has no window, and keeps what its caller wrote, in slabs that are each as large as the stream so far, from 64 bytes to 4 KiB. Either keeps, once a stream was read or acknowledged to its end, one slab at most, and an assembler none after `clear`. A page is freed with its last byte, and a slab too, but for the one that the next bytes go to | **Tested** on [frames that a peer could pick](kuic_buffer/tests/buffers.rs) |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](rattle/kuic_buffer/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on [some of them](#which-cases-miri-runs) in Miri, and by `just parity kuic_buffer` on 500,000 random inputs of each kind |
| [`rattle-kuic-buffer`](kuic_buffer), the same in safe Rust with `Range` and `Bytes` | **Tested** against [plain maps](kuic_buffer/tests/buffers.rs), also in Miri, with no leak. It forbids `unsafe` |

**It differs from `kuic` inside.**

- **Pages.** Both have pages of 1 KiB with a bit for each byte in a `BTreeMap`, and pieces for what comes in order. Ours also counts each page's bytes, so it knows when the last is gone. Bytes go behind the pieces only while there is no page.
- **What comes twice.** The first byte that came for an offset stays in ours, and a later one can replace it in `kuic`. That matters only for a peer that breaks QUIC.
- **Limits.** `Assembler::new` takes the window, and `insert` refuses what is beyond it. `kuic` relies on its caller for both. `ack` and `retransmit` also ignore what wasn't sent.
- **Copies.** Both copy each byte that came out of its datagram, and out of the buffer on a read. The send buffer copies what is written into slabs, where `kuic` keeps the writer's `Bytes`. `read` allocates for each piece or page, and `read_into` only now and then for its list of free slabs, which doubles and is kept.

### What the buffers cost

`just rs-bench kuic_buffer` counts instructions, and takes CPU time with `--wall`. Both run the translation beside `kuic`'s own [`assembler.rs`](https://github.com/moq-dev/moq/blob/8c6d16d6522c4128c6835174b9a6ac52c4a9b2f8/rs/kuic/src/connection/assembler.rs) and `send_buffer.rs`. All of this is measured, and none of it proven. "Before" is the port when it kept a cell of `Option<u8>` for each offset once there were 2,048 pieces. Instructions are `swole sim`'s. Times are on a shared Ryzen 9 9950X without LTO, the least of three runs, as some took twice as long.

| 64 frames of 1,200 bytes | `kuic` | Before | Now |
|---|---:|---:|---:|
| In order, each copied to the reader's buffer, window of 64 KiB, 4 MiB or 16 MiB | 56,866, 2.03 µs | 44,909 | **44,461, 1.74 µs** |
| In order, each taken as `Bytes`, 64 KiB or 4 MiB | 44,514, 1.59 µs | 68,194 | 68,386, 2.29 µs |
| The same, 16 MiB | 44,514, 1.58 µs | 71,650 | 71,842, 2.54 µs |
| The first is lost and comes last | 208,878, 5.52 µs | 111,904 | **160,334, 6.83 µs** |
| Shuffled | 209,979, 5.61 µs | 141,342 | **175,868, 7.70 µs** |
| Sent and acknowledged, a tenth of it lost, from writes of 16 KiB | 73,090, 3.08 µs | 197,550 | 197,475, 4.51 µs |
| The same, from writes of 200 bytes | 141,057, 9.85 µs | 235,727 | 235,656, 6.37 µs |

| A window of 4 MiB with gaps | `kuic` | Before | Now |
|---|---:|---:|---:|
| 4,200 frames of 1 byte, every other one first | 770,592, 26.1 µs | 1,107,128 | 856,347, 27.3 µs |
| Of 600 bytes | 8,655,842, 451 µs | 138,320,992 | **6,044,642, 522 µs** |
| 1 byte at the far end after 2,049 gaps, and a `truncate` | 1,000, 33 ns | 67,109,012 | 1,114, 31 ns |

- **A reader that keeps up** costs a fifth less than in `kuic`, whatever the window, if it calls `read_into`. `read` allocates for each packet, which takes 3 instructions more than before.
- **A gap that closes soon** costs up to 43% more instructions than before, as pages zero and count what pieces only list. A [whole stream](#quic-streams) with 1 packet in 10 lost takes 15% more for each packet, and still 7% less than `kuic`'s.
- **What waits for an acknowledgement** fills several slabs, and all but one are freed and zeroed again each time. To keep more would cost memory on each idle stream.

## QUIC wire

Five crates on top of it read and write all that `kuic` puts in a datagram, but for the encryption, at [`08e77e1`](https://github.com/moq-dev/moq/tree/08e77e1a5f8dee13f6a28269257566b5fcecfb88/rs/kuic): [`kuic_fields`](rattle/kuic_fields), [`kuic_ack`](rattle/kuic_ack), [`kuic_frame`](rattle/kuic_frame), [`kuic_packet`](rattle/kuic_packet) and [`kuic_params`](rattle/kuic_params). They port `frame.rs`, `packet.rs`, `transport_parameters.rs` and `transport_error.rs`. [`kuic_wire`](rattle/kuic_wire) is the program that runs them, since Rattle only gives a program a verdict.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer sends (`#![never_panics]`) | **Proven** |
| **The parsers and writers always end** (`#[total]`), and each frame takes at least a byte. The program and its scripts aren't total | **Proven** |
| **What was checked once is never checked again:** to iterate over an ACK's ranges and times can't fail, by an [invariant](rattle/kuic_ack/src/blocks.rt) of its type | **Proven** |
| **ACK, STREAM, CRYPTO, MAX_DATA, MAX_STREAM_DATA and both kinds of CONNECTION_CLOSE are read as their bytes say** ([`Reads`](rattle/kuic_frame/specs), [`Frames::next`](rattle/kuic_frame/src/frame.rt)), and those are the bytes that are written ([`Written`](rattle/kuic_frame/lemmas/Written.antt)). A close whose reason is too long is cut to the space that there is | **Proven**, for ACKs without times |
| **Transport parameters read back as they were written,** in any order and with any reserved one among them, if they are legal, and are refused if they aren't ([`read`](rattle/kuic_params/src/params.rt)). Each getter and setter is for its own parameter | **Proven** |
| A header's parts are within its packet, and a header is [the bytes that its spec has](rattle/kuic_packet/specs). A packet number that is close enough to the expected one is found again | **Proven** |
| A header, and any other frame that has a writer, reads back as it was written. PING, HANDSHAKE_DONE, IMMEDIATE_ACK, PATH_CHALLENGE, PATH_RESPONSE, MAX_STREAMS and the three that say a limit blocks data or streams have none, as `kuic` writes them in its connection. Which error a peer's mistake gives, and how it is shown | **Tested** |
| What a key does. [`HeaderKey` and `PacketKey`](rattle/kuic_packet/src/crypto.rt) say what we ask of one, such as that it keeps a packet's length | Trusted. The tests' keys only mix bytes |
| No key encrypts two packets with one nonce | **Proven**, [as below](#the-key-that-seals), but for what a key does |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](rattle/kuic_wire/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on [some of them](#which-cases-miri-runs) in Miri, and by `just parity kuic_wire` on 2 million random inputs of each kind |

**It differs from `kuic` in shape, not in its answers:**

- It parses `&[u8]`, and a frame borrows its bytes. A header says where a packet's parts are, and whoever owns the datagram splits it.
- A close's reason stays bytes, where `kuic` replaces what isn't UTF-8.
- Transport parameters have a [getter and a setter](rattle/kuic_params/src/access.rt) each instead of a field. Inside is a table of 26 slots, so one proof covers reading and writing them all. That takes about 1.8 KB, a few times what `kuic`'s struct does, so it isn't `Copy`.
- `ResetToken` has no `==`. Comparing two in constant time is the crypto provider's job, as Rattle proves nothing about time.
- Two of `kuic`'s own parameters, `0x4ac07` and `0x4ac26`, have numbers that RFC 9000 reserves for ones of no meaning. `kuic` can pick them as its random one, though it practically never does, and then it can't read its own parameters. [`Reserved::new`](rattle/kuic_params/src/params.rt) can't.

Making an endpoint's own parameters from its settings isn't ported, nor are `kuic`'s `Debug`, type (`Frame::ty`) and `SIZE_BOUND`s of a frame, and `Display` of a close. We haven't compared speeds.

### The key that seals

An AEAD that gets one nonce twice under one key gives away what it hid, and lets others forge packets. QUIC's nonce is the key's IV, xored with the packet number ([RFC 9001, section 5.3](https://www.rfc-editor.org/rfc/rfc9001#section-5.3)), and with several paths also with the path's ID above it ([RFC 10069, section 2.4](https://www.rfc-editor.org/rfc/rfc10069#section-2.4)). So no path may use a number twice with one key, and none may start again once it is closed.

[`PacketKey`](rattle/kuic_packet/src/crypto.rt) has a ghost list of the path and number of each packet that it encrypted, and `encrypt` asks for a number above all that its path has in it. [`SealingKey`](rattle/kuic_seal/src/lib.rt) holds such a key:

```rust
let mut key = SealingKey::new(packet_key);                        // It sealed nothing yet.
key.seal(path, number, header, packet, &header_key);              // Owes that `number` is above all that `path` used.
key.update(SealingKey::new(next_phase));                          // The key before is gone.
key.retire();                                                     // Without this, it doesn't compile.
```

| | |
|---|---|
| **No two calls of `encrypt` on one key have the same nonce,** whatever the IV, in any order of calls that the contracts allow ([`NeverTwice`](rattle/kuic_seal/specs/Nonces.antt)). A call that writes nothing uses up its number too | **Proven**, as an invariant of `SealingKey` |
| A path's numbers may be skipped, as by a packet that was given up, but never go back. If its ID is opened again, it goes on above them | **Proven**, by what `seal` asks for |
| A path that closed seals nothing more | **Tested** only, as the key doesn't know which paths are open |
| No key phase seals with the key before, and none is copied, or lost without `retire` | **Proven**: `SealingKey` is linear, and `update` takes the old one's place |
| [Our nonce](rattle/kuic_seal/specs/Nonces.antt) is the one of the two RFCs | Written after them. The example in figure 3 of RFC 10069 comes out |
| An implementation of `PacketKey` calls its cipher once for each `encrypt`, with that path and number, and the cipher makes the nonce of them as the RFCs say | Trusted. For [`native_crypto`](#foreign-calls) that is `rustls` |
| No two `SealingKey`s have the same secret and IV | Trusted. Rattle doesn't see secrets, so whoever derives them has to |
| The AEAD hides and protects what it seals if no nonce comes twice | Trusted |

**This holds only as long as the caller is Rattle.** A contract is no check at run time, and Rust ignores ours. Rust can forget a key, which does no harm, but could also copy one that an export hands it, or call `encrypt` with an old number. So keep the key inside: `mir2rs` refuses a public linear type.

**It costs nothing.** The ghost list is gone in the Rust that we generate, where a `SealingKey` is as large as its key. To write and read back a short packet takes 6,642 instructions as before (Callgrind on a Xeon 6973P, with the tests' key), and no more through a `SealingKey`.

### The keys of a connection

[`kuic_keys`](rattle/kuic_keys) holds every key of a connection in one linear [`Keyring`](rattle/kuic_keys/src/keyring.rt), from the first Initial to the last key update. It ports `packet_crypto.rs` and the functions of `connection/mod.rs` that change keys, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic).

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
| **Only `seal` moves a key's numbers on.** No other call does, also none that installs, changes or drops keys ([`NoneNew`](rattle/kuic_keys/specs/State.antt)). So a connection keeps each path's counter above what every key used | **Proven**. [`sealing.rt`](rattle/kuic_recovery/src/sealing.rt) is a worked example, with paths that open and close |
| **No key seals more packets than its limit** | **Proven**, for the limit that the crypto provider gives |
| **Once more packets are forged than the limit allows, none opens** ([`Counts`](rattle/kuic_keys/specs/State.antt)) | **Proven**, for the limit of the last level that got its keys |
| **We follow the peer into a key phase only after its next key opened a packet** ([`Follows`](rattle/kuic_keys/specs/State.antt)) | **Proven** |
| **We start one only as [RFC 9001](https://www.rfc-editor.org/rfc/rfc9001#section-6.1) allows** ([`may_start`](rattle/kuic_keys/specs/State.antt)): the handshake is confirmed, the keys of the phase before are gone, and the peer acknowledged a packet at or after one that this phase's key sealed on that path ([`Answers`](rattle/kuic_keys/specs/State.antt)) | **Proven**, given that the caller passes on only ACKs of packets that it sent |
| No panic, overflow or read out of bounds, and every call ends | **Proven** |
| **Two endpoints keep reading each other** while both start key phases, over a network that loses, repeats and reorders packets, and neither takes the other's update for an error | **Tested** by [`klaw`](generated/kuic_recovery/tests/keys.rs) within its bounds, below |
| The same packets, answers, key phases and timers as `kuic`'s own functions | **Tested** by [`key_cases`](rattle/kuic_recovery/src/script.rt), [as below](#quic-recovery) |
| The limits are right for the cipher, [`OpenKey`](rattle/kuic_keys/src/open.rt) opens only what the peer sealed, and each new key has a secret of its own | Trusted to the crypto provider |

**`klaw` runs the translated keyring itself,** in five scenes of 64,348 to 205,657 states: up to three packets and two key phases from each side, on one path or two, where packets come twice, or later than the three probe timeouts after which the old keys go. It finds two planted mistakes: an update without an ACK, and old keys that are forgotten while their packets are under way.

A key that opens is a type of its own, which can't seal. Both sides of the comparison get only the key updates that the RFC allows, and [our own tests](generated/kuic_recovery/tests/keys.rs) check each refusal. We haven't compared speeds.

## QUIC IDs and settings

Three more crates hold the small parts that `kuic`'s recovery, connection and endpoint stand on, at [`813cb4c`](https://github.com/moq-dev/moq/tree/813cb4ca85355acf32abde8b81502b746869fc1c/rs/kuic): [`kuic_cids`](rattle/kuic_cids) ports `cid_queue.rs` and `cid_state.rs`, [`kuic_tokens`](rattle/kuic_tokens) `cid_generator.rs` and `token.rs`, and [`kuic_settings`](rattle/kuic_settings) `limits.rs`, `rate.rs` and the plain settings of `config/transport`. [`kuic_ids`](rattle/kuic_ids) is the program that runs them.

| | |
|---|---|
| **No panic, overflow or read out of bounds** (`#![never_panics]`), and every method ends (`#[total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **One of the peer's IDs is always in use** ([`CidQueue`](rattle/kuic_cids/src/queue.rt)), for any frame that `kuic_frame` lets through. The queue holds [exactly the IDs that came and weren't retired](rattle/kuic_cids/specs/Queue.antt), at most 5 | **Proven**, as an invariant of its type |
| **An ID of ours that was retired is never active again** ([`StaysRetired`](rattle/kuic_cids/specs/State.antt)). Those that the peer may still use and those on their way are at most as many as it allowed, plus one while that one's frame retires expired ones ([`Fits`](rattle/kuic_cids/specs/State.antt)), as RFC 9000 lets it | **Proven** |
| **A token reads back as it was written, and nothing else reads as one** ([`Token`](rattle/kuic_tokens/src/token.rt)). Any other bytes give none. [`IncomingToken::check`](rattle/kuic_tokens/src/incoming.rt) takes one only from its address and in its lifetime | **Proven**, given what a key promises |
| **A rate holds:** over any run of sends that [`Bucket::delay`](rattle/kuic_settings/src/rate.rt) let through at one rate, all their bytes are at most the rate times the time, plus one second's worth, or the last send if that is larger ([`bounded`](rattle/kuic_settings/lemmas/Bounds.antt)) | **Proven** |
| `validate` refuses exactly the settings that a peer would, and the defaults are valid | **Proven** |
| An ID that names a shard is accepted by the generator that made it. [SipHash-2-4](rattle/kuic_tokens/src/siphash.rt) is [its definition](rattle/kuic_tokens/specs) | **Proven** |
| That definition is the published one | **Tested** on [its 64 vectors](generated/kuic_ids/tests/siphash.rs) and against the [`siphasher`](https://crates.io/crates/siphasher) crate |
| What a key does. [`HandshakeTokenKey` and `HmacKey`](rattle/kuic_tokens/src/crypto.rt) say what we ask of one, such as that it opens what it sealed and nothing else | Trusted. The tests' keys only mix bytes |
| What the log of used tokens answers, and the rate over a change of it by `set_rate` | **Tested** |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](rattle/kuic_ids/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on [some of them](#which-cases-miri-runs) in Miri, and by `just parity kuic_ids` on 2 million random inputs of each kind |

**It differs from `kuic` in shape, not in its answers:**

- **Randomness and time are arguments.** The caller has to give secure bytes for tokens, reset keys and connection IDs. We prove nothing about them.
- `CidState` leaves out two branches of `kuic`'s that never run.
- `Bucket` counts what is missing instead of what is there, so it has no negative numbers.
- Comparing two reset tokens in constant time stays with the crypto provider.
- The old tag that `HashedConnectionIdGenerator` still knows is always the 64-bit one. On a 32-bit machine `kuic` computes another.

The congestion controller and `qlog` in a transport's settings aren't ported. We haven't compared speeds.

## QUIC recovery

Eight more crates know what a connection sent and received, and when it has to act, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds | Ports |
|---|---|---|
| [`kuic_numbers`](rattle/kuic_numbers) | Which packet numbers came, which to acknowledge, and which to send | `spaces.rs`, `receive_timestamps.rs` |
| [`kuic_resend`](rattle/kuic_resend) | The frames to send again | `spaces.rs` |
| [`kuic_sent`](rattle/kuic_sent) | The packets that wait for an answer, and what of them is in flight | `slots.rs`, `sent_packets.rs`, `paths.rs` |
| [`kuic_timing`](rattle/kuic_timing) | Timers, RTT, keep-alive, ACK frequency, counters and the phases of a connection | `timer.rs`, `paths.rs`, `keep_alive.rs`, `ack_frequency.rs`, `stats.rs`, `state.rs` |
| [`kuic_probe`](rattle/kuic_probe) | The searches for the MTU and for more bandwidth | `mtud.rs`, `bandwidth_probe.rs` |
| [`kuic_spaces`](rattle/kuic_spaces) | Packet number spaces, and the packets that count as lost | `spaces.rs`, `lost_packets.rs` |
| [`kuic_paths`](rattle/kuic_paths) | Paths, and the addresses that each was at | `paths.rs` |
| [`kuic_loss`](rattle/kuic_loss) | What an ACK, a loss and a timeout do to a path | `connection/mod.rs`, `packet_builder.rs` |

[`kuic_recovery`](rattle/kuic_recovery) is the program that runs the first seven, and [the keys](#the-keys-of-a-connection). `kuic_loss` is translated and compared with `kuic` as part of [the connection](#a-connection-for-rust).

| | |
|---|---|
| **No panic, overflow or read out of bounds** (`#![never_panics]`), and every method ends (`#[total]`), for a 32-bit and a 64-bit `usize`. The scripts aren't total. `kuic_loss` says so for any congestion controller that never panics | **Proven** |
| **A packet number is accepted at most once** over any run of packets ([`at_most_once`](rattle/kuic_numbers/lemmas/Once.antt)). One that is too old to tell is refused, and any other that didn't come is accepted ([`Inserts`](rattle/kuic_numbers/specs/Dedup.antt)) | **Proven** |
| **The numbers sent in a space only grow,** also with the ones that are skipped ([`grows`](rattle/kuic_numbers/lemmas/Growing.antt)) | **Proven** |
| **The bytes in flight are the sum over the packets that are tracked** ([`Outstanding`](rattle/kuic_sent/src/flight.rt)), for the address that a path is at and for the one before. That stays so when a packet is acknowledged or lost, keys are discarded, or the path moves, goes back or stays | **Proven**, as an invariant of its type |
| **Each packet that was sent leaves flight once, or is there still,** over any run of calls on a path, whether it's acknowledged, lost, given up or its keys go ([`each_once`](rattle/kuic_loss/lemmas/Once.antt)). The numbers have to grow, as those of [`SentNumbers`](rattle/kuic_numbers/src/filter.rt) do | **Proven** |
| **The timer of loss detection is set while a packet asks for an ACK,** after an ACK that is no error, a timeout, a packet that is sent, and keys that go ([`Armed`](rattle/kuic_loss/specs/Timer.antt)). [`Excused`](rattle/kuic_loss/specs/Timer.antt) names each exception: the connection is closed, the address isn't validated and got three times what came from it, 1-RTT until the handshake is confirmed, and packets that went to an address before | **Proven** |
| **Packets are found by their numbers** as in [a sorted list](rattle/kuic_sent/specs/Entries.antt), and the mask of each 64 [agrees with its slots](rattle/kuic_sent/specs/Slots.antt) | **Proven** |
| A path's packets are all dropped with it. A slot never drops its value, and to leak is safe, so only [one contract](rattle/kuic_sent/src/chunks.rt) says so | **Proven** for `Chunks::clear`, and **tested** with AddressSanitizer and Miri |
| The next deadline is the first one that is set. A connection's phase only moves forward, and it keeps its first reason to close | **Proven** |
| The MTU rises only when a probe is acknowledged, and no probe is larger than what the peer takes | **Proven** |
| Which packets an ACK is the first to acknowledge, and that one of a skipped number is an error ([`newly_acked`](rattle/kuic_spaces/src/numbers.rt)). What waits to be sent again. When a path asks for fewer ACKs | Only **tested**, as in the last row. No contract says what they do, only that they end and never panic |
| Which packets count as lost, what an ACK does to the round trip and tells the congestion controller, and to when that timer is set ([`kuic_loss`](rattle/kuic_loss)). No contract says that, only that each call ends | Neither: it follows `kuic` line by line, and what it decides is **not tested** yet |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** by 11 scripts, one of which follows `kuic`'s own tests, on [its recorded inputs](rattle/kuic_recovery/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on [some of them](#which-cases-miri-runs) in Miri, and by `just parity kuic_recovery` on 2 million random inputs of each kind |

The scripts reach every function of the first seven crates, but for the few that only `kuic_loss` calls.

No contract says that an ACK's timer is set again after an ACK, or that an ACK has the last packet of each range. Both are only **tested**, by the recorded scripts.

**It differs from `kuic` in shape, and in a few answers:**

- **What it takes from the connection is an argument** or a small trait: the streams, randomness, and comparing reset tokens in constant time.
- What is in flight is in `Outstanding`, with the packets that it counts, and not in each address. No caller can forget to subtract one.
- Where `kuic` asserts, as when it runs out of packet numbers, sequence numbers or generations, ours returns `None` or `false`.
- ACK frequency compares two delays in integers, and `kuic` with an `f32`. The scripts avoid delays where only the rounding decides.
- The scripts keep to what `kuic`'s connection does, such as to find losses from the oldest packet up. Late packets come in another order.
- `qlog`'s metrics, the route's hooks and what streams count of their credit aren't ported.

### What a packet costs

`just rs-bench kuic_recovery` counts the instructions of a steady flow, with those of the script around it, which is the same on both sides. This is measured, and not proven.

| Instructions for each packet | `kuic` | Ours | |
|---|---:|---:|---:|
| Sent and acknowledged, 10 in flight | 812 | 970 | +19% |
| The same, 1,000 in flight | 820 | 985 | +20% |
| The same, and one in 10 is lost. Each ACK is held against the hundreds that were lost before | 1,134 | 1,419 | +25% |
| The same as the second, without stream data | 780 | 809 | +4% |
| Received, with an ACK for every other one | 407 | 349 | -14% |

Without losses, nearly all of the difference is the stream frames of a packet. `kuic` keeps the first one inline, and ours are a `Vec`, which allocates. With losses, the script copies each ACK for `kuic`, and the 214 instructions of that are left out here. Ours has what reading the ACK costs.

## QUIC sending

Two crates make the datagrams of a path, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds | Ports |
|---|---|---|
| [`kuic_frames_out`](rattle/kuic_frames_out) | What goes in a packet, and what to send again if it's lost | `populate_packet` and the close, in `connection/mod.rs` |
| [`kuic_packets_out`](rattle/kuic_packets_out) | Packets from header to seal, how they share datagrams, and what holds them back | `transmit_on` and `packet_builder.rs` |

[`transmit`](rattle/kuic_packets_out/src/transmit.rt) fills a buffer for one address, and says which, how much went beyond the window, and whether the connection has to end:

```rust
let sent = transmit(&mut path, &mut ring, &ask, &mut sender, &mut out);
if let Some(it) = sent.transmit {
    socket.send(it.remote, &out, it.segment);
}
```

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`), and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any congestion controller, cipher and source of tokens that do so | **Proven** |
| **A datagram fits** ([`Goes`](rattle/kuic_packets_out/specs/Target.antt)): the path's MTU, or what the peer takes if it probes for a larger MTU. One to another address has 1,200 bytes at most | **Proven** |
| **An address that isn't validated gets at most 3 times what came from it** ([`Pays`](rattle/kuic_packets_out/specs/Address.antt)). That goes for the path's address, the one that it left, and any other that gets a PATH_RESPONSE, for which the datagram with the PATH_CHALLENGE counts | **Proven** |
| **Nothing goes in flight beyond the congestion window but by name.** After a call, no more bytes are in flight than before, or than the largest window that the controller gave, but for what [`Beyond`](rattle/kuic_packets_out/src/gate.rt) lists: loss probes, only where a space owes one, a keep-alive probe, only if one is owed, and ACKs that had to be padded | **Proven** |
| **A packet with frames counts as in flight,** under its number and with all its bytes ([`Held::send`](rattle/kuic_packets_out/src/open.rt)). Only a close and the probe of the address before aren't tracked, which you can read, but no contract says | **Proven** |
| **No key seals a number twice, and numbers only grow** ([`Moves`](rattle/kuic_packets_out/specs/Step.antt)), so a call adds to the history by which [each packet leaves flight once](#quic-recovery). The timer of loss detection stays right | **Proven** for each call, and for all that [a connection](#quic-connection) does between them |
| A packet has room for its tag and for the sample that hides its header, and a frame stays inside its packet | **Proven** |
| The peer can read each packet. An Initial and a PATH_CHALLENGE are padded, and each packet that asks for an ACK repeats the challenge until its answer, if it has room. A close goes at each level that the peer may read. What is due goes in the end, and nothing goes on for good | **Tested** by [`just kuic-packets`](rattle/kuic_packets.sh): [64 calls](rattle/kuic_packets_script/expected.txt) that we read one by one, in an unproved build and in Rattle's interpreter, and 240,000 calls on random connections, with toy keys |
| Which frame goes first, that the controller's `window()` is what it means by that, pacing, how many datagrams a call has, and which space goes when | No contract says so. The same script **tests** some of it |
| It sends what `kuic` sends, and so does the Rust that we translate it to | **Tested**, as part of [the connection](#a-connection-for-rust) |

**It differs from `kuic`,** and [a test for each](generated/kuic_connection/tests/endpoints/differences.rs) shows how:

- **An answer to another address goes alone,** before all that the path has to send. In `kuic` it follows what waits in the Initial and Handshake spaces, so the two can only differ until the handshake is confirmed, which ends both. An answer that has no room under that address's limit is dropped.
- **A fault keeps the datagrams that are ready.** `kuic` ends the call without them, as the connection ends too. A key with one seal left builds no packet, so that seal is there for the close.
- What went to the address before counts, and its PATH_CHALLENGE waits until the limit has room for it.
- An Initial or Handshake packet with nothing else to ask gets a PING too, so a probe always asks for an ACK. One with handshake data that waits to go again gets none.
- **A close needs a seal too.** `kuic` seals the closes of a 1-RTT key past the limit of its cipher.
- `qlog` and the counters that nothing reads yet aren't ported.

## QUIC receiving

[`kuic_packets_in`](rattle/kuic_packets_in) takes a datagram of a path apart: into packets, and each into frames. It ports `connection/mod.rs` from `handle_datagram` to where `process_payload` acts on a frame, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic). It is the first code to read what a stranger sends:

```rust
let (mut datagram, credit) = Datagram::new(&mut bytes);
'packets: while let Some(sealed) = datagram.next(&ids, grease) {
    let reader = Reader { session: &mut session, timers: &mut timers, kept: &mut kept };
    if let Step::Data(mut packet) = open(&mut path, &mut ring, &reading, reader, arrived, sealed) {
        while let Some(frame) = packet.next(&rules, &mut stats) {
            match frame {
                Ok(it) => act(it),
                Err(error) => { packet.give_up(); close(error); break 'packets; }
            }
        }
        let read = packet.finish(&mut path, context, max_ack_delay, None);
    }
}
credit.count(&mut path, &arrived, local, context, &frequency);
```

What comes back can't be ignored by accident. `Step` lists all that a packet may be. A packet that opened and the `Credit` of a datagram are linear, so the program compiles only if each is read to its end or given up by name, and counted. Handshake packets give a `HandshakeFrame`, which has no variant for a frame that isn't allowed there.

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`) on any bytes at all, and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any congestion controller and cipher that do so | **Proven** |
| **What no key opens changes nothing but the count for the integrity limit** ([`Judged`](rattle/kuic_packets_in/specs/Open.antt)). What is dropped for its address, its token or its header changes nothing at all. A client's packet without keys changes only what is kept | **Proven** |
| **No packet number is taken twice** ([`at_most_once`](rattle/kuic_packets_in/lemmas/Once.antt)), over any number of packets, whatever happens between them that forgets no number | **Proven** for `open`, and [no call of a connection](#quic-connection) forgets one |
| **What is kept is bounded:** 4 packets without keys and 16 of 1-RTT before the handshake ended, each of at most 65,535 bytes ([`Kept`](rattle/kuic_packets_in/src/kept.rt)). One that is kept comes back as it was, and in order | **Proven** |
| **Only the frames of [RFC 9000's table 3](https://www.rfc-editor.org/rfc/rfc9000#section-12.4) are read at each level** ([`in_handshake`](rattle/kuic_packets_in/specs/Frames.antt), [`may_send`](rattle/kuic_packets_in/specs/Frames.antt)), and in 1-RTT only those that this peer may send by its side and by what we told it. Each that is allowed is read as it was written | **Proven** |
| **A datagram counts once,** and to an address that isn't validated only if it came from there ([`Credit::count`](rattle/kuic_packets_in/src/datagram.rt)) | **Proven** |
| **A packet is acknowledged only once all its frames were read,** and then it waits for its ACK. If it asks for one, that is due at once in the handshake or after a CE mark, and else a timer runs. If it doesn't, no ACK is due, so ACKs aren't answered with ACKs ([`Hears`](rattle/kuic_packets_in/specs/Numbers.antt)). It can only go unacknowledged if 64 ranges of later packets are | **Proven**, up to the queue of ACKs. That [`transmit`](#quic-sending) sends them in time is tested |
| During the handshake, and from a peer that may not move, only packets from the path's address are read. No 1-RTT packet is before the handshake ended (RFC 9001, section 5.7). A server's Initials all need the token of the first. Packets without protection go only to a client in its handshake, as `Plain`, and change nothing | **Proven** |
| Two ends finish a handshake and deliver their streams while a stranger sends too, over a network that loses, repeats, reorders and damages datagrams | **Tested** by [`just kuic-packets`](rattle/kuic_packets.sh) on random connections, with toy keys, in an unproved build and, some of them, in Rattle's interpreter. It also reads [made-up packets](rattle/kuic_packets_script/expected.txt), with each frame at each level, that we checked one by one |
| The header is read right, and a key opens only what the peer sealed | [As for the wire](#quic-wire), and trusted to the crypto provider |
| It does what `kuic` does with the same packets, and so does the Rust that we translate it to | **Tested**, as part of [the connection](#a-connection-for-rust) |

**What a stranger or a peer can make it do** is bounded for each datagram:

| It sends | The bound |
|---|---|
| Many packets in one datagram | Each takes at least a byte, and `next` never sees one twice. **Proven** |
| Garbage that has to be decrypted | One key for each packet, or two while the phase before may still come. It's as much work as the datagram has bytes, and each counts to the integrity limit, which ends the connection. The limit is **proven** |
| Packets whose keys never come | 4 copies, only for a client in its handshake. **Proven** |
| 1-RTT packets before the handshake ended | 16 copies, only of what the peer's key opened. **Proven** |
| Many tiny frames | Each takes at least a byte, which is **proven**, and a run of PADDING is one |
| ACK ranges without end | At least 2 bytes each, read once as an iterator. Of the peer's packets we keep 64 ranges, and none is kept of its ACK here. **Proven** for the 64 |
| Many PATH_CHALLENGEs in a packet | Only the first counts bytes to its address, so the answers stay under 3 times what came. [`take_size`](rattle/kuic_packets_in/src/packet.rt) gives them once |

**It differs from `kuic`,** and [a test for each](generated/kuic_connection/tests/endpoints/differences.rs) shows how:

- **A server compares an Initial's token before it decrypts it,** and before the packet's number is taken.
- **A datagram counts to its address after its packets were read,** and not before, so one that moves the path counts there.
- **A packet is noted for its ACK after its frames were read,** and not before. One of the handshake that the connection drops, as its source ID is wrong, isn't acknowledged.
- A frame that isn't allowed is reported by the type that came, also for one of a family, such as `0x1d`.
- **All bytes of a datagram count to its address,** with those of 0-RTT packets and of what no one can read.
- **A client neither keeps nor answers a packet without keys** that comes from another address than its server's.
- A CE mark has a packet acknowledged at once only if that asks for an ACK, or two ends would answer each other's ACKs.
- The number of a server's first packet is taken like all others, so a copy of it isn't read again.
- `qlog` and 0-RTT aren't ported. 0-RTT packets are skipped.

## QUIC connection

Six crates are a connection, from its first datagram to its end, on one path or [several](#several-paths). They port the rest of `connection/mod.rs`, `route.rs` and `multipath.rs`, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds |
|---|---|
| [`kuic_life`](rattle/kuic_life) | When a connection ends, why, and how often it says so |
| [`kuic_handshake`](rattle/kuic_handshake) | What it asks of TLS, the peer's transport parameters, and the packets that no key protects |
| [`kuic_route`](rattle/kuic_route) | A path with its connection IDs: how its address is validated, and how it moves |
| [`kuic_core`](rattle/kuic_core) | The paths, the keys and the life together, with what always holds of them |
| [`kuic_multipath`](rattle/kuic_multipath) | What only several paths need: how one opens, has the data, and ends |
| [`kuic_conn`](rattle/kuic_conn) | The connection, with its streams, settings and events |

It does no IO. Its caller gives it datagrams and the time, and asks what to send and when to call again:

```rust
let mut it = Connection::new(start, config, session, random, tokens, controllers);
it.on_datagram(path, &mut bytes, arrived);
while let Some(sent) = it.transmit(now, 10, &mut out) {
    socket(sent.socket).send(sent.transmit.remote, &out, sent.transmit.segment);
}
if is_due(it.next_timeout(), now) {
    it.on_timeout(now);
}
while let Some(event) = it.next_event() { act(event) }
```

| | |
|---|---|
| **No panic, overflow or index out of bounds** (`#![never_panics]`) on any datagram, and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`, and any TLS session, cipher, congestion controller, and source of tokens and random numbers that do so | **Proven** |
| **A closed connection stays closed,** for the first reason. No call forgets a number of the peer's that came on any path, also once the path is gone, so with [`at_most_once`](rattle/kuic_packets_in/lemmas/Once.antt) it acts on no packet twice ([`Lasts`](rattle/kuic_core/specs/Calls.antt)) | **Proven** for each call |
| **Between any two calls** ([`Core`](rattle/kuic_core/src/core.rt)), of each path: its timer of loss detection is set whenever a packet may need a probe, no key sealed a number that it is still to send, and none of those is in flight. No two paths have the same number, and no key sealed anything for one that is still to be opened | **Proven** as invariants |
| **All that a path ever sent has a history** ([`history`](rattle/kuic_core/lemmas/Once.antt)): no number was sent twice, and each packet left flight once or is still in it | **Proven** |
| **Only a packet with a number that is new on its path, that a key opened, puts off the end of an idle connection,** or makes a closed one answer. The one Retry that a client takes also puts it off ([`Heard`](rattle/kuic_conn/specs/Steps.antt)) | **Proven** for each datagram |
| **Packets that no key protects** can end the handshake of a client that heard nothing of its server yet, with a Version Negotiation, or start it again, with a Retry. After that they change nothing ([`plain`](rattle/kuic_conn/src/shake.rt), [`Refuses` and `Retries`](rattle/kuic_handshake/specs/Plain.antt)) | **Proven**, up to who sent them, which nobody can tell |
| **What may end it:** a packet that a key opened ends it only by a fault, or by the peer's own close, and one that is dropped never does ([`Ends`](rattle/kuic_conn/specs/Steps.antt)) | **Proven** |
| **`next_timeout` is the first of all deadlines,** and `on_timeout` leaves none of the connection's own end due. That the streams name their deadline right isn't stated | **Proven** |
| **A closed connection that owes no close sends nothing.** It answers the 1st, 2nd, 4th, 8th packet and so on ([`Answers`](rattle/kuic_life/src/answers.rt)) | **Proven** |
| Two of them finish a handshake, move, change keys and IDs, deliver every byte of their streams, and close, over a network that loses, repeats, reorders and damages datagrams, while a stranger sends too | **Tested** by [`just kuic-packets`](rattle/kuic_packets.sh) with toy keys and a toy TLS, on 6,000 random pairs in an unproved build, and on fewer in Rattle's interpreter. [Scenes](rattle/kuic_packets_script/src/lives.rt) that we read one by one show the Retry, the Version Negotiation, the timeouts, the close and the reset |
| It gets on: a frame does what it says, an ACK or a handshake message goes out in time, and a lost packet is sent again | No contract says so. The same script **tests** it |
| It works with a real TLS, does what `kuic` does, and gets every byte across whatever is lost | **Tested** on the Rust that we translate it to, [below](#a-connection-for-rust) |

**Where the RFCs leave little room, it does this:**

- **A Version Negotiation counts only for a client that heard nothing else,** if both IDs are what it sent, and its list is whole, not empty, and lacks the client's version (RFC 9000, sections 6.2 and 17.2.1).
- **A Retry counts once,** only for a client, before any other packet of the server's, with another ID, a token, and the right tag (section 17.2.5). The numbers go on after it, and what went before counts as neither acknowledged nor lost (RFC 9002, section 6.3).
- **Each Initial and Handshake packet has to have the source ID of the first** (section 7.2). Another is dropped, and doesn't put off the end.
- **A packet of a datagram is dropped if it's to another ID than the first one** (section 12.2).
- **Closing** (section 10.2)**:** it answers only packets that a key opened, and starts to drain by the peer's close or its stateless reset. Either way it's over after three probe timeouts at most, and that deadline never moves. The peer's idle timeout doesn't shorten it. If the caller says that nothing reaches the peer, a handshake is over at once, and a connection goes on.
- **At the integrity limit of its keys** it closes with AEAD_LIMIT_REACHED (RFC 9001, section 6.6).

0-RTT and `qlog` aren't ported.

### Several paths

If both ends allow it with `max_paths`, a client opens more paths ([RFC 10069](https://www.rfc-editor.org/rfc/rfc10069)), each with IDs, packet numbers, a controller and timers of its own. One path at a time has the connection's data: the best that answers, is validated, and that neither end calls a backup. The others show that they are alive. A path that goes silent hands on what it has in flight, and one that stays so for the idle timeout is abandoned, unless none can take over.

- **[`Core`](rattle/kuic_core/src/core.rt) has one path in use,** and the others in a list. So all that is said of a path above is said once, of the one in use, and holds of the others as they were left. A connection with one path has an empty list, and nothing of [`kuic_multipath`](rattle/kuic_multipath) runs.
- **A path that the peer opens** is only there once a key opened its first packet. That is tried on a copy, so a forged one leaves no state and takes no random number.
- **A path's number is spent once** ([`Ledger`](rattle/kuic_core/src/ledger.rt)), so the nonces of a path that is gone never come again. **Proven.**
- **Which path has the data, and that another takes over,** is **tested** alone, [as below](#a-connection-for-rust), and no contract says it.

### A connection for Rust

[`kuic_connection`](rattle/kuic_connection) is what Rust calls: [one `Connection`](rattle/kuic_connection/src/edge.rt) with a type for each parameter, on the types of [a file of its own](rattle/kuic_connection/src/types.rt). It takes the time in nanoseconds, does no IO, and never calls back:

```rust
let mut it = Connection::new(start, &config, session, random, tokens)?;
it.receive(&mut bytes, arrived);
while let Some(event) = it.next_event() { act(event) }      // Give it IDs, route to them, keep a token.
while let Some(wake) = it.next_wake() { call_again(wake) }  // What "waits" gave nothing before.
while let Some(change) = it.next_change() { note(change) }  // With several paths, which one came or went.
while let Some(sent) = it.transmit(now, 10, &mut out) {
    socket(sent.socket).send(sent.remote, &out, sent.segment);
}
if it.next_timeout().is_some_and(|at| at <= now) { it.handle_timeout(now) }
```

- **Any TLS and cipher:** `session`, `random` and `tokens` are entries of [a table in Rust](stand-ins/src/provider.rs), whose traits have what RFC 9001 asks of TLS. Rattle knows them as numbers, through the [stand-in](#stand-ins) [`kuic_provider`](rattle/kuic_provider). What an entry does is trusted. If its code panics, the process ends, and so it does if an entry is asked after its end for what [a contract](rattle/kuic_provider/src/lib.rt) says never changes. The connection ends each entry once it needs it no more.
- **[`kuic_crypto`](rattle/kuic_crypto)** has those as the types that the crates above are generic over, beside [toys](rattle/kuic_crypto/src/toy.rt) that hide nothing. Only `Connection::insecure` takes the toys.
- **The controller** is one of BBR3, KBR and CUBIC, each [`kongest`'s](#inside-moq), or a fixed window for tests.
- **`max_paths`** allows several paths, if the peer does too. Then each datagram comes with the path that its ID was given for, and leaves by the socket that `open_path` named. A TLS session has to say that its keys take the path into the nonce (`Session::multipath`), or it is refused, as packets of two paths have the same numbers. With None there is only path 0.
- `time_threshold` can't be set, and an endpoint knows by itself when its TLS has the handshake's data.

| | |
|---|---|
| **No panic, overflow or index out of bounds,** whatever Rust calls and a peer sends, and each call ends | **Proven,** as for [the connection](#quic-connection), up to `mir2rs` and the table |
| The Rust answers as Rattle's interpreter and as `kuic` itself | **Tested** on [recorded scripts](rattle/kuic_connection/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |
| **It is in lockstep with `kuic`:** the same datagrams, timers, events, wakes, errors and counters, byte for byte | **Tested** by `just parity kuic_connection` on random scripts of two endpoints. Half of them go over the scripts' own network, and half over [`kuic`'s simulator](parity/kuic_connection/kuic/links.rs), with a queue, CE marks, losses, copies, jitter and MTUs. In half of them the ends allow several paths, which open, move, become a backup, fail and are abandoned, each on a link of its own. About 8 in 100 stop early, [as below](#how-the-two-are-compared) |
| **The handshake ends and every byte arrives,** in both directions, and both close | **Tested** by [`klaw`](generated/kuic_connection/tests/endpoints/model.rs) on each of 405,058 schedules in which the network loses, repeats or delays up to 3 of the first 20 datagrams, and on each of 214,280 in which one of two paths dies as well, with up to 2 of the first 32 datagrams harmed beside. It finds the planted mistake that what a timeout sends is lost, in both |
| It works with TLS 1.3 by `rustls`: a handshake, 300 kB each way over three key phases, a close, and a certificate that nobody trusts. No key is left in the table | **Tested** [once](generated/kuic_connection/tests/endpoints/tls.rs), on 64-bit hosts |

**The model found [a deadlock of `kuic`](https://github.com/moq-dev/moq/issues/13902),** which the port had too, and which no lockstep can see. If a ServerHello was lost and Handshake packets, which the client can't read without it, fill the window, it was never sent again. In ours a probe of the handshake has room for it.

It has no benchmark yet, so we don't know how fast it is beside `kuic`.

**It differs from `kuic`** beside [what sending](#quic-sending) and [receiving](#quic-receiving) do, and by [a test for each](generated/kuic_connection/tests/endpoints/differences.rs):

- **What is lost of a ServerHello goes with a probe of the handshake,** as above.
- **A closed connection answers the 1st, 2nd, 4th, 8th packet and so on** that a key opened, and nothing that none did.
- **It closes for three probe timeouts at most,** which the peer's idle timeout doesn't shorten.
- **`handle_unreachable` ends a handshake at once.** `kuic` has a fault for it.
- **A packet of a datagram is dropped if it's to another ID than the first one.**
- **A stateless reset has it drain** (RFC 9000, section 10.3.1), and a close in a Handshake packet is answered even if our side of the handshake ended.
- **A server ignores a Retry,** where `kuic` closed. One that a client drops doesn't put off the handshake's timeout, and one that it takes counts as no ACK of what went before.
- **We start a key phase only as RFC 9001, section 6.1, allows,** also if the application asks.
- **An ACK on any path lets the keys change,** if the packet is of this phase.
- **Nobody is woken for nothing:** not who waits for the end as the connection comes to allow several paths, and nobody by a HANDSHAKE_DONE that comes again.
- **The marks of an ACK count before its path takes the data back,** so we ask for no other ACKs by a window that is about to shrink.
- **The timer of loss detection** runs for what a server sent in 1-RTT as soon as the handshake ends. A datagram from another address doesn't touch it, and what validates an address sets it at once.

### How the two are compared

[`parity/kuic_connection`](parity/kuic_connection) compiles [the scripts](rattle/kuic_connection/src/script.rt) as Rust for both. On `kuic`'s side the same [`edge`](parity/kuic_connection/kuic/edge.rs) stands before `kuic`'s own connection, with the same toys for keys and random numbers. Each answer goes in one sum, so a run agrees only if all of it does.

- **[A patch](parity/kuic_connection/patch.sh) has `kuic` do most of the lists above our way,** each with its reason. So the comparison says nothing of those, and the tests of the lists do.
- **Three that a patch would have to rebuild stop a run by name:** an unreachable peer in the handshake, and a key with one seal left or none. Up to there both have to agree. Any other difference fails.
- `kuic`'s streams are of a later commit in one condition, and count [our slabs](parity/kuic_streams/kuic/slabs.rs), as [for the streams](#quic-streams).
- `cargo run -- find COUNT` there lists what differs by where, `reach` how many runs come to each kind of answer, and `explain INPUT` makes one shorter and shows both sides.

### An endpoint for Rust

[`kuic_endpoint`](rattle/kuic_endpoint) says which connection each datagram belongs to, and starts and ends connections. It is a port of `kuic`'s [`endpoint`](https://github.com/moq-dev/moq/blob/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic/src/endpoint.rs) with its settings and the token cache, and of `kuic-sock`'s [`demux` and `admission`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic-sock/src). It does no IO, and the caller keeps each [`Connection`](#a-connection-for-rust) by its number:

```rust
match endpoint.handle(&datagram, &arrived, wall, &mut out) {
    Taken::Nothing => {}
    Taken::Answer => socket.send(arrived.remote, &out),
    // The path that the ID was given for, or that the reset token is of.
    Taken::Connection(id, path) => links[id].receive(&mut datagram, Arrived { path, ..arrived }),
    Taken::Attempt(id) => {
        // Or `retry`, `refuse` or `ignore` it. `accept` says what the TLS session has to say, too.
        if let Ok((begun, first)) = endpoint.accept(id, now, &mut out) {
            let config = Config { max_paths: begun.max_paths, ..config };
            // The TLS session tells the peer of the same limits.
            let session = session(parameters(&config, &begun.says).expect("valid settings"));
            let made = Connection::new(begun.start, &config, session, random, tokens);
            // It receives what the client sent so far. If it can't start or fails at once, the attempt is over.
            if let Ok(it) = endpoint.join(id, made, first, &mut out) { links.insert(id, it); }
        }
        // For a client that was refused.
        if !out.is_empty() { socket.send(arrived.remote, &out) }
    }
}
// Then, and after each call to a connection. It gives and forgets the connection's IDs itself.
while let Some(event) = endpoint.next_event(id, &mut links[id], now) { … }
```

**Several paths:** set `max_paths` in the endpoint's `Settings`, and give each connection that of its `Begun`. Every path has IDs and a reset token of its own, so its ID alone says which path a datagram is for. The sockets are the caller's: what `transmit` gives leaves by its `socket`, which is the one that `open_path` named. That is [compared with `kuic`](#how-the-two-are-compared), and not proven.

| Crate | |
|---|---|
| [`kuic_tables`](rattle/kuic_tables) | Which owner a name leads to, what waits for attempts that nobody accepted, and the tokens that a client keeps |
| [`kuic_demux`](rattle/kuic_demux) | Whether a datagram of a shared socket is for QUIC, WebRTC or SRT, a queue that no source fills alone, and the end of a listener |
| [`kuic_endpoint`](rattle/kuic_endpoint) | What Rust calls, and the scripts |

| | |
|---|---|
| **No panic, overflow or index out of bounds** on any datagram or call, and each call ends, for a 32-bit and a 64-bit `usize` | **Proven,** up to `mir2rs` and [the table in Rust](stand-ins/src/provider.rs) |
| **A connection ID leads to at most one path of one connection,** and so does each other name: where a client's first packets went, the addresses of a peer without IDs, and a reset token ([`Valid`](rattle/kuic_tables/specs/Routes.antt)). `handle` gives a datagram to a connection with a path only by a name that leads to that path | **Proven** |
| **An ID that was retired leads to nobody,** unless the endpoint gives it out again, and nothing leads to a connection that ended, by any path. Nor does anything lead to a path beside path 0 that is gone. Path 0 has no ID and no reset token left then, but keeps what led there in the handshake until its connection ends. No path outlives its connection in the tables, and no number of a connection is used twice, so what comes late for an old one does nothing | **Proven** for `retire`, `forget_reset_token`, `end_path` and `end` |
| **Strangers can't fill a table:** the attempts, and what each and all of them keep, stay within the settings' limits ([`Bounded`](rattle/kuic_tables/specs/Attempts.antt)). An owner has 32 names at most, the token cache as many servers as it may, and the addresses that got a reset 256 slots. There are exactly as many owners as attempts, connections and their other paths, of which a connection has 255 at most, so only the attempts that the caller accepts and the connections that it dials can add more ([`Split`](rattle/kuic_tables/specs/Members.antt)) | **Proven** |
| **A source has at most an eighth of a queue,** so it takes eight to fill it, and a queue has at most as many items and sources as its capacity, since each item costs something ([`Shared`](rattle/kuic_demux/specs/Queues.antt)) | **Proven** |
| **No peer can pick keys that collide:** each table by a peer's key hashes with SipHash-2-4 and a random key. The keys of the unseeded tables are our own numbers, each below the count of those that we gave out | **Proven,** but for that the endpoint draws the seeds, which only the code says |
| It does what `kuic` and `kuic-sock` do: whom each datagram goes to, each byte that the endpoint sends, what a connection starts with, and what is kept | **Tested** by `just parity kuic_endpoint` on 300,000 random scripts each of the endpoint, the token cache, the demux and the listener's end. They have Retries and tokens that are old, forged, damaged or used twice, resets, IDs that run out, limits that are reached, and connections whose paths get, lose and share IDs and reset tokens |
| The Rust answers as Rattle's interpreter and those two | **Tested** on [146 recorded scripts](rattle/kuic_endpoint/mir/cases.txt) in debug, release and AddressSanitizer, for wasm32 and armv7, and on 67 of them in Miri |
| Several connections of two endpoints get their streams across, with every kind of ID, a Retry and tokens, over a network with noise in it. A server that restarts resets its old connections. With several paths, each leaves by its own socket, one that dies or is abandoned hands on to another, and one that is gone leaves nothing | **Tested** [with toys](generated/kuic_endpoint/tests/endpoints/main.rs), in Miri too, and [with `rustls`](generated/kuic_endpoint/tests/endpoints/tls.rs) on 64-bit hosts |

**What stays in Rust** is an entry of the table, a [`Keeper`](stand-ins/src/provider.rs): the keys of Initial packets and of tokens, HMAC-SHA-256 for the reset tokens, and the log of the tokens that were used, for which moq has `fastbloom`. Nothing is proven of those, of how long they take, or of the random numbers. The caller derives the keys from its secret.

**It differs from `kuic`:**

- **A connection without IDs that ends leaves the next one of its address alone.** In `kuic`, [the next one is never reached again](https://github.com/moq-dev/moq/issues/13967). [A test](generated/kuic_endpoint/tests/endpoints/main.rs) shows ours, and the comparison patches `kuic`.
- **`handle` costs a copy** of each datagram that starts an attempt or waits for one, since the caller's buffer isn't taken. A datagram for a connection isn't copied. A client's first packet is decrypted twice, once in a copy to see whether it is real, and once by its connection.
- **A path has 32 names at most,** and `new_ids` gives fewer at that limit. `kuic` counts on what the peer may ask for.
- **The caller accepts in two steps,** `accept` and `join`, so the endpoint is free while TLS starts.
- **No ID of ours is one that another client's first packets go to.** `kuic` may give out such an ID if its IDs are short, since after a Retry a client's packets go to an ID that it made up, and those would then reach the wrong connection. The comparison patches it.
- **An endpoint refuses `max_paths` without IDs** as it starts. `kuic` does so for a server, and for a client once it dials.
- **A queue refuses an item that costs nothing,** since it could hold any number of them. `kuic-sock` takes it.

There is no `qlog`, and no benchmark yet. The sockets, timers and tasks are the caller's.

## QMux

[`rattle/qmux`](rattle/qmux) is `kuic`'s `connection::mux`: QUIC's streams and datagrams, with credit, priorities, keep-alives and a close, over a transport that keeps the order, such as TCP or a WebSocket. It is a port of moq's [`mux`](https://github.com/moq-dev/moq/tree/4a2530cbbb32d9fbed86c218e14d5bc8bd34b8a0/rs/kuic/src/connection/mux) and [`streams`](https://github.com/moq-dev/moq/tree/4a2530cbbb32d9fbed86c218e14d5bc8bd34b8a0/rs/kuic/src/connection/streams), on drafts 00, 01 and 02. It does no IO, has one owner and takes the time as an argument:

```rust
let mut client = qmux::Endpoint::new(config, None, now)?;
loop {
    // The first is our parameters. No stream opens before the peer's arrive.
    while let Some(record) = client.transmit(now) {
        send(record);
        client.transmitted();
    }
    client.handle_record(&receive(), now);
    if let Ok(Some(stream)) = client.open(true, None, 0) {
        client.write(stream, b"hello");
    }
}
```

A call that has to wait gives `None` or `false`, and `next_wake` says later whom to call again. Five crates make it: [`qmux_wire`](rattle/qmux_wire) has the frames, parameters and timers, [`qmux_order`](rattle/qmux_order) says who goes next, [`qmux_half`](rattle/qmux_half) has each half of a stream and the credit, [`qmux_streams`](rattle/qmux_streams) all streams, and [`qmux_connection`](rattle/qmux_connection) the connection.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer or a caller does (`#![never_panics]`), and each call ends (`#[total]`) | **Proven** |
| **We never send more than the peer granted,** on a stream or on all of them, and what all sent is exactly what each did, those that closed included ([`Outbox`](rattle/qmux_half/src/outbox.rt), [`Outgoing`](rattle/qmux_half/src/outgoing.rt)) | **Proven** |
| **We never take more than we granted,** on a stream or on all of them. No credit is made up: what the peer may still send and what readers hold fit in the window, with what it is still over after it shrank. Credit counts as granted once we decide on it, before the peer hears ([`Inbox`](rattle/qmux_half/src/inbox.rt), [`Incoming`](rattle/qmux_half/src/incoming.rt)) | **Proven** |
| **A STREAM frame has as many bytes as it says** on drafts 01 and 02, and parameters and pings are read as they were written | **Proven** |
| **The first close wins.** After it a record, a timeout or another close changes nothing, `open`, `write` and `send_datagram` fail and change nothing, and `transmit` takes nothing more from a stream ([`Connection`](rattle/qmux_connection/src/connection.rt)) | **Proven** |
| How many streams may be open, who goes first, whom a call wakes, when it pings or times out, which stream is evicted, which error a peer's mistake gives, that nothing follows the reason of a close, and that draft-00 has each frame in a message of its own | **Tested** |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic` itself | **Tested** on [its recorded scripts](rattle/qmux/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity qmux` on 1 million random scripts of each kind: two endpoints joined, and one that gets any bytes |
| It passes [43 of moq's own tests](generated/qmux/tests/kuic.rs) of `mux`, golden bytes included | **Tested**, also in Miri |
| **Two endpoints go on together.** A writer without credit gets some, the reason of a close arrives, and both come to rest | **Tested** by [`klaw`](generated/qmux/tests/endpoints.rs), on every schedule of one stream of at most 3 bytes, a window of 1 or 2 and a transport with room for 1 or 2 records each way |

No proof about one endpoint says that two go on, so `klaw` also has to find two bugs in what drives them: one doesn't send the credit that a reader gave back, and one ends the transport before the reason of a close is out. Its states are the same if their endpoints answer the same to a list of questions. A test checks that such states go on alike, for one step.

**It found a bug of `kuic`,** [which ours has too](https://github.com/moq-dev/moq/issues/13449). If a full window arrives between two reads, the reader loses its stream, though it keeps up.

**It differs from `kuic`:**

- What a stream received is a plain queue of bytes, as QMux refuses what is out of order. Ours copies each byte into it.
- A send window counts the bytes that weren't acknowledged. `kuic` counts the memory that they keep alive, which our buffers don't share. The comparison has `kuic` count ours.
- A close's reason stays bytes, where `kuic` replaces what isn't UTF-8.
- To lease a stream again while a lease is out hands that one back unread, where `kuic` panics.
- A record that arrives wakes whoever waits to send, as it may ask for an answer or credit. `kuic` counts on one task that receives and then sends. The comparison wakes it too.
- An endpoint is also refused if its `max_record_size` is below what a peer takes. `kuic` only writes that down.
- Groups are numbers, and one that is closed is refused, where `kuic` has handles that closing takes.
- When it evicts, streams that tie go in order of their IDs, where `kuic` has the order of a hash map.
- To take back credit that a writer didn't use, ours builds the map of all such grants again, where `kuic` edits it in place. Both walk all of it. What a stream received is one `Vec`, so its growth now and then moves all that is queued in that stream.
- What only QUIC needs isn't there, as retransmission, limits on the rate, and to quiesce. [QUIC's streams](#quic-streams) have it.

The [web benchmarks](#straight-to-webassembly-gc) compare recorded QMux scripts in WasmGC and Rust wasm32. They also check and time scalar varints against `moq/js`.

## QUIC streams

[`rattle/kuic_streams`](rattle/kuic_streams) is the streams and datagrams of a QUIC connection, over a network that loses, repeats and reorders packets. It is a port of `kuic`'s [`streams`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/kuic/src/connection/streams) and [`datagram`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/kuic/src/connection/datagram.rs). It does no IO, has one owner and takes the time as an argument. [The connection around it](#quic-connection) has crates of its own.

| Crate | Holds |
|---|---|
| [`kuic_receive`](rattle/kuic_receive) | What the peer sends: each stream's bytes on [`kuic_buffer`](#quic-buffers)'s `Assembler`, the window, and a limit on the peer's rate |
| [`kuic_send`](rattle/kuic_send) | What we send: each stream's bytes until the peer has them, resets, and what ACKs tell |
| [`kuic_stream_state`](rattle/kuic_stream_state) | All streams with their control frames and datagrams, and the end of a session |
| [`kuic_streams`](rattle/kuic_streams) | What Rust calls, and the scripts |

It shares the order, the line of writers and the credit with [QMux](#qmux), in `qmux_order`, `qmux_half` and `qmux_streams`. Those are generic over what a transport keeps of a stream, so QMux has no `Assembler`.

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever a peer or a caller does (`#![never_panics]`), and each call ends (`#![total]`), for a 32-bit and a 64-bit `usize`. The two scripts end too | **Proven** |
| **A stream's reader gets each byte once and in order,** whatever the order of the frames, and however often one comes. It gets what came for that offset first, and stops only at a gap ([`Arriving`](rattle/kuic_receive/src/arriving.rt)) | **Proven**, for the bytes of one stream |
| **We never take more than we granted, nor send more than the peer did,** on a stream or on all of them | **Proven**, by [QMux's contracts](#qmux) |
| **A limit on the rate holds:** each time that all streams get credit, it ends at most as far ahead of what came as the peer earned by then ([`Flow`](rattle/kuic_receive/src/flow.rt)) | **Proven** |
| **No byte is forgotten:** one that was written, or lost, stays due until a frame has it, the peer acknowledges it or a reset cuts it off. Nothing new is skipped ([`Outgoing`](rattle/qmux_half/src/outgoing.rt)) | **Proven**, for the bytes of one stream |
| **A STREAM frame fits** in the space that it gets, if that is 16 bytes and its type and ID ([`Outbox`](rattle/qmux_half/src/outbox.rt)) | **Proven** |
| **The bytes that wait for an acknowledgement take at most the send window** and a slab on the heap. The window counts the slabs of all streams and about what their lists of ranges take, and nothing else | Only **tested**: the comparison has `kuic` count by [a model of our slabs](parity/kuic_streams/kuic/slabs.rs), and stops at any difference |
| That a frame reaches its stream, and that a stream with bytes due gets its turn. Who goes first, whom a call wakes, how many streams may be open, which one is evicted, which error a peer's mistake gives, when a lost control frame is sent again, what a session's end keeps, and all about datagrams, packets that fit included | Only **tested**, as in the rows below |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic` itself | **Tested** on [its recorded scripts](rattle/kuic_streams/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity kuic_streams` on 1 million random scripts of each kind: two endpoints over a bad network, and one whose peer sends any frames and acknowledges any packets |
| **Two endpoints go on together.** Every byte arrives, once and in order, each writer learns of it, and nobody sleeps for good | **Tested** on [random pairs](generated/kuic_streams/tests/endpoints.rs) that lose or repeat up to half of all packets, with windows from 40 bytes and limits on the rate. `kuic` passes the same test |

**It differs from `kuic`:**

- **In what it takes and answers**, as [QMux](#qmux) does: groups are numbers, a second lease hands the first one back, streams that tie are evicted by their IDs, and the send window counts our slabs, where `kuic` counts the buffers that its caller handed over. The comparison has `kuic` do the last two our way.
- **Bytes.** `kuic` keeps each datagram's `Bytes`. Ours copies what is in order into one `Vec` for each stream. Only what comes after a gap waits in an `Assembler`, so a stream without loss has none.
- **What a peer sent twice.** The first byte that came for an offset stays, which matters only for a peer that breaks QUIC. The scripts send what `kuic` treats alike.
- **ACKs that an application watches** give an event with the offset and the last count for each stream, in place of a callback. None is woken for it.
- **`discard_unread`** also gives back the credit of what it forgets, of which nobody hears, as the connection ended.
- What a packet carried is counted by whoever reads its frames, and not by the streams.

`just rs-bench kuic_streams` runs each flow with 4,096 packets and with twice as many, beside `kuic`'s own streams. The difference is what a packet costs both endpoints together, once the flow is steady. This is measured, and not proven.

| Instructions for each packet | `kuic` | Ours | |
|---|---|---|---|
| 1 stream, 10 in flight | 10,337 | 7,584 | −27% |
| 1 stream, 1,000 in flight | 10,110 | 7,857 | −22% |
| The same, 1 in 10 lost | 13,376 | 12,464 | −7% |
| 1,000 streams, 10 in flight | 10,234 | 10,873 | +6% |
| 1,000 streams, 1,000 in flight, 1 in 10 lost | 11,514 | 12,757 | +11% |
| A stream for each packet, 10 in flight | 12,435 | 10,314 | −17% |
| A stream for each packet, 1,000 in flight | 12,614 | 11,337 | −10% |
| The same, 1 in 10 lost | 14,183 | 14,350 | +1% |
| Datagrams, 10 in flight | 6,998 | 4,421 | −37% |
| Datagrams, 1,000 in flight, 1 in 10 lost | 7,310 | 4,431 | −39% |

`kuic` hands each waiting task a waker. The comparison's table of those tasks takes 348 to 3,931 instructions, which are left out here. Ours has its own table of who waits, and the numbers have what that costs. A tenth means little: glibc's allocator takes other ways from build to build, which moved single flows by up to that much on either side.

**An ACK walks no lost packet that it isn't about.** On a single stream, to lose one packet in ten adds 3,300 instructions to each packet in `kuic` and 4,600 in ours, with 1,000 in flight. In ours, what waits for a lost packet is [in pages](#what-the-buffers-cost).

**With many streams open, ours costs a little more,** as we look a stream up in trees, where `kuic` has hash maps.

**Sharing its crates costs QMux nothing.** A record takes 3 to 32 instructions more than before, of 5,793 to 11,687, and 27% fewer if each is a stream of its own, as small streams no longer zero a slab of 4 KiB.

## Foreign calls

**This is for programs that Rattle's own compiler makes.** [A library that C calls](#a-library-that-c-calls) gets C another way, which needs no axiom in the proof.

A native relay needs a TLS stack, an AEAD, and many datagrams in one system call, and Rattle's library has none of them. [`rattle/native_ffi`](rattle/native_ffi/src/main.rt) is a spike that borrows all three. It does a TLS handshake with `rustls` and `rind`, seals QUIC packets with the keys, sends them over loopback in runs that the kernel cuts up (GSO) and joins again (GRO), and opens them. It ships nothing, and `just native-ffi` runs it.

[`native_crypto`](rattle/native_crypto) calls [Rust](native/src/tls.rs), behind the `PacketKey` and `HeaderKey` of [`kuic_packet`](#quic-wire). [`native_udp`](rattle/native_udp) calls [196 lines of C](native/src/udp.c) around `sendmmsg` and `recvmmsg`, which keep no state.

[`native_kuic_provider`](rattle/native_kuic_provider) adds QUIC v1 Initial keys, Retry integrity, address tokens, reset signatures and key updates to that program. An endpoint owns one `Keeper` and lends it for each operation. Give each connection its own `Session`. A TLS write transfers the new keys once, after the bytes to send under the previous keys. Drop keys when retiring their level. A phase change replaces only packet keys. Calling `end` consumes the owner, so there is no stale ID to call through. Keep the replay cache alive for as long as its token secret, or rotate the secret when restarting. A full cache refuses new validations until an entry expires.

The [native driver](rattle/native_ffi/src/bridge.rt) passes datagrams in memory between two endpoints on a single path. It runs the same [router](rattle/kuic_endpoint/src/endpoint.rt) and [connection](rattle/kuic_connection/src/edge.rt) as the translated programs. The router borrows the endpoint's keeper. A [connection](rattle/native_kuic_provider/src/connection.rt) owns its TLS session and draws its own randomness. It takes sealed validation tokens for the peer's IP at setup, so no reference to the keeper outlives a call. Retransmissions can use the same sealed bytes. A failed random draw stops the connection, while a normal close can still send its final packet and drain. The native relay still uses TCP.

The [translated tests](generated/kuic_tls.rs) call the same [Rust implementation](native/src/provider.rs) through the test table. Only the interpreter and table implementations supply deterministic equations for opening packets and checking Retry. The shared contracts describe the answer of each call. A native opening must fit the payload, and the Retry checks on IDs, ordering and token length still apply regardless of the foreign verdict. No foreign axiom says which packet authenticates.

| | |
|---|---|
| The program's MIR, headers and entries included, never panics, overflows or goes out of bounds | **Proven, if [46 axioms](rattle/native_ffi/native_ffi.verdict.axioms) hold.** One that is false voids all of it |
| Those 46 foreign functions and drops stay within what they are given, give valid values, and return. Five clauses bound an entry count (twice), a plaintext length, a datagram range and a random draw | **Tested.** [These tests](native/tests/contracts) call them, with bad lengths where they take a slice, at the edge of a page that nobody may touch, on several threads, and for UDP with full buffers. The list says why each holds |
| The [RFC 9001 vectors and token checks](native/tests/contracts/provider.rs), randomness bounds and replay rejection | **Tested.** No proof of entropy, cryptography or the foreign implementation |
| Retry, handshake confirmation, protected datagrams in both directions, a key update, rejection of damaged packets and token replay, retransmission after losing NEW_TOKEN, and delivery of the close code and reason | **Tested** in the linked native image |
| The handshake, that packets open and that tampered ones don't, GSO, GRO, and ECN on IPv4 and IPv6 | **Tested** over loopback |
| The executable: Rattle's compiler, the link, libc, and the foreign code | Trusted. With an axiom, a verdict is only about the MIR |
| No packet number is used twice with one key, which would [give away what it sealed](#the-key-that-seals) | **Proven,** if the same axioms hold, and `rustls` makes a nonce of the numbers as QUIC says. The benchmark, which sends nothing and isn't proven, does use them again |

**A false contract is proven all the same,** such as one by which `send` always sends everything. Only the tests can refute it. `just ci` proves the program too, and fails if the list isn't the verdict's own.

**Measurements of the original spike, before the provider.** Rattle's part of the executable has 0.2 MB, and the foreign image 5.3 MB. That is 20 crates that others wrote, with 930,000 lines, of which `rind` has 670,000 and 3.8 MB. The C has 2 KB.

**What a call costs.** Rattle's compiler at `-O3`, on a Ryzen 9 9950X, with instructions from Valgrind. This is an unproved build, since a benchmark has to call into it, and no verdict allows that.

| Native Rattle | Time | Instructions |
|---|---:|---:|
| Calls C, or Rust | 1.9 ns | 33 |
| Calls Rattle | 0.8 ns | 8 |
| Is called by Rust, and changes stacks | 5.6 ns | 150 |
| Protects a packet of 1200 bytes, in 2 calls | 102 ns | 3,546 |
| Opens it, in 2 calls | 91 ns | 3,620 |
| Protects it with `kuic_packet`'s header and a copy | 111 ns | 3,897 |
| Opens that | 101 ns | 3,921 |

| Rust alone (`rustc`) | Time | Instructions |
|---|---:|---:|
| Calls C | 1.0 ns | 9 |
| Protects the packet with the same `rind` | 99 ns | 3,468 |
| Opens it | 85 ns | 3,533 |

These are ns for each datagram of 1200 bytes over loopback, whose receiver's side of the kernel is in the time to send. A run is one entry with GSO, and 64 datagrams take two:

| Native Rattle | 1 | 8 | 64 | Run of 8 | Runs for 64 |
|---|---:|---:|---:|---:|---:|
| Send | 634 | 568 | 556 | 90 | 34 |
| Receive | 216 | 116 | 92 | 34 | 17 |

| Rust alone (`rustc`) | 1 | 8 | 64 | Run of 8 | Runs for 64 |
|---|---:|---:|---:|---:|---:|
| Send with the same C | 599 | 541 | 528 | 86 | 34 |
| Send with `quinn-udp` | 594 | 603 | 604 | 89 | 36 |
| Send with `std` | 553 | 566 | 565 | | |
| Send with our C over `io_uring` | 664 | 674 | 661 | 98 | 39 |
| Receive with the same C | 217 | 116 | 97 | 33 | 17 |
| Receive with `quinn-udp` | 300 | 137 | 114 | 44 | 19 |
| Receive with `std` | 176 | 120 | 108 | | |
| Receive with our C over `io_uring` | 303 | 238 | 219 | 45 | 21 |

Each time is the fastest of four runs, since other work on the machine only adds to it. A second run came within 7% of each, but the slowest took up to 80% longer. Sending 64 from Rattle takes 5% longer than from Rust, which isn't the call: that is only 188 instructions more for all 64. We don't know what it is.

- **The boundary is cheap enough for each packet.** It adds 3 to 6 ns to one, or 3% to 7% of its cryptography. For UDP it is shared by the whole batch. A handler that Rust calls for each packet would pay 6 ns more, so let Rattle own the loop.
- **GSO is what counts,** and not the number of calls: a run of datagrams is 16 times as cheap to send as each by itself, while `sendmmsg` alone saves 7%.
- **These calls stay foreign:** the TLS handshake, sealing and opening, the masks of packet numbers, and sending and receiving in batches with their control data. Headers, packet numbers, buffers and the event loop don't have to be. [Our audit of cryptography in Rattle](#cryptography-in-rattle) says what would change that.
- **No `io_uring` behind these functions.** A `&mut [u8]` ends when the call returns, so [the ring](native/bench/ring.c) has to wait for the kernel, and then it is slower each time. It could only gain by keeping buffers between calls. That takes ones that the foreign side owns, with contracts about its state that are harder to believe.

**Limits.** It has no Initial keys, no Retry, no key update and no session tickets, and an IPv6 address has no scope. Its server's certificate is made as it starts. We measured no real network card.

## Waiting

[`rattle/wait`](rattle/wait) is a poll-based concurrency core in Rattle: a `Signal`, a `Channel`, a bounded `Queue`, `select!` and a task scheduler, for any number of threads. A poll that can't finish returns what it waits for, and registering that is a separate step:

```rust
match queue.poll_pop(&mut tasks) {
    Poll::Ready(item) => use_it(item),
    Poll::Pending(wait) => match queue.register(task, wait) {
        Registered::Waiting => sleep(),
        Registered::AlreadyMet => poll_again(),
    },
}
```

| Claim | How we know |
|---|---|
| **No lost wake.** After a [change](rattle/wait/src/table.rt), whoever waited has a ticket, or still waits for what still isn't so. Registering turns away a wait that is met by now | **Proven** ([`sound_zero_lost`](rattle/wait/proofs/Theorems.antt)) |
| **No spurious wake.** Each ticket is for one waiter, whose key wasn't met before the change and is met by it. A wait that is registered before anything changed isn't turned away, unless 2^64 changes came before | **Proven** ([`precise_zero_spurious`](rattle/wait/proofs/Theorems.antt), and `unchanged` in [`table.rt`](rattle/wait/src/table.rt)) |
| **No ticket is dropped.** Every function delivers its own, in order, after it unlocks | **Proven.** Tickets are linear, so losing one doesn't compile |
| **Each ready task is queued once,** a task woken while it runs is run again, and a late wake can't reach a slot's next task | **Proven** of [what the scheduler's lock guards](rattle/wait/src/tasks.rt) |
| **No deadlock** between these locks, and no panic | **Proven** if callers take locks in order of level, as [`wait_race`](rattle/wait/wait_race/src/main.rt) does. Its two threads are proven to end |
| Two threads that sleep and wake through all of it finish | **Tested** by running `wait_race` |
| [The part for Rust](rattle/wait/src/export.rt) calls the caller's callback for each ticket before it returns | **Proven** that no ticket is dropped, and **tested** that the callback runs. Nothing is known of it, so what calls it isn't proven to end |

The proofs use no axioms, and hold for a 32-bit and a 64-bit `usize`.

They don't say that a woken task runs soon, or that a caller who gets `AlreadyMet` polls again.

### Waiting in Rust

[`rattle-wait`](wait/src/lib.rs) wraps [what `mir2rs` makes of it](rattle/wait/snek.toml), without the generic `Channel` and `select!`. Whoever waits is a number, and so is an item:

```rust
match numbers.poll_pop(|task| { scheduler.wake(task); }) {
    Poll::Ready(number) => use_it(number),
    Poll::Pending(wait) => match numbers.register(task, wait) {
        Registered::Waiting => sleep(),
        Registered::AlreadyMet => poll_again(),
    },
}
```

A `Wait` is a plain value, and `Notifier`, `Numbers` and `Scheduler` have `Clone`, `Eq` and `Hash`, so a model checker's states can hold them. [`Channel<T>`](wait/src/channel.rs) is a `Mutex<T>` beside a `Notifier`, with a `Waker` for each reader. [An example](wait/examples/track.rs) tells the readers of a MoQ track of its groups and frames.

Nothing here is proven beyond the MIR. All of this is **tested**:

| Claim | How |
|---|---|
| The translation does what Rattle's interpreter does | [Inputs](rattle/wait/mir/cases.txt) that run each exported function, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and [some of them](#which-cases-miri-runs) in Miri. [Safe Rust that makes the same calls](generated/wait/tests/interpreter.rs) gets the same |
| No schedule of [up to four tasks on two threads](wait/tests/tasks.rs) loses a wake or a number, and each comes to rest | [`klaw`](https://github.com/kixel-ai/klaw) visits every state, up to 6,686 of them, with the generated engine inside. Each call is one step. It finds all six planted bugs: four that lose a wake or a number, and two that never rest |
| No reader misses a value that [has a lock of its own](wait/tests/payload.rs) | `klaw`, for two readers. It finds both planted bugs. The model has `Channel`'s steps, and not its code |
| `Channel` and the engine work on real threads | [Tests](wait/tests/channel.rs) on x86-64 and ARM64, also in AddressSanitizer and Miri |

`just rs-bench wait` compares it with `kio` 0.7.3. `engine` is a `Notifier` or `Numbers` alone, where a task is a number. `channel` also has the value and the wakers, as `kio` does.

| | `kio` | `engine` | `channel` |
|---|---|---|---|
| **x86-64**, Core Ultra 7 270K Plus: wake 1 reader, which waits again | 73 ns | 57 ns | 117 ns |
| 128 readers | 6.0 µs | 6.0 µs | 10.1 µs |
| Only 1 of 128 waits for this change | 4.5 µs | 0.11 µs | |
| Push, pop, and wait again | 53 ns | 56 ns | |
| Poll again while waiting | 10 ns | | 36 ns |
| **ARM64**, Azure: wake 1 reader, which waits again | 122 ns | 106 ns | 187 ns |
| 128 readers | 9.6 µs | 9.7 µs | 15.6 µs |
| Only 1 of 128 waits for this change | 7.3 µs | 0.16 µs | |
| Push, pop, and wait again | 74 ns | 102 ns | |
| Poll again while waiting | 17 ns | | 57 ns |

`engine` runs 11% more instructions than `kio` to wake one reader and 1% fewer to wake 128, 61% more for the queue, and a tenth when one of 128 waits. `channel` runs 60% to 103% more to wake all. The times are from before `mir2rs` carried hints and left out zeros, which took 1% to 6% off waking all. `kio` wakes every waiter, and skips its locks for one that still waits.

**What `moq` takes.** `kio` is to adopt the design, a `Wait` with a key, and keep its own locks and wakers ([decision](https://github.com/moq-dev/moq/issues/13169#issuecomment-7976661710)). This crate stays here as a reference to test `kio` against.

**What Rattle's memory model costs.** MIR has no weaker order than acquire and release together. On ARM64 a copy whose lock has only what it needs is 0.5% to 4.2% faster. A lock by itself takes the same time with either, and with `Relaxed`, on both machines.

## Locks

[`rattle/hls`](rattle/hls) is a model of the locks in moq-hls's [`rendition.rs`](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/rendition.rs) and [`renditions.rs`](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/renditions.rs), each a `Mutex<T, Leveled>` or `RwLock<T, Leveled>`. A thread takes them from left to right:

| 6 | 5 | 4 | 3 | 2 | 1 | 0 |
|---|---|---|---|---|---|---|
| Set of renditions | Claim | Feed | Watcher | Lineage | Window | Metadata |

There, a rendition's last owner may let go of it under the feed's lock, and its drop takes that lock again. `main` still has [that bug](https://github.com/moq-dev/moq/blob/main/quest/0.22.0/oss-scan/hls-fanout-locks.md).

**Rattle refuses it.** An `Arc<T>`'s drop ends only if `T`'s does, and each guard lowers the level of what may be locked. So a drop that takes a lock has to say so, and then each place that might drop the last `Arc` has a goal.

| Claim | How we know |
|---|---|
| **No deadlock and no panic**, if a caller holds none of these locks. Safe Rust can't get at one | **Proven**, by Rattle's default tactic. We only gave levels, four loop measures and a `total_if` for whatever locks |
| [Two threads](rattle/hls/players/src/main.rt) that replace, list and drop renditions end, whatever the schedule | **Proven** |
| What is listed, numbered or evicted | Nothing is proven. **Tested**: no segment is listed twice |
| [The translation](rattle/hls/snek.toml) does what Rattle's interpreter does | **Tested** on [its inputs](rattle/hls/mir/cases.txt), also [from safe Rust](generated/hls/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri |
| [Four threads](generated/hls/tests/threads.rs) work on the translation | **Tested**, also in ThreadSanitizer, AddressSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |
| The model locks as moq-hls does | Only by reading. It leaves out wakers, tasks, time, `Media`, and the locks of init builds and fetches |

**Two things differ from moq-hls.** The feed owns the part of a rendition that it reaches, which has no way back to the feed, and prunes it at the next `register`. moq-hls calls `Weak::upgrade` under that lock, which retries in a loop that isn't proven to end. The lineage is a flat list, as contracts can't see through the `Arc` and `Mutex` of windows that link to each other. moq [plans that too](https://github.com/moq-dev/moq/blob/main/quest/0.22.0/oss-scan/hls-lineage.md).

### Levels, or one owner?

**For moq-hls as it is, keep the locks and borrow the order.** The fix that moq plans, one `Arc` around the fanout and a `window` outside the lock, is what this proves in the small: no drop reaches the feed. Rust can't check levels, so nothing there stops the next such drop.

**For a rewrite in Rattle, prefer one owner that takes commands.** We haven't built that, so this is a judgment:

| | Leveled locks | One owner, `&mut self` |
|---|---|---|
| Deadlock | Ruled out by a proof, with a `total_if` on nearly each method | Nothing to lock but the queue |
| Drop | Its level is part of a type's contract. A new lock in one changes that of every owner | A handle's drop sends a command |
| Rust callers | Lose the order, so no lock or callback may cross | Only see the queue |
| Reading a playlist | Locks and reads | Needs a published snapshot, or a round trip |
| Change to moq-hls | Small | Large, though its [driver](https://github.com/moq-dev/moq/blob/da8c7e5ecccf5b5c7cdf8bb8b6665657cc061cd1/rs/moq-hls/src/export/driver.rs) already runs every background task |

## Threads and debts

Rattle has more ways to wait and to share than the crates above use. For each we asked which of our waits it would serve, tried it, and counted. **Only `Condvar::listen` earned a place, and only with a helper of ours.**

**Most waits go away with what they wait for.** [One owner for each thread](#levels-or-one-owner) needs no lock, so it has nothing to wait for but its sockets. These stay:

| Who waits | For what | With what |
|---|---|---|
| A worker with sockets, as in [`native_relay`](#native-relay) | A packet or a note | `epoll` and an `eventfd`. No `Condvar` can wait for a socket too |
| A thread without any, such as the one in moq-crypto that [reads changed certificates](https://github.com/moq-dev/moq/blob/8bce98dec2529298120e8700f9133eac0344a11a/rs/moq-crypto/src/tls/watch.rs) | To be told something | [`rattle/doorbell`](rattle/doorbell), by `Condvar::listen` |
| The same with a time limit, such as moq-audio's driver or our [`rattle-worker`](#workers) | The same, or the time | Neither: a `Listener` and a `Waiter` have no time limit |
| Whoever wants one answer from another thread, as when moq-ffi closes a broadcast | That answer | [`rattle/reply`](rattle/reply), by `Promise::spawn` |

### Is a sleeper woken?

**`Condvar::listen` doesn't say so.** We took the `notify_all` out of Rattle's own example of it, and that was still proven, though it then sleeps for ever. `Listener::wait` isn't total, and its contract says nothing about wakes.

So [`sleepers.rt`](rattle/doorbell/src/sleepers.rt) makes the wake a debt. The only way to a `Listener` is to set a mark under the lock. Whoever clears that mark gets a linear `Duty`, which only waking everyone uses up. Nothing ties that to the right `Condvar`, so a type may have only one. And [an invariant](rattle/doorbell/src/bell.rt) lets nobody be marked asleep while there is something to hear.

| Claim | How we know |
|---|---|
| **Whoever rings or closes the doorbell notifies all who were marked asleep**, and nobody unlocks it with a sleeper marked and something to hear | **Proven** of the MIR. Four broken versions are refused: one that doesn't notify, one that loses the mark, one that sleeps on news, and one that sleeps without a mark. That the notice goes to the `Condvar` they sleep on is only by reading: a `Doorbell` has one |
| `raise`, `close` and `try_next` end, and nothing panics or deadlocks | **Proven**, if the caller holds no other lock with a level |
| A notified thread runs | Rattle's contract for `Condvar` doesn't say it, so `next` isn't total. **Tested** on the translation by [threads that take turns](generated/doorbell/tests/threads.rs), natively and in ThreadSanitizer, AddressSanitizer and Miri. A lost wake would hang them |
| The translation does what Rattle's interpreter does | **Tested** on [its inputs](rattle/doorbell/mir/cases.txt). |
| In `reply`, both who wait for an answer are woken, find that there is one, and end | **Proven**, as its `main` is total. Four broken versions are refused, one of which loses the promise |
| It is the right answer | **Tested** only |

`reply` is a native program and isn't translated.

### What is worth using

`just thread-costs` counts these. Each is the median of 5 runs on two cores of a Ryzen 9 9950X, less what it costs to start. The Rattle programs here are compiled at `-O3` and not proven.

| For each time | Instructions | in the kernel | Locked ones |
|---|---:|---:|---:|
| Ring, and hear it at once: `doorbell` | 76 | 0 | 4 |
| moq-crypto's own `Mutex` and `Condvar` | 91 | 580 | 5 |
| `std::sync::mpsc` | 215 | 0 | 7 |
| Ring back and forth, asleep between: `doorbell` | 311 | 18,266 | 14 |
| moq-crypto's | 334 | 17,617 | 14 |
| `std::sync::mpsc` | 1,251 | 16,876 | 40 |
| One answer: `Promise::spawn` | 2,661 | 44,919 | 9 |
| `thread::join(f, g)` | 2,459 | 44,964 | 3 |
| `thread::spawn(f).join()` | 2,597 | 45,275 | 7 |
| Send a worker a number, whose table it borrows for good | 97 | 737 | 5 |
| Send it an `Arc` of the table too | 117 | 589 | 7 |
| Send it a `Deferred` that borrows the table | 276 | 632 | 8 |
| Add to a field of the thread's owner | 10 | 0 | 0 |
| to a raw `#[thread_local] static` | 11 | 0 | 0 |
| to a `std::thread_local!` | 14 | 0 | 0 |

Each has the loop around it. How often the kernel is asked depends on timing, and its column moved by up to a tenth between runs.

| | Use it? | Why | `mir2rs` |
|---|---|---|---|
| `Condvar::listen` | **Yes**, through `sleepers.rt`, for a wait with no time limit | It is the only wait that a lock with a level allows without a promise. As it knows whether anyone sleeps, ringing costs no system call if nobody does. A round trip asleep costs about what moq's does. moq-crypto rings so rarely that this is no reason to change it | Translates |
| `Promise::spawn` | **No**, but for a proof that a program ends | It starts a thread for each answer, and leaks a `Condvar` and the answer's place each time, as it wants both for `'static`. A promise can't be queued for a thread that lives on, and a function that holds one can't call its own type parameters. Where the caller can wait, `thread::join` does the same, costs as much and leaks nothing | Refused: `intrinsic spawn` |
| `releasing` | **Seldom** | A helper can take a guard and unlock it, and `auto` proves that. In `doorbell` it joined the ends of `raise` and `close`. But a crate with `#![never_panics]` can't have any `spec`, so each function then needs its own mark. In `hls` and `wait`, helpers on `&mut` what the guard holds do as well | Translates |
| `acquiring`, `OnAccount` | **No** | A helper that returns a guard under a plain contract, or calls a closure that is `OnAccount`, needs a proof by hand. That costs more than the two lines of `lock()` and `unlock()` | No crate has any |
| `Scope::defer` | **No** | It isn't free of counts: each `Deferred` is a block on the heap, and counts itself in and out of its scope. That is more than an `Arc`. And `native_relay` has nothing to save: it clones its `Arc` once for each worker, and runs 0.002 locked instructions of its own for each frame with one worker, and 0.018 with four | Translates, but what it is for needs `spawn` |
| `spawn_detached`, `spawn_endless` | **No** | Each costs a thread, as above. Our threads are started once, by a scope that joins them | Refused |
| `thread::join(f, g)` | **Yes**, for two halves of a proof or a test | It costs no more than the others that start a thread, leaks nothing, and is total | Refused |
| Raw `#[thread_local] static` | **No** | No faster than a field of the thread's owner, and each use needs a proof by hand | Translates |
| `std::thread_local!` and `ThreadLocal<T>` | **No** | Slower than a field, and what each worker keeps already has an owner. No crate of ours has a use for an order of drops | Only if the value has no drop, or in a whole program |

**The translator had a gap here.** If a thread of Rust's calls a crate that keeps a value with a drop in a `std::thread_local!`, that drop never runs, as only a whole program or a thread of Rattle's runs them. `mir2rs` now [refuses such a crate](mir2rs/tests/refuse.rs). We have none.

### Without a lock

[`rattle/lock_free`](rattle/lock_free) is where one owner doesn't fit. We looked at each lock, cell and queue in [moq](https://github.com/moq-dev/moq/tree/b4a2b70402/rs) and here. moq's hot paths already have one owner or no lock, so no mutex that we found is worth making lock-free. What one owner can't do:

| Place | Why | Now | What we did |
|---|---|---|---|
| [An audio callback's ring](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-audio/src/ring.rs) | The callback may never wait | `ringbuf`, and about 17 atomics around it | Proved one |
| What a key determines, such as [a decoded key](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-auth/src/key.rs) | All workers read it | `OnceLock`, and a comment that nobody may change the key behind it | Proved that they fit |
| [Counters that a scrape reads](https://github.com/moq-dev/moq/blob/b4a2b70402/rs/moq-net/src/stats.rs) | Two threads | An atomic for each session | Measured |
| [The queue between workers](worker/src/queue.rs) | Two owners | `unsafe` Rust | Nothing. The ring's blocks would do, but only hold audio |
| [`native_relay`'s mail](rattle/native_relay/src/mail.rt), and moq-auth's map of keys | Two threads | A lock that nobody else wants, beside a system call | Nothing to win |

**[The ring](rattle/lock_free/src/ring.rt)** hands over whole blocks of 128 samples. The writer fills its spare block and swaps it for the empty one at the next place, and the reader swaps an empty one back. So a place is never empty, and there is nothing to allocate, free or wait for. Only [that swap](rattle/lock_free/src/exchange.rt) is proved by hand.

| Claim | How we know |
|---|---|
| **Neither `push` nor `read` ever waits, wakes, allocates, frees, makes a system call or panics**, and each ends | **Proven**, about the MIR, by [`no_more`](rattle/lock_free/specs/Allows.antt). Making a ring allocates, and dropping its last end frees |
| **Each sample is read once and in order.** Whatever a reader has given out is how the stream starts that its writer wrote | **Proven**, by the contracts of `push`, `read` and `covers`, from which [a round trip](rattle/lock_free/src/cases.rt) follows |
| Every sample arrives | **Tested**, and not proven: a ring that stopped for good would keep the contracts. [`loom`](generated/lock_free/tests/swaps.rs) tries every order of a model with at most three interruptions, and sees all five planted bugs. The translation does [what a queue does](generated/lock_free/tests/ring.rs) |
| [What a secret determines](rattle/lock_free/src/secret.rt), the two blocks that HMAC starts from, is what RFC 2104 says of the key beside it, whichever thread stored it. Asking never waits | **Proven** |
| [The translation](rattle/lock_free/snek.toml) does what Rattle's interpreter does | **Tested** on [its inputs](rattle/lock_free/mir/cases.txt), also [from safe Rust](generated/lock_free/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri |
| It allocates nothing in `push` and `read`, and [its threads](generated/lock_free/tests/threads.rs) have no data race | **Tested**, the threads also in ThreadSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |

`just rs-bench lock_free` counts them beside Rust's, and `swole` in [`parity/lock_free`](parity/lock_free/benches) times them all. Here on a Xeon 6973P-C and on Azure's Neoverse V3, where nothing counts instructions. A frame of 480 samples, in and out on one thread:

| | Instructions | x86-64 | ARM64 | Two threads, x86-64 |
|---|---|---|---|---|
| `lock_free` | 1,087 | 110 ns | 116 ns | 0.7 to 0.9 µs |
| `ringbuf`, as in moq | 627 | 61 ns | 58 ns | 0.4 to 0.6 µs |
| `worker`'s queue of such blocks | 998 | 78 ns | 70 ns | 0.5 to 0.7 µs |
| A `Mutex` for each block, and `try_lock` | 1,282 | 178 ns | 155 ns | 0.8 µs |
| `Mutex<VecDeque>` | 8,061 | 555 ns | 188 ns | 4.0 µs |

So it takes about twice as long as `ringbuf`, and 0.001% of the 10 ms that such a frame lasts.

One use of a shared number, with the loop around it:

| | Instructions | x86-64 | ARM64 | 4 threads, x86-64 |
|---|---|---|---|---|
| `Mutex`: Rattle's, Rust's | 19, 28 | 15, 16 ns | 14, 12 ns | 22 ns |
| `KeyedMutex` | 21 | 17 ns | 16 ns | 40 ns |
| `RwLock` on `os::semaphore`, to write: Rattle's, Rust's | 42, 29 | 18, 17 ns | 16, 12 ns | 103 ns |
| The same to read | 40, 24 | 16, 16 ns | 14, 12 ns | |
| `fetch_add`: Rattle's, `Relaxed` | 7, 7 | 6.2, 6.3 ns | **5.9, 4.5 ns** | 53 ns |
| A count that one thread writes: Rattle's, `Relaxed` | 8, 8 | 0.9, 0.8 ns | **5.0, 1.9 ns** | 0.4 ns |
| A load: Rattle's, `Relaxed` | 6, 6 | 0.6, 0.6 ns | 0.5, 0.5 ns | |
| A full `SetOnce`, `OnceLock` | 16, 9 | 1.1, 0.7 ns | 0.7, 0.6 ns | |
| `TakeOnce`, made and taken | 8 | 8.0 ns | 7.6 ns | |
| HMAC's blocks, copied out: `Secret`, `OnceLock`, `Mutex`, made each time | 48, 24, 60, 53 | 4.6, 2.2, 15, 5.3 ns | 4.5, 3.0, 15, 6.8 ns | |

- **What the missing `Relaxed` costs on ARM64 is in the writes**: 3 ns for a count that one thread writes, 1.4 ns for `fetch_add`, and nothing for a load. x86-64 has no cheaper order, so it costs nothing there.
- **The ring loses nothing by that.** Its swap has to acquire and release. So does its count of taken blocks, or the writer could take a full block back.

**Which to use:**

| | | Why |
|---|---|---|
| An `Atomic` that always holds a value, and is only swapped | **Yes** | It gives the ring all that a callback needs. For audio in Rattle, not to replace `ringbuf` in moq, which is faster |
| `KeyedOnce` with `Suits` | **Yes** | Not for speed. It needed no line of proof, and its type keeps a key and what was derived from it together |
| `SetOnce`, `TakeOnce` | **Yes** | They never wait, and need no proof |
| A count for each writer, in an `Atomic` that others load | **Yes** | With 4 threads it is over 100 times cheaper than one `fetch_add` that they share |
| `AtomicInvariant` for your own protocol, `history_row` | **Only if nothing else fits** | 37 lines of swap took 434 of proof and specs. That `stats.rs` never shows more ends than starts would need `history_row`, and nobody has asked for it |
| `os::semaphore` | **No** | A read costs what a write does, so readers gain nothing in short sections |
| `KeyedMutex` | **No**, unless its key has to be in a contract | It has no level, so nothing rules out a deadlock, and it is slower when threads fight for it |
| `os::lock` | **No** | `Mutex` is that, with a level |

**Proof to code.** The swap has 12 lines of proof and specs for each line of code. The ring above it has 179 lines of code and 440 of proof, or 2.5 for each, with [`history`](rattle/history)'s laws reused. `Derived` has none.

## Fanout

[`rattle/fanout`](rattle/fanout) is a log with one writer and any number of readers, for a track that many workers serve. It is what [moq's own experiment](https://github.com/moq-dev/moq/pull/13172) left out: it evicts, messages expire, and a track can move to another route while readers read on.

- **A slot is written once.** Each segment has 32, and until a close, only the writer's queue owns the messages. So eviction is one drop, and a reader that never comes back holds on to one segment and to no message.
- **Reading takes no lock**, nor does publishing inside a segment. The writer takes a short one every 32 messages, and so does a reader that joins, or that fell behind by whole segments.
- **A worker is woken once**, however many readers it has and messages it missed.
- **A switch** hands out a new route number. What the old route still sends is refused, and readers go on from its last message to the new one's first. The new one's groups may start over.
- **A close** leaves what is still kept to the readers, also once the publisher is gone. It is freed with the last reader and `Log`, and no longer expires before. A publisher that is dropped without one takes it along, and wakes nobody.
- **A message is whole.** A group of many frames is out of scope.

| Claim | How we know |
|---|---|
| **Exact lag.** Between two messages that a reader gets, each position was either missed or expired, and is counted as such, also over segments that are gone | **Proven** ([`counted`](rattle/fanout/src/reader.rt)) |
| **The right message.** What a reader gets is what this log has at that position, and isn't older than `max_age` | **Proven.** Each message has a proof of the log up to itself, from a [ghost history](rattle/history) that only grows. A contract can't see through a `Weak`, so the reader compares the position and the log's address at run time |
| **Order.** Positions have no gaps, groups go up within a route, and neither the route nor the time goes back | **Proven** ([`Ordered`](rattle/fanout/specs/Log.antt)) |
| **Eviction.** Publishing removes what is too old, and then the oldest one if the log is full, and nothing else | **Proven** of what the [writer](rattle/fanout/src/writer.rt) keeps |
| **No deadlock and no panic**, but for a panic in the caller's `wake`. No position wraps around | **Proven** |
| A message counts as missed only if it was evicted, and a close evicts none | **Tested** against [a log that keeps everything](generated/fanout/tests/model.rs), on 400 random runs |
| No wake is lost | **Tested.** [`loom`](generated/fanout/tests/wakes.rs) tries every order with up to three preemptions, and each old value that an atomic may still show. It has the log's steps, and not its code, and finds all five planted bugs |
| [The translation](rattle/fanout/snek.toml) does what Rattle's interpreter does | **Tested** on [its inputs](rattle/fanout/mir/cases.txt), also [from safe Rust](generated/fanout/tests/interpreter.rs), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri |
| [Threads](generated/fanout/tests/threads.rs) that read, join and leave while another publishes | **Tested**, also in ThreadSanitizer, AddressSanitizer and Miri. ThreadSanitizer sees a translator with weaker atomics |

**No contract speaks of** skipping a slot that has yet to be filled, or of losing what is left at a close. That neither happens is **tested**, by [two threads](rattle/fanout/fanout_race/src/main.rt). That a reader looks again after a close is only tested by `loom`.

**Is it faster?** Than `moq-net`, by far. Than moq's ring, in what it does for each reader, though not in what a wake costs. `just rs-bench fanout` publishes a 64-byte message to 64 readers on some workers. These are instructions for each message, in Valgrind, with one thread playing all workers:

| Workers | [`moq-net`](https://github.com/moq-dev/moq/tree/b6c15ed3c4b1babf95f5a48d34f3e0635a934ff5/rs/moq-net) | [moq's ring](https://github.com/moq-dev/moq/blob/8796a78f1ad94fdacd1817bf2b73fed601f8d205/rs/moq-net/src/model/track/ring.rs) | `fanout` | `fanout`, one reader for each worker |
|---|---|---|---|---|
| 1 | 1,064,368 | 27,397 | 10,483 | 1,789 |
| 4 | 1,064,607 | 30,322 | 10,969 | 2,689 |
| 16 | 1,065,659 | 33,350 | 12,913 | 6,289 |

And with a thread for each worker, in bursts of 16, on the 8 fast cores of a Core Ultra 7 270K Plus: instructions in our code and in the kernel, and the time for each message over four runs, which the scheduler moves a lot from 4 workers on.

| Workers | `moq-net` | moq's ring | `fanout` | `fanout`, one reader for each worker |
|---|---|---|---|---|
| 1 | 884k + 5k, 82–84 µs | 5.9k + 1.5k, 1.0–1.1 µs | 7.7k + 1.3k, 0.9–1.0 µs | 1.8k + 6k, 0.4 µs |
| 4 | 883k + 17k, 84–101 µs | 7.1k + 7.6k, 1.4–2.2 µs | 7.9k + 4.3k, 1.1–1.6 µs | 2.2k + 16k, 1.7–4.4 µs |
| 16 | 913k + 275k, 103–112 µs | 33k + 221k, 9–28 µs | 14k + 199k, 8–17 µs | 6.7k + 212k, 8–24 µs |

- **With 16 workers that sleep, the kernel is what costs.** Each message wakes about 15 threads, in any of these designs. A worker that is busy, or that spins, isn't woken.
- **In a burst, moq's ring is as good.** It registers a waker for each reader and wait, which a burst spreads over 16 messages. Upgrading a `Weak` for each reader costs ours a compare-and-swap.
- **One reader for each worker is cheapest**, with its messages passed on inside the worker. [In a relay](#in-a-relay) that no longer shows.
- **This isn't a relay.** `moq-net`'s track also does what no ring here does, such as groups of many frames, priorities, ranges and fetches. What is left of the win in a relay is [below](#in-a-relay).

### In a relay

moq put its own ring in [a whole relay](https://github.com/moq-dev/moq/pull/13201), where 159k instructions for each frame became 110k at 4 workers, and 232k became 125k at 16. We put our designs behind [the same seam](https://github.com/moq-dev/moq/pull/13172), in which a viewer that has caught up takes the next group from a log, and not from the track. The benchmark is moq's `chat`: a group of one 300-byte frame every 100 ms.

`just relay-process` runs moq's own harness on a real `moq-relay`, with a thread for each worker, QUIC and the kernel. These are the instructions of the whole process for each frame that it delivers, by hardware counters, as the median and range of three runs of 5 seconds each:

| A real relay, 2,000 viewers | 1 worker | 4 |
|---|---|---|
| `moq-net` as it is | 146,896, 147k to 149k | 157,629, 155k to 161k |
| moq's ring | 105,202 (−28.4%), 105k to 106k | 107,141 (−32.0%), 106k to 108k |
| `fanout`, a reader for each viewer | 107,215 (−27.0%), 105k to 111k | 108,826 (−31.0%), 108k to 109k |
| `fanout`, one reader for each worker | 106,015 (−27.8%), 106k to 109k | 111,926 (−29.0%), 109k to 112k |
| an engine for each worker | 106,092 (−27.8%), 106k to 111k | 108,715 (−31.0%), 108k to 110k |

`just rs-bench worker fanout` counts in Valgrind only what moq's session code runs, with one thread playing all workers, which repeats to about 0.5%:

| 512 viewers in all | 1 worker | 4 | 16 |
|---|---|---|---|
| `moq-net` as it is | 116,486 | 124,426 | 125,992 |
| moq's ring | 46,626 (−60.0%) | 42,935 (−65.5%) | 42,066 (−66.6%) |
| `fanout`, a reader for each viewer | 47,000 (−59.7%) | 43,213 (−65.3%) | 42,432 (−66.3%) |
| `fanout`, one reader for each worker | 47,569 (−59.2%) | 43,626 (−64.9%) | 42,815 (−66.0%) |
| an engine for each worker | 47,844 (−58.9%) | 44,029 (−64.6%) | 43,347 (−65.6%) |

| 64 viewers in all | 1 worker | 4 | 16 |
|---|---|---|---|
| `moq-net` as it is | 108,371 | 115,849 | 115,071 |
| moq's ring | 47,211 (−56.4%) | 43,677 (−62.3%) | 42,924 (−62.7%) |
| `fanout`, a reader for each viewer | 47,860 (−55.8%) | 44,360 (−61.7%) | 44,691 (−61.2%) |
| `fanout`, one reader for each worker | 48,443 (−55.3%) | 44,796 (−61.3%) | 45,208 (−60.7%) |
| an engine for each worker | 48,681 (−55.1%) | 45,294 (−60.9%) | 46,265 (−59.8%) |

- **The win stays, with any log.** In a real relay all four take 27% to 32% off, about 50k for each frame at 4 workers, as moq's own ring did. That comes from skipping the track's lock, walk and records for each group, and not from which log it is.
- **The log hardly matters.** In the real relay moq's ring is the cheapest, by 1% to 2% at 1 worker, where the ranges overlap, and by 1% to 5% at 4, where they don't. Ours can't be told apart from each other. In Valgrind, with 512 viewers, `fanout` is within 1% of it and an engine for each worker within 3%. With 4 viewers on each of 16 workers these become 4% and 8%, as fewer share the copies and wakes of a worker.
- **One reader for each worker doesn't pay here.** It was six times cheaper [alone](#fanout) with one worker, but in a relay it saves nothing.
- **What is left is moq's.** Taking a group from moq's ring is 351 of the 47,211 instructions with 64 viewers on one worker. Nearly all others serve one viewer: its stream, its group and its tasks. No log can take those away.

**Which to pursue: [an engine for each worker](#workers),** and no ring of our own. This is a judgment, as the counts don't separate our designs. A ring only hands groups over, and that is nearly free by now, so it has nothing left to win. An engine already owns its readers' state, without a lock or atomic, so it can take over more of what serves a viewer. That is where the other instructions are. Whether it makes them fewer is still to be shown. `fanout` stays as a reference, for where an engine's copies hurt: large groups, or few viewers on each of many workers. If moq wants the win before that, its seam is what to land, and its own ring does.

**What a group of many frames becomes.** A message of ours is a whole group, sent when that is finished. If a second frame comes first, or another group, the log closes, and its readers go back to `moq-net`'s own path until they have caught up again. So video gains nothing, and a group that finishes late is late. moq's ring takes groups that have only begun, and has neither limit. Readers also never join if a publisher declares where its groups end, which is a limit of the seam.

| Claim | How we know |
|---|---|
| What `fanout` and `worker` promise [above](#fanout) and [below](#workers) | **Proven** by Rattle, about their MIR only |
| Their translation, [`rattle-worker`](worker)'s queues, and [the wrapper](parity/relay/moq-net/designs.rs) that turns groups into messages and wakes viewers | **Tested** only. On one thread, each viewer gets each frame in order, also [with groups of many frames](parity/relay/tests/groups.rs), at 4 workers. That noticed all six bugs that we planted in the wrapper by hand, which no recipe repeats. With threads, only the real relay ran it, and lost no group in these runs |
| The counts | **Measured.** In Valgrind the benchmark fails unless every group came through the log. In the real relay 94% did, and the rest came while viewers were still joining |

**Limits.** We ran no real relay with 16 workers, where moq's gain was largest: moq's harness wants a fast core for each, and this Core Ultra 7 270K Plus has 8. In Valgrind no lock is contended and no thread wakes, so its 16 can't stand in for that. It also overstates the win: the logs save 70k to 84k for each frame there with 512 viewers, and 40k to 50k in the real relay. Other work on the machine moves the real counts: an earlier three runs, under a load of up to 78, spread from 104k to 142k for the logs, and lost groups in some. The track's messages never expire: with a `max_age`, `fanout` reads the clock at each poll, about 2,000 instructions for each frame in Valgrind. The wrapper locks each engine, which a relay built for them wouldn't.

## Native relay

[`rattle/native_relay`](rattle/native_relay) is a MoQ relay in Rattle alone: no foreign code, no axiom and no `mir2rs`. Rattle compiles it to one static x86-64 file of 2 MB. It has a thread for each worker, on `epoll`, `timerfd`, `eventfd2` and `std::net`, over the crates that we had proven: [`moq_lite`](#wire-codecs) for the messages, [`kixel_relay`](#routes) for the routes, [`moq_track`](#tracks) for the groups and [`worker`](#workers) for the readers on each thread. It is an experiment, and [far from a relay that one could run](#what-it-lacks).

```bash
just native-relay                       # prove it, compile it at -O3, and test it over loopback
.tmp/proofs/native_relay 4443 4         # serve 127.0.0.1:4443 with 4 workers
```

**The framing is ours, and nothing else speaks it.** MoQ runs over QUIC, where each stream is its own. Here a peer has one TCP connection, whose records start with a length in four bytes and [a kind](rattle/native_relay/shard/src/wire.rt), and then have moq-lite-07's own bytes. Datagrams go over UDP.

[`shard`](rattle/native_relay/shard) is one worker without its sockets, and [`relay.rt`](rattle/native_relay/src/relay.rt) the loop around it. The first worker has all routes, and takes the connections and deals them out. A group goes from its publisher's worker to each worker with a reader, once, and is stored there. Workers hand each other batches through [a box for each two of them](rattle/native_relay/src/mail.rt), and wake whoever sleeps with an `eventfd`.

| Claim | How we know |
|---|---|
| The program has no undefined behavior and never panics, whatever its peers send | **Proven** by Rattle for the executable, given its models of x86-64 and Linux and the rest of [what it trusts](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#what-is-trusted). It can still run out of memory or stack, and abort |
| A worker first [gives its rights up](#locked-down). Only if that worked it goes on, and then makes [11 system calls](rattle/native_relay/specs/Lib.antt), beside those for memory and locks: for its sockets, `epoll`, the clock, and to read and write what is open. None opens a file, starts a program or connects a socket | **Proven**, but in the theorem of its crate, not in the program's, [as below](#what-the-limit-says) |
| `shard` and the 13 crates below it make no system call but for memory and locks | **Proven**, each in its own theorem |
| A worker holds at most 64 KiB of a peer's unfinished record, and 400 KiB of output that waits for it to read | **Proven**, as [invariants of the types](rattle/native_relay/shard/src/peer.rt). Requests that a publisher has yet to get wait beside that, one for each track at most, by the limit below |
| A worker takes at most 16,384 peers, 1,024 subscriptions at a time and 1,024 announcements ever from each, 65,536 tracks, 256 KiB for a group, and 64 MiB each for the groups that it keeps and for unfinished ones | **Checked** by the code, which no theorem says, nor that it bounds the notes between workers. **Tested**, but for the peers and the tracks: a peer that wants one more is closed, 120 MB of a group that never ends cost 32 to 34 MiB, and tracks that are over make room for others |
| Readers get the bytes that were sent, each group once and in order | **Tested** by [a peer in Python](rattle/native_relay/test.py) that shares no code with it, with 1, 4 and 16 workers: 11,520 groups of 16 tracks, 8,020 datagrams, readers that leave and publishers that die within a record, and 370 connections with nonsense |
| A slow reader misses groups, and neither holds up others nor grows the relay. Once its socket is full, it keeps none of the groups that others share alive | **Tested**: one that stops reading got 63 to 108 of 3,000 groups, while another got all, and the relay took 3 to 10 MiB. Another stops with 400 tracks, and the rest goes on |
| `shard` does the same through `mir2rs`, which only the benchmark below has a use for | **Tested** by the same peer. It isn't among the crates that we compare with Rattle's interpreter, and its MIR isn't kept |
| Every wake arrives, and no lock deadlocks | **Tested** only. The boxes are leveled mutexes, so Rattle refuses to take one under another, but we state no theorem about wakes |

`moq_track` was only a program, so it [is a library too](rattle/moq_track/src/lib.rt) now. Its MIR, and so its Rust, is the same to the byte. `worker` got three functions, to put a reader off and to forget a track.

### What the limit says

- **It is the crate's.** Only one thread of a program can own the log of its calls, so `main` starts the workers outside of any claim about it. Rattle proves [`relay::run`](rattle/native_relay/src/relay.rt) twice, with its clauses about IO and without. The first is part of the crate's theorem, which the same `just prove` checks. The program's theorem says nothing of it, nor that `main` runs its workers by this function.
- **It names calls, and not what they are given.** One that allows `sendto` and `sendmsg` allows any address, and one that allows `write` any open descriptor. That datagrams go only to where a peer's subscription came from is not proven.
- **It says when only for the first four.** After those, the 11 may come in any order. `setup` opens the sockets before the workers start, with [a list of its own](rattle/native_relay/specs/Allows.antt) that has no read.

### Locked down

[`lockdown`](rattle/lockdown) is one function without foreign code, `lock_down`, for any thread that has all it needs open. It takes four system calls: no new privileges, no capabilities, and a Landlock domain that has every right of Linux 6.12 and no rule, so that all of those are denied.

| Claim | How we know |
|---|---|
| A worker of `native_relay` makes these four calls first, with exactly these arguments, each only after the one before it worked. Unless all four did, `relay::run` makes no other call, and `main` then says why and ends the program. So it reads no byte of a peer before that | **Proven** by Rattle, in the theorems of `lockdown` and of `native_relay`'s crate, given Rattle's models of Linux and x86-64 |
| The proof notices a mistake | **Tested** by hand, which no recipe repeats. Rattle refused the relay with the call after its loop, with it after one read, with its answer ignored, and with one more kind of call. It refused `lock_down` with an answer ignored, twice, and with one right left out |
| Linux does what these calls ask | **Assumed.** Rattle's model says what is called and returned, and not what Landlock then refuses |
| Afterwards the thread, and one that it starts, can't open a file, or connect or bind a TCP socket. What was open still works, and all capabilities are gone | **Tested** by `just lockdown` on Linux 6.18, with a file and ports that worked just before |
| All threads of the relay have `no_new_privs` and no capability | **Tested** by `just native-relay` |

- **It leaves some rights.** A thread that is taken over can still send UDP anywhere, which the test shows too. By Linux's documentation it can also connect to a Unix socket by its path, and change a file's mode, owner and times, as far as its user may. Only its list of calls, which Rattle proves for the code as it is, says that it does none of that.
- **It wants Linux 6.12.** An older one refuses these rules. Then `lock_down` returns false and the relay ends, instead of going on with some of its rights.
- **It is for one thread,** and leaves one descriptor open in each. The main one locks itself down before it starts the workers, which no contract says. Each worker does it again, so that its own proof depends on nobody else.
- **The test can't show that `no_new_privs` changes,** as our sandbox had already set it.
- **It costs nothing for each frame** that we could measure: 4.23 µs of CPU time, 4.10 to 4.50, against 4.57, 4.26 to 5.27, before it with 1 worker, and 4.67, 4.48 to 5.16, against 4.61, 4.40 to 5.69, with 4. That is six runs of each on a shared cloud machine, which has no counter for instructions.

### What else Linux offers

What `std` has beside that, and whether it could replace the C and Rust that [`native_ffi`](#foreign-calls) trusts. It has 46 axioms, 3 of them for UDP. `native_relay` and `lockdown` have none. We only read the rows without a "used" or "measured", and built nothing for them:

| | Worth it? |
|---|---|
| `lock_down` elsewhere | **For a native program that gets its input open,** such as a demuxer: it needs no rule. moq's and kodecs' run in Rust, inside the app's process, so they would need a process of their own first, and Rust's own Landlock crate. A worker that dials or opens files after it starts needs rules by port or path, which `std` has and we haven't tried |
| Vectored and batched IO | **Not for UDP.** `send_message` and `receive_message` take no control data, so no GSO, GRO or ECN, and there is no `sendmmsg` or `recvmmsg`. For streams it is used: `native_relay` writes by `send_message` |
| Socket options, about 30 to set | **For TCP, yes,** and `TCP_NODELAY` is used. **Not for QUIC:** of what `kuic-sock` and our C set, `std` has `SO_REUSEPORT` and the sizes of the buffers, and lacks `UDP_SEGMENT`, `UDP_GRO`, `IP_RECVTOS`, `IP_PKTINFO` and `IP_MTU_DISCOVER`. So the 3 axioms stay |
| `sendfile`, `splice`, `copy_file_range` | **No.** What a relay sends is in memory. A file sent over HTTPS or QUIC is encrypted in the program first, and `std` can't turn on the kernel's TLS |
| `memfd_create` and seals | **No.** They are for memory that processes share, and nothing here does. There is no `mmap` to read it by either |
| `timerfd`, `eventfd2` | **Yes,** and [both are used](rattle/native_relay/src/alarm.rt) |
| `Signals` | **Not yet.** It would replace no foreign code. [`moq_drain`](#a-relay-that-leaves) decides whom to send a GOAWAY and when to close, but the records of `native_relay` have none, so a relay that speaks QUIC is the one to use both |
| `Logged`, for a claim about a file's calls | **Not for the archive,** whose [order of writes](#archive-core) is proven of a model, while Rust talks to an object store. It fits [`snek`'s cache](quest/m12/snek-native-rattle.md), if that gets a claim about files |
| `std::env` | **Yes,** and it is used. The arguments and the environment are in memory from the start, so they take no system call |
| `net::dns::Resolver`, to dial only what is allowed | **No.** `look_up` promises only not to panic, and not whose addresses it gives. A check of an address can be proven without it, and the dialing is in Rust |

**What is missing:** `io_uring`, `sendmmsg`, `recvmmsg`, `seccomp`, `mmap`, `fork` and `execve`. So a native program can't limit which system calls it makes but by its proof, nor start another. TLS, AEAD and batched UDP stay foreign, with their axioms.

### What it costs

`just native-relay-bench` counts what a relay spends on each frame that it delivers, in the shape of moq's `chat`: 2,000 viewers of one track, and a group of one 300-byte frame every 100 ms. `mir2rs` can't translate threads or sockets, so its table has [a loop in Rust](parity/native/src/bin/relay.rs) around the same `shard`, which asks Linux for the same things, but keeps its rights, and passes the same tests but the one for those. These are the medians and ranges of three runs, on four fast cores of a Core Ultra 7 270K Plus, from before the workers [locked themselves down](#locked-down):

**Rattle's own binary,** `native_relay` at `-O3`:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 18,181, 18.1k to 18.3k | 17,886, 17.9k to 18.2k |
| of these in the program, not the kernel | 1,177, 1,166 to 1,178 | 1,179, 1,173 to 1,183 |
| CPU time | 3.46 µs, 3.26 to 4.37 | 4.90 µs, 3.46 to 8.47 |

**`mir2rs` and `rustc`,** the same `shard` behind the loop in Rust:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 18,272, 18.1k to 19.0k | 18,178, 18.2k to 18.3k |
| of these in the program, not the kernel | 1,465, 1,452 to 1,483 | 1,478, 1,468 to 1,490 |
| CPU time | 4.17 µs, 3.49 to 4.47 | 5.65 µs, 3.38 to 8.84 |

**`moq-relay`,** which does more, in moq's own [harness](#in-a-relay) by `PARITY_DESIGNS=moq-net just relay-process`:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 150,001, 150k to 151k | 157,650, 156k to 159k |
| CPU time | 42.87 µs, 40.2 to 48.3 | 50.71 µs, 48.6 to 53.8 |

- **It is nearly all Linux.** More than nine in ten instructions are the kernel's, mostly for one `sendmsg` for each viewer. Rattle's binary has 20% fewer in the program than the one from `rustc`, but that is only about 290 of 18,000, and the ranges of the times overlap. The two loops and allocators aren't the same code, so that 20% isn't the compilers' alone.
- **`moq-relay` does other work.** It encrypts each packet, runs QUIC's acknowledgements, timers and congestion control itself, opens a stream for each group, and has authorization, statistics and a runtime. Ours leaves the network to the kernel's TCP on loopback and has none of the others. Its table says how much room there is, and not what a native relay with QUIC would need. It lost no group in these runs.
- **A connection is dear when new.** For its first second or two each frame cost up to 7,000 instructions more in the kernel, probably as Linux acknowledges the first segments at once. So we count after 2.5 seconds.

### What it lacks

- **TLS, QUIC and authorization.** Anyone who connects can publish anything, and there is no congestion control but TCP's. [Foreign calls](#foreign-calls) are one way to the first two.
- **A graceful end.** It stops when it is killed.
- **Interop.** There is no `SETUP` and no discovery: a reader has to know the path and the identity of a broadcast. It is IPv4 on loopback only.
- **Most of MoQ.** A subscription is live, for whole groups, from the newest one on. There is no fetch, and one group at a time for each track.
- **A life of many tracks.** The number of a track isn't used again, so a relay ends its service after 65,536 of them. It also stays subscribed to a track that nobody reads any more.
- **Room for more than 32 MiB of groups that stay.** Up to there a worker [moves small ones out of its slabs](#workers), so quiet tracks can't fill all 64 MiB. Above that, whoever keeps more can still leave others without new groups, and one publisher can do that alone.
- **A way back for a declined track.** Once a publisher says that it won't send a track, nobody gets that from it until it connects again.
- **Clean ends.** If a publisher leaves, readers can miss its last groups. If another has the same broadcast, they have to ask again.
- **Any defense against a forged address.** Whoever can send UDP from a publisher's address and port can send datagrams for it.

## Slabs

[`rattle/slab`](rattle/slab) stores moq's frames in native Rattle, for one owner. [`store.rt`](rattle/slab_store/src/store.rt), in a crate of its own that other crates use without the cache, has slabs of one size, unless `set_size` changes it for new ones, whose published front never changes while someone reads it, and whose rest a writer or a socket fills. A `SliceRef` is 12 bytes: which slab, where, and how many. There is no lock and no atomic, and one `unsafe` block, which takes zeroed memory from the allocator and is [proven by hand](rattle/slab_store/proofs/Zeroed.antt). [`cache.rt`](rattle/slab/src/cache.rt) keeps groups of frames in it, and evicts them by the policy of moq's [`model/cache`](https://github.com/moq-dev/moq/blob/1331ffec0200ceedb86f5d3b18cac7afc527f69e/rs/moq-net/src/model/cache.rs). It has a target for the number of slabs too. A write that would go beyond it first evicts the groups of the slabs that weren't used for the longest, also below the capacity, and goes beyond only if what eviction spares is in every slab. `trim` and `resize` give the memory of unread slabs back.

```rust
let mut store = StreamSlab::new(64 * 1024, 16);
let mut frame = store.append(b"hello")?;
let reader = store.slice(&frame, 0, 5)?; // no copy
store.extend(&mut frame, b" world");     // right behind it, while `reader` still reads
assert_eq!(store.get(&reader), Some(&b"hello"[..]));
```

| Claim | How we know |
|---|---|
| **No slab is used again while someone reads it.** Its count is exactly the `SliceRef`s that are out, plus those that were lost, which only keep it | **Proven** ([`Accounts`](rattle/slab_store/specs/Lib.antt)) |
| **Published bytes don't change.** Whatever one call writes, evicts or gives back, every other `SliceRef` has the same bytes as before | **Proven** (`Unmoved`) |
| Each write adds the bytes it was given, and a read returns them | **Proven** for the store, and for a write to a frame |
| The cache loses no `SliceRef`, so a slab that none of its groups is in can be used again | **Proven** (`AllOut`) |
| Eviction and shrinking spare each track's newest group and those with a pin, expiry spares the newest ones, and the sums of what the groups cost are exact | **Proven** (`Spares`, `SparesEdges` and `Tallied`) |
| The store never aborts for a lack of memory. A write then gets `None`, and `is_short` says that it was for that. What is out stays as it is | **Proven**, by [the list of what it may do](rattle/slab_store/specs/Allows.antt). [A test](slab/tests/refuse.rs) refuses it each of its first 100 allocations. The cache's own lists may still abort |
| A new slab is all zeros, so no reader or socket ever sees what its memory held before | **Proven**, [by hand](rattle/slab_store/proofs/Zeroed.antt), given that the allocator's zeroed memory is zeros. For Rust's allocator that is an assumption. That our translation asks for such memory is **tested**, [with an allocator whose other memory is dirty](generated/slab/tests/zeros.rs) |
| `append_whole` gets `None` only for more bytes than a slab has, if as many slabs as may be have readers, or for a lack of memory. The count of those slabs is exact | **Proven** |
| No panic, no overflow and no index out of bounds, and each function ends | **Proven**, for a 32-bit and a 64-bit `usize` |
| The translation does what Rattle's interpreter does | **Tested** on [its inputs](rattle/slab/mir/cases.txt) in debug, release, AddressSanitizer, wasm32 and armv7, and [some of them](#which-cases-miri-runs) in Miri. [Safe Rust that makes the same calls](generated/slab/tests/interpreter.rs) to the store gets the same |
| The cache evicts the same groups as moq's formulas | **Tested** against [a plain model](slab/tests/cache.rs) that adds up all groups each time. We wrote that model too, so moq's own cache is not compared |
| [`rattle-slab`](slab), the same in safe Rust, copies to `Bytes` for who needs an owner | **Tested**. It forbids `unsafe` |

**What isn't here.** The rest of moq's cache works on the state of tracks and groups, so [the track engine](#tracks) has it: budgets for each session, floors and holds, encoders, and dropping the front of a group that still grows. A pin ends when its group expires or its track closes, as in moq, so it is no way to keep bytes for the kernel: that needs a `SliceRef` of the store, which the cache doesn't lend yet. And moq has no slabs to run out of, so which groups go for one is our choice, and only [tested](slab/tests/cache.rs).

`just rs-bench slab` compares the store with moq's two ways to share a growing frame: [`segment.rs`](slab/benches/moq/segment.rs), which has `unsafe`, and [`safe.rs`](slab/benches/moq/safe.rs), which copies for each reader. Both are moq's code, only formatted. moq also takes a lock around each call, which isn't counted. On a shared Xeon 6973P-C, in 64 KiB slabs, the median of three runs, without LTO:

| 50 chunks of 1,200 bytes | moq, `unsafe` | moq, safe | `StreamSlab` |
|---|---|---|---|
| 1 reader | 4.4 µs, 26k instructions | 2.6 µs, 41k | **1.8 µs**, 16k |
| 8 readers | 12 µs, 66k | 13 µs, 246k | **3.1 µs**, 49k |
| 64 readers | 69 µs, 391k | 173 µs, 1,908k | **15 µs**, 315k |

| 32 whole frames | moq, a copy each | `StreamSlab` |
|---|---|---|
| of 160 bytes | 0.73 µs, 12.5k instructions | **0.40 µs**, 5.5k |
| of 1,200 bytes | 1.7 µs, 18.8k instructions | **1.3 µs**, 9.3k |

| Writing 64 KB to a full cache of 16 MiB | with room in its slabs | with too few slabs |
|---|---|---|
| in frames of 160 bytes | 13 µs | 35 µs |
| in frames of 1,200 bytes | 6.4 µs | 11 µs |

- **Memory.** Each writes the 60 KB of a frame once. `safe.rs` writes them again for each reader, 3.9 MB for 64. `segment.rs` allocates 53 times for a frame, and moq's small frames once each. The slabs never do once they are warm. For 64 readers they also do 0.7 times as many loads as `segment.rs`, and 0.3 times as many stores.
- **Instructions.** What runs for each reader is `slice`, `get` and `release`. They are `#[inline]`, which took two fifths off at 64 readers.
- **Time.** At 64 readers the slabs run 0.8 times as many instructions as `segment.rs` in a quarter of the time. We think that is the locked add with which a `Bytes` counts its readers, where a `SliceRef` has a plain one, but this machine has no performance counters to show it.
- **A full cache.** When its slabs run out it looks at all groups, and then frees a sixteenth of the slabs at once, so that few writes have to. Give it more slabs than `capacity` needs, and it never does.

## Collections that can run out of memory

Rattle's `VecDeque` and `HashMap` abort when there is no memory for a new element. [`rattle/fallible_collections`](rattle/fallible_collections) has two that give the element back instead, on the pinned Rattle as it is. [`FallibleDeque<T>`](rattle/fallible_collections/src/deque.rt) is a ring, and [`FallibleMap<K, V>`](rattle/fallible_collections/src/map.rt) a hash table with a seed from its host. Both are over `std::slot::Slots`.

```rattle
let mut waiting: FallibleDeque<Packet> = FallibleDeque::new();
if let Err(packet) = waiting.try_push_back(packet) { shed(packet); }
let mut peers: FallibleMap<u64, Peer> = FallibleMap::new(SeededState { key0, key1 });
let Ok(had) = peers.try_insert(id, peer) else { return refuse() };
```

| Claim | How we know |
|---|---|
| **No operation aborts for a lack of memory.** A failed `try_reserve`, `try_push_back`, `try_push_front` or `try_insert` changes nothing, and the last three give back what they got | **Proven**, by [the list of what the crate may do](rattle/fallible_collections/specs/Allows.antt) and each `ensures`. A drop of a `T`, `K` or `V`, or a method of a `K` that isn't ours, may do whatever its own crate says |
| The deque holds the list that its operations say, from either end | **Proven** ([`Rings.antt`](rattle/fallible_collections/specs/Rings.antt)) |
| **The map has each key once,** `get`, `get_mut` and `remove` find a key exactly if it is there, and no operation changes what another key has | **Proven** ([`Maps.antt`](rattle/fallible_collections/specs/Maps.antt)). Its order isn't specified |
| Dropping either one empties it first, so nothing in a slot leaks | **Proven** |
| After `try_reserve(n)`, `n` more need no memory | **Tested** only, [with an allocator that refuses all](generated/fallible_collections/tests/refuse.rs). No contract says it, so a proof still has to handle each error |
| No panic, no overflow and no index out of bounds, each function ends, and none makes a system call but for memory | **Proven**, for a 32-bit and a 64-bit `usize`, though `core`'s own proof is only about 64 bits |
| A tag is the SipHash-2-4 of a key's bytes under the seed | **Proven**, by [`kuic_tokens`](rattle/kuic_tokens/src/siphash.rt). That a peer who doesn't know the seed can't pick keys that collide is **trusted** to SipHash, and that the seed is random and secret is up to the host |
| The translation does what Rattle's interpreter does | **Tested** on [its inputs](rattle/fallible_collections/mir/cases.txt) in debug, release and AddressSanitizer, on [some of them](#which-cases-miri-runs) in Miri, and by hand on wasm32 and armv7, for which `just ci` [only builds it](#which-tests-run-on-32-bits) |
| They answer as Rust's `VecDeque` and `HashMap` do | **Tested** on the same inputs, and on [100,000 random scripts](generated/fallible_collections/tests/cases.rs) for the deque and for each of two types of key, 1,000 of them in debug and 20 in Miri |
| In the generated Rust a refused allocation is an error too, and nothing leaks | **Tested**, by [an allocator that refuses each allocation of a script in turn](generated/fallible_collections/tests/refuse.rs), alone or with all after it, and counts the blocks that are left. AddressSanitizer and Miri run it too |

- **A key is its bytes.** [`MapKey`](rattle/fallible_collections/src/key.rt) gives them for `u32`, `u64`, `u128`, `[u8; N]`, `Vec<u8>` and `&[u8]`, so a borrowed key finds an owned one. Two types with the same bytes are the same key, so don't mix them in one map.
- **Churn takes no memory.** A removal moves later entries back instead of leaving a mark, so only growth allocates. A quarter of the table stays free. A key that is new is probed for twice.
- **Growth copies.** `Slots::try_grow` may abort by its own contract, so both take a new block and move all to it, and have two blocks for that long.
- **Not here:** iteration, `retain`, shrinking and an entry API, nor the deque's `back`, `front_mut`, `back_mut`, `insert`, `remove` and access by index, which some users of `VecDeque` need first. Neither has a `destroy_empty`, so it has to hold values that are `Drop` to go away. Nothing bounds how much a peer makes you hold, so [the caller has to](rattle/GUIDE.md#memory). How long a probe gets isn't proven, and we haven't measured either against Rust's.
- `mir2rs` exports no type parameters, so Rust gets [`ByteDeque` and `ByteMap`](rattle/fallible_collections/src/exported.rt), of byte strings.

## Workers

[`rattle/worker`](rattle/worker) asks whether moq needs state that its threads share. Each worker thread owns an [`Engine`](rattle/worker/src/engine.rt), native Rattle behind `&mut self`: the newest groups of each track in a [slab](#slabs), and who reads them. [`rattle-worker`](worker) joins them with two bounded queues between any two workers, in Rust. They carry publishes, subscribes, evictions and hand-overs of a track to another worker. No engine has a lock or an atomic.

Another worker is a reader whose transport is a queue. If that queue is full, nothing waits and nothing is stored for it: its place in the track stays where it is, until newer groups overwrite the ones it still needs. So the oldest groups are dropped first, and counted.

**Quiet tracks can't keep the slabs.** A slab is only used again once all of its groups are gone, so a few bytes that stay could keep 256 KiB. If no slab is free, [the table](rattle/worker/src/shelf.rt) moves groups to the heap until an eighth of the slabs is, the smallest first, as [`moq_track`](#tracks) does. A group moves once at most, also while many readers send it. If all groups have more than half of the bytes that the slabs may take, none moves, and new ones are lost.

| Claim | How we know |
|---|---|
| No panic, no overflow and no index out of bounds in the engine, and each function ends | **Proven** by Rattle, about its MIR, for a 32-bit and a 64-bit `usize` |
| The engine's [table](rattle/worker/src/shelf.rt) has every `SliceRef` that is out, each once, so none leaks or goes back twice | **Proven** ([`AllOut`](rattle/worker/specs/Lib.antt)) |
| While all groups, each counted once and with those that readers still send, have at most **half** of the bytes that the slabs may take, a group that fits in a slab is only lost for a lack of memory. That holds for any sizes, in any order | **Proven** for each call of the table (`full`, on [`put`](rattle/worker/src/shelf.rt)). Above half it isn't true: 256 groups of just over half a slab take all 256 slabs |
| The groups on the heap have at most half of the bytes that the slabs may take, so both together at most 1.5 times | **Proven** (`few`), without what the allocator adds |
| A new track gets all of its groups after [400 quiet ones](worker/tests/quiet.rs) | **Tested** with the sizes of [the report](https://github.com/kixel-ai/rattle2/issues/117), and lost each one before |
| The table gives a reader the bytes that were put there under that number, whatever else changed | **Proven** for each call of the table. That the engine asks for the right cell is **tested** |
| Each group from where a reader [starts](rattle/worker/src/cursor.rt) to where it is counts as taken or as lost | **Proven**, as an invariant of the type. That a taken one was sent is **tested** |
| No path through the engine drops a reader that it took out of a list, or a track that another worker has to hear of | **Proven** by [linear types](rattle/worker/src/owed.rt): a path that forgets one doesn't compile. That it goes to the right list is **tested** |
| The table does what [a plain list](rattle/worker/src/quiet.rt) does, with few and small slabs | **Tested** on 206 inputs, in Rattle's interpreter and in the translation |
| After any hand-overs, evictions and full queues, every reader gets the newest group | **Tested** on 206 inputs, in Rattle's interpreter and in the translation, and on 500,000 random ones without proofs. This is not proven |
| The queues, the sleep and the wake | **Tested**, and the queue has `unsafe`: by [threads](worker/tests/threads.rs) in ThreadSanitizer and AddressSanitizer, and by one queue between two threads in Miri. ThreadSanitizer sees a race if either `Release` in the queue is `Relaxed` |

### Against moq

`just rs-bench worker` publishes `chat` messages of 300 bytes, a group each, to readers of one track. The benchmarks have four designs, of which it compares the first two:

- **engines**, one per worker, as above.
- **moq**, moq-net's `track::Producer` and `Subscriber` [at `34c9411`](https://github.com/moq-dev/moq/tree/34c9411dce8ed3830d034a0c8575f1771139c344), which all threads share.
- **ring**, the least that a shared lock-free ring could cost if each reader takes a `Bytes`, as moq's do.
- **lent**, the same if a reader only borrows. Neither ring evicts, expires, subscribes or hands over, so a real one costs more.

| Instructions for each message and reader | 1 worker | 4 | 16 |
|---|---|---|---|
| engines, 512 readers in all | 348 | 356 | 417 |
| moq | 15,698 | 15,698 | 15,699 |
| ring | 82 | 83 | 84 |
| lent | 44 | 44 | 45 |
| engines, 64 readers in all | 353 | 415 | 911 |
| moq | 16,041 | 16,043 | 16,052 |
| ring | 91 | 93 | 102 |
| lent | 50 | 52 | 61 |

`swole sim` counts these on one thread, all workers in turn, so moq's locks are never contended here. It now fetches [a later moq](snek.toml), and counted 0.6% less for that one with the probes that the harness of `moq_track` patched into it then. The other three stay the same.

| Time for a message to 2,048 readers | 1 worker | 4 | 16, on 8 cores |
|---|---|---|---|
| engines | 31 µs (31 to 31) | 8.6 µs (8.4 to 58) | 17 µs (16 to 63) |
| moq | 5.5 ms (4.3 to 7.3) | 7.1 ms (6.5 to 9.6) | 7.5 ms (7.3 to 7.7) |
| ring | 20 µs (20 to 21) | 36 µs (29 to 36) | 36 µs (32 to 41) |
| lent | 2.7 µs (2.7 to 2.8) | 1.1 µs (1.0 to 1.1) | 13 µs (8.9 to 66) |

This is throughput, with up to 16 messages on their way. It is the median and range of five runs of `swole bench`, which used the 8 fast cores of a Core Ultra 7 270K Plus. Others used the machine too, with a load of 7 to 27, which is where the slowest runs come from.

| Wait of a reader at 50 messages a second, 2,048 readers | 1 worker | 4 | 16 |
|---|---|---|---|
| engines, median / 99% / worst | 0.05 / 0.25 / 0.38 ms | 0.03 / 0.25 / 0.29 ms | 0.04 / 0.30 / 0.42 ms |
| moq | 2.7 / 5.4 / 9.4 ms | 2.6 / 5.6 / 10 ms | 3.0 / 6.5 / 12 ms |
| ring | 0.03 / 0.24 / 0.31 ms | 0.09 / 0.41 / 0.48 ms | 0.10 / 0.40 / 0.44 ms |
| lent | 0.02 / 0.04 / 0.05 ms | 0.07 / 0.21 / 0.25 ms | 0.10 / 0.23 / 0.26 ms |

Each is the median of five runs of 50 messages, on all 24 cores. They vary with what else the machine does: in an earlier five runs the medians of the engines were 0.2 ms, and the worst of moq 59 ms. The engines and rings differ by less than that.

| Heap with 2,048 readers | 1 worker | 4 | 16 |
|---|---|---|---|
| engines | 0.34 MB | 0.59 MB | 2.3 MB |
| moq | 19 MB | 19 MB | 19 MB |

**What another worker costs.** For each message that crosses, two copies: into the queue, and out of it into the other worker's slab. After that its readers share one. With the reader there, that is:

| Bytes in a message | 64 | 300 | 1,200 | 16,000 |
|---|---|---|---|---|
| Instructions, where a byte copied counts as one | 1,221 | 1,327 | 1,502 | 33,319 |

So 300 bytes cost about 1,000 instructions for each worker, and each of its readers 350. Memory grows with the workers too: each keeps its own copy of a track's newest groups, and 16 workers have 240 queues.

**Is a shared ring needed?** Not for this workload.

- **The engines beat moq's model at every count of workers,** by 18 to 45 times in instructions and more in time. **Most of that isn't the sharding.** One worker shares nothing, and the gap is there already: moq's readers have ranges, expiry, statistics and groups that still grow, and an engine has none of these. Sharding costs instructions, 2% to 20% at 512 readers. What it gives is that time falls with more workers, by 3.6 times on 4, where moq's rises.
- **A ring could be faster still,** but only if readers borrow from it. If each takes a `Bytes`, all threads write to the same count, and 4 workers are slower than one. A ring that lends has to know when the last reader is done, which `lent` leaves out, and which is the hard part to prove.
- **It has little left to win.** Taking a whole relay, moq's [ring spike](https://github.com/moq-dev/moq/pull/13201) counts 110,000 to 125,000 instructions for each frame, on Arm. An engine's 350 are 0.3% of that. [In a real relay](#in-a-relay), engines and rings are within 5% of each other.
- **A ring would pay** for groups of many kilobytes on many workers, which it doesn't copy, or for tracks with only a few readers on each worker, as with 64 readers on 16.

**Limits.** This is a model, without sockets, QUIC or tokio, and with one track. A group is one frame, and there is no expiry, no priority and no group that still grows. If a track moves twice within a few messages, a reader can lose groups, which it counts. An engine that takes on the rest of moq's features will cost more than 350 instructions.

## kongest

| Claim | How we know |
|---|---|
| No function in [`kongest`](rattle/kongest/src) panics, overflows, divides by zero or indexes out of bounds, and no float operator gives a NaN | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Every function in it ends, except `clone_box`, which copies a controller behind a `dyn` | **Proven** |
| BBR3's window is never below 4 datagrams, nor CUBIC's below 2. BBR3's send quantum is 1,200 bytes to 64 KiB | **Proven** |
| A bucket never holds more than its burst, and holds no credit while it is in debt. At a given rate, a packet only leaves once all before it are paid for. The time to earn some bytes is rounded up, by less than a nanosecond | **Proven** |
| The port does what moq's `kongest` does | **Tested.** Both give the same answers to 2.2 million calls, from a [simulated bottleneck](parity/kongest/src/simulate.rs) that runs each controller on 14 paths. Of six planted mistakes in the port, five fail that test. A 1% change to how fast the delay detector's threshold falls passes it |
| [`kio::clock::Instant`](rattle/kio) and [`rand_pcg`](rattle/rand_pcg) stand in for the real crates | **Tested** against them on [557 calls](parity/stand_ins.txt). Three planted mistakes all fail that test |
| BBR3 and CUBIC are good congestion controllers | Neither |

A few things differ from moq's code. The struct that holds each bandwidth, gain or time also states how large it can be, which is what rules out a NaN. Many counters saturate where moq's would panic in a debug build. CUBIC takes an MTU of 0 as 1. Its cube root is the nearest float, where Rust's depends on the platform. `lab`'s controllers aren't ported. Unlike moq's code, the port keeps what several packets or ACKs would work out again: the pacing rate in whole bytes, the burst, the bytes a delayed ACK may hold back, and CUBIC's curves.

[`just kongest`](rattle/kongest.sh) proves it and makes both comparisons. `just ci` makes only the second, from what the first recorded. `just drift` lists the files that [we ported](rattle/kongest/snek.toml) and have changed on moq's `main` since.

### Inside moq

`mir2rs` can't export a trait object or a `Duration`, so a second proven crate, [`facade`](rattle/kongest/facade/src/main.rt), has a plain type for each controller, which takes times as integers. [`generated/kongest`](generated/kongest) is its Rust. [One file](generated/kongest/moq/translated.rs), which is only tested, puts that behind moq's own types and traits, so no code that uses `kongest` changes.

We ran that in a copy of moq at [`7274b5e`](https://github.com/moq-dev/moq/tree/7274b5ec45122df3e38b0712f8ce0416d17b1f78), in two ways:

- **`replace`**: moq gets the translation wherever it makes BBR3, CUBIC, their `Delivery` or a `Pacer`. 23 of its tests fail if one `<` is translated as `<=`.
- **`lockstep`**: moq's own code runs, and asks the translation the same. The first answer or counter that isn't the same, to the last bit, panics. That same mistake fails 637 tests.

| **Tested**, each both ways | `replace` | `lockstep` |
|---|---|---|
| `kongest`, `kuic`, `moq-tokio` and `moq-uring`, in debug, with `lab` | All 2,340 pass | All 2,467 pass |
| `kongest` and `kuic`, in release | All 1,539 pass | All 1,666 pass |
| The same, with AddressSanitizer, but for 7 of `kuic`'s that leak in the original too | All 1,533 pass | All 1,660 pass |
| `just rs quic-sim`, 4,096 random connections and the long comparisons | Pass | Pass |
| `bench/cc-sim`, which compares stacks behind a bottleneck | The same scorecard | The same scorecard |
| `kongest` and `kuic` on ARM64 Linux, in release | Not run | All 1,666 pass |

- The port has followed moq to [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987), where only `lockstep` in debug ran again: all 2,594 pass.
- 127 tests read or write private fields of moq's, so `replace` leaves them out. Once such a test changes moq's state itself, `lockstep` stops comparing, as it does in 60 of `kongest`'s.
- The [`_ablation`](https://github.com/moq-dev/moq/blob/7274b5ec45122df3e38b0712f8ce0416d17b1f78/rs/kongest/Cargo.toml) switches aren't ported. With one, `replace` runs moq's own BBR3. `cc-sim` sets one on each BBR3, so there only `lockstep` says anything about it.

**It takes fewer instructions**, by `swole sim` on x86-64:

| Against moq's own | Instructions |
|---|---|
| `kuic`'s 166 benchmarks, whose controller does nothing, so only `Delivery` differs | -0.2% to +0.1%, median 0 |
| 8 of those with BBR3 as moq configures it | -2.1% to 0%, median -1.0% |
| [Only a controller](generated/kongest/moq/congestion.rs), sending 10,000 packets over a bottleneck | BBR3: -30% to -16%. CUBIC: -17% to -5% |

Most of that is not from Rattle: before the port kept those values, it took 3% fewer to 2% more. moq's own Rust could keep them too.

- With one packet an ACK, BBR3 but for its pacer goes from 13.1 to 8.6 million. The rate sample stays a local, and the bandwidth's product with the ACK delay is only worked out when one of the two changes.
- Its pacer's `delay` goes from 5.3 to 3.6 million. It divides 64 bits, not 128, whenever they are enough, and a new burst is only worked out for a new rate.
- BBR3's gain is smallest with 64 packets an ACK, where less of the work is on ACKs.
- CUBIC gains least with one packet an ACK, as it then still works out its curves for each packet.
- Each loss event allocates once, for the list of its packets, where the original never does. The benchmark's executable has 10% more code.

**So moq keeps its own `kongest`**, to get the same optimizations by hand, and `lockstep` checks it against the translation. To ship the translation instead, moq's next breaking release would have to say:

- `kongest`, and all that uses it, no longer compiles for 32-bit targets but wasm32 and armv7. moq ships its CLI and its Android library for armv7, where we test `kongest` alone and not inside moq.
- `kio::clock::Instant` gets `to_nanos` and `from_nanos`, which only `kio` has now.
- What moq's debug builds panic at, such as a counter that overflows, saturates.
- What isn't proven, such as running out of memory, aborts rather than panics.
- `Debug` of `Delivery` and `Pacer` leaves out their private fields.
- CUBIC takes an MTU of 0 as 1.

## Wire codecs

moq's sans-IO core at [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987), in seven crates: [`kio`](rattle/kio)'s clock, [`kixel_net`](rattle/kixel_net)'s paths, prefixes, identities, nodes, rates and grants, [`moq_coding`](rattle/moq_coding)'s varints, versions, times and ledger, [`moq_framing`](rattle/moq_framing)'s SETUP for either protocol, and the messages of [`moq_ietf`](rattle/moq_ietf) (moq-transport drafts 18 to 23) and [`moq_lite`](rattle/moq_lite) (moq-lite 01 to 07, and the link between two relays, `kixel-00-wip`, whose types of streams and datagrams start at 0x20 and whose messages are lite-07's). [`moq_wire`](rattle/moq_wire) is what Rust can call: the messages of [moq-lite](rattle/moq_wire/src/messages.rt) and of [moq-transport](rattle/moq_wire/src/drafts.rt) as plain values, and [paths](rattle/moq_wire/src/path.rt).

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| A message reads back as it was written, and leaves the bytes behind it | **Proven** for those below, if the caller keeps what encoding doesn't check, which each message's `Keeps` says |
| The same for all other messages | **Tested** |
| What path prefixes grant | **Proven**, [as below](#authorization) |
| What [the ledger, live ranges, rates](rattle/moq_wire/src) and the rest answer | **Tested**. Their proofs only say that they end and don't panic |
| Both do the same as moq's own crates | **Tested** by [`just parity moq_wire`](parity/net/src): 4.2 million messages, 3 million of them valid and at least 38,000 of each kind, 500,000 streams of announcements, and 500,000 random scripts for each of eleven other parts. Private parts of `moq-net` too, in a copy that has our tests in it |

| Proven to read back | |
|---|---|
| moq-lite | `SUBSCRIBE` of lite-07 with any ranges, `SUBSCRIBE_START`, `_END`, `_DROP` and `_SKIP`, `FETCH`, `GROUP`, `TRACK`, `TRACKS`, `DATAGRAMS` and its update and info, a datagram, `ANNOUNCE_REQUEST`, `ANNOUNCE_OK`, `PROBE`, `GOAWAY`, `AUTH`, `AUTH_ERROR`, the session's info, and the type of each stream |
| moq-transport | `REQUEST_ERROR`, `GOAWAY`, `PUBLISH_DONE`, a subgroup's header, an object datagram, the header and objects of a fetch, and the location filters |
| Both | varints, strings, paths, chains of hops, and lists of versions |

Not proven to read back, among others: moq-transport's `SUBSCRIBE`, `SUBSCRIBE_OK`, `PUBLISH` and `FETCH`, whose parameters are a sorted list, and moq-lite's `SETUP`, `SUBSCRIBE_UPDATE`, `TRACK_INFO`, announcements, and the relays that a track came through (`SUBSCRIBE_PATH` and `DATAGRAMS_PATH`). `SUBSCRIBE` is only proven for lite-07, and where a live join's limits are whole milliseconds, which is all that the wire has.

**The Rust is tested** on [its recorded inputs](rattle/moq_wire/mir/cases.txt), with moq-net's fixtures and fuzz regressions among them: it, Rattle's interpreter and moq's own crates give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [some of these](#which-cases-miri-runs).

No contract speaks of defaults, or of what a log may show, such as a credential. Those are only **tested**, by the recorded inputs.

**It takes fewer instructions**, by `just rs-bench moq_wire`:

| | moq's own | port | |
|---|---:|---:|---:|
| Reading and writing five moq-lite messages | 6,672 | 6,647 | 0% |
| Three moq-transport messages | 6,683 | 6,593 | −1% |
| Scripts of paths and prefixes | 4,395,837 | 3,948,629 | −10% |
| Live ranges | 10,394,940 | 8,554,875 | −18% |
| The ledger | 5,866,855 | 5,102,149 | −13% |
| Its steps for 2,000 groups in order | 1,148,093 | 898,183 | −22% |
| The same, with 10 in 256 late | 1,376,773 | 1,103,444 | −20% |
| With 100 in 256 late | 3,072,850 | 2,159,756 | −30% |
| Object properties | 5,615,457 | 4,064,052 | −28% |
| Namespace requests | 6,390,492 | 6,329,080 | −1% |

The last two took 30% and 45% more than moq's until [the port stopped allocating for them](#what-each-lever-is-worth). It still allocates each path, where moq keeps short ones inline.

A few things differ from moq's code. Nothing reads or writes `bytes::Bytes`: a message borrows its text and payload from what it was read from. A caller passes in random numbers. Arithmetic saturates where moq's would panic in a debug build, and a varint is made with arithmetic, not bit operations. `Properties` and `Parameters` are lists in order. `ietf/request_update`, `PeerSetupState` and `PeerImplementation` aren't ported. Nor are what moq-net only uses around its codecs: which extensions a session offers, how much memory a ledger's run takes, and a `Timestamp` of its jittered clock.

## Other languages

[`rattle2-moq`](ffi/src/lib.rs) only re-exports what these crates have, and [rust2](https://github.com/kixel-ai/rust2) writes the TypeScript. C, C++, Go and Python get [the same crates from `snek ffi`](#a-library-of-several-crates), without that Rust:

- [moq-lite's messages](rattle/moq_wire/src/messages.rt) of `moq_wire`, as plain values. The tests of each language send `GROUP`, `PROBE`, `AUTH_ERROR` and datagrams, and none of the others yet
- the frame [cache](#slabs) of `slab`
- `auth`: [what `moq_auth` decides](rattle/moq_auth/src/decide.rt) of scopes, claims, grants and leases, from texts, numbers and lists. Signatures, JSON, HTTP and clocks stay in the language that calls it
- `mux`: [`moq_mux_core`'s parsers](rattle/moq_mux_core/src/whole.rt) for units, fragments and timestamps. A parser gives offsets into the buffer that it got, so no payload is copied out

```ts
const answer = read("Lite07", "Datagram", bytes); // rattle2-moq in a browser or Node, over a .wasm
if (answer.ok && answer.value.message.tag === "Datagram") {
	const { subscribe, timestamp, payload } = answer.value.message._0;
}
```

```python
from rattle2_moq import wire
group = wire.Group.from_fields(3, 70_000, 0)  # subscribe, key, frame_start
wire.write(wire.Version.LITE07, wire.Message.new_group(group)).read()  # a memoryview, where the bytes lie
```

| Claim | How we know |
|---|---|
| None of it panics, overflows or reads out of bounds, and all of it ends | **Proven** by Rattle, about the MIR of the four crates alone. On wasm32, [that isn't a whole proof](#what-is-proven-and-what-is-only-tested) |
| These messages are those that `moq_lite` reads and writes | **Tested**, against [Rattle's interpreter and moq's own answers](generated/moq_wire/tests/interpreter.rs). No contract says so |
| [What a token grants](#authorization), and [where samples are](#media-parsers), are as those sections say | **Proven** by Rattle for `Claims::authorize`, `Scope::allows`, `Scope::authorize`, `fragment_frames` and the lists of units themselves, about their MIR |
| TypeScript in Node and in headless Chromium, and Python, give what Rust does | **Tested** by [`ffi/test.sh`](ffi/test.sh), on the same 24,096 reads, 640 writes, 4,000 calls to a cache that is mostly full, and 33,480 calls of 68 functions of `auth` and `mux`: the inputs recorded from moq and random ones |
| C, C++ and Go do | **Tested**, [as below](#a-library-of-several-crates), against Rattle's interpreter |
| Other browsers do | Not tested |

That test found a difference that no test of Rust alone had: a declared length above 2^32 is cut off where a pointer has 32 bits, so TypeScript reported another one than Python. `ReadError` no longer has it.

**What it costs.** `just ffi-measure` counts all of this, with fat LTO:

| Bytes of .wasm | `opt-level = 3` | Gzipped | `"z"` | Gzipped |
|---|---|---|---|---|
| All | 643,185 | 208,065 | 454,671 | 164,089 |
| Messages alone | 392,773 | 126,043 | 272,953 | 98,775 |
| Cache alone | 101,167 | 37,828 | 91,895 | 36,460 |
| `auth` alone | 211,853 | 77,914 | 177,353 | 69,139 |
| `mux` alone | 136,506 | 51,906 | 119,017 | 48,119 |
| None: rust2's own code and `std` | 53,707 | 21,040 | 50,868 | 20,386 |

It is built with `simd128`, so it needs Chrome 91, Firefox 89 or Safari 16.4. Each browser that has WebCodecs' `VideoDecoder` has it. To find a unit then takes 164 ns from Node. It took 301 ns with a loop over bytes, and 593 ns by [the search for start codes](#whole-streams) without the registers.

`read` and `write` take any message, so a page that reads one kind has the code of all. Before, `moq_wire` had only the four kinds that the tests send, and took 98,785 bytes at `opt-level = 3`, 36,588 gzipped.

| With a payload of 1,200 bytes | Calls into the .wasm | Bytes in | Bytes out | Copies of the payload by Rust | Rust | Node | Python |
|---|---|---|---|---|---|---|---|
| Read a `GROUP` | 1 | 18 | 32 | | 9 ns | 0.1 µs | 0.3 µs |
| Write one | 2 | 28 | 18 | | 34 ns | 0.3 µs | 0.3 µs |
| Read a datagram | 2 | 1,217 | 1,233 | 1 | 24 ns | 1.0 µs | 0.5 µs |
| Write one | 2 | 1,245 | 12 | 2 | 56 ns | 0.4 µs | 0.5 µs |
| Put a frame in the cache | 1 | 1,216 | 4 | 1 | 27 ns | 0.1 µs | 0.2 µs |
| Get one | 2 | 16 | 20 | 1 | 3 ns | 0.4 µs | 0.2 µs |
| Find the sample of a fragment | 2 | 1,325 | 38 | 0 | 93 ns | 0.5 µs | 0.5 µs |
| Find an Annex B unit | 2 | 1,216 | 17 | 0 | 28 ns | 0.2 µs | 0.3 µs |
| Rescale a timestamp | 2 | 32 | 42 | | 9 ns | 0.2 µs | 0.2 µs |
| Authorize a path | 5 | 80 | 28 | | 198 ns | 1.2 µs | 0.8 µs |

- **The second call frees** the buffer that Rust returned.
- **Python copies no payload itself**: Rust reads its `bytes` in place, and it gets a `memoryview` of Rust's buffer. `bytes(view)` is one more copy. JavaScript always copies in, and out only for a record or a `slice()`.
- **Rust's copies** were counted in Python's library, and the .wasm has the same Rust. To write a datagram takes two, as rust2 first makes a `Message` that Rust owns. To get a frame takes one that Rust alone doesn't need, as rust2 returns no borrow.
- **The times are rough**, from a shared host, where they varied by up to three times.

**What still stands in the way:**

- A `GroupId`, a `TrackId` and a `Frame` have padding, so rust2 makes each a handle on the heap and not a value.
- The rust2 that we pin returns the `&mut [u8]` of `StreamSlab::tail` as a copy, so what other languages write to it is lost. Newer ones lend it, but only to read. That's why `StreamSlab` isn't exported. [`snek ffi`'s Python](#python) can write to it.
- `messages.rt` has its own type for most messages, such as `Datagram` and `Subscribe`. Those of `moq_lite` borrow or keep an invariant, and rust2 has no records that do.

### Beside moq's own TypeScript

`just ffi-js` gives the same calls to [`moq/js`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987/js) and its separately pinned [`moq/js` net sources](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e/js). The run covers 6,234 auth and 587 mux inputs. The [web report](#sizes-and-times) also covers wire codecs, QMux, route and track scripts and application fixtures. It needs the network, so `just ci` doesn't run it. This is **tested** only. We check the wrapper’s exact refusal code and message against the Rust vectors. JS has different errors, so the common check is acceptance or refusal. It has no parser for Annex B or AV1 units to compare with. The paired wire corpus covers every message kind that has a `moq/js` codec, while Rust-only and decode-only operations remain explicitly labeled.

[A rule](parity/js/compare.ts) explains each difference, and anything else fails. The caller-facing `Claims.validate`, `Scope.validate` and `Grant.validate` paths account for 747 recorded inputs in this corpus. We copy none of the known differences:

| | `moq/js` | Calls |
|---|---|---|
| `GrantSchema` | Doesn't look at the clock, so it takes an expired grant | 34 |
| `GrantSchema`, `ScopeSchema`, `Claims` | Count a list of over 1,024 prefixes as it is written. Ours counts a token's and a scope's in `Fields.read`, and a grant's without what it says twice | 3 |
| `Scope.allows`, `ScopeSchema`, `GrantSchema`, `writtenAccess` | Read the pattern `foo/**` as `foo`, as a parsed key's scope has it. Ours take prefixes alone, as Rust does, and `Fields.read` or `read_pattern` gives those of a document. Unread, a pattern is refused, and `allows` nothing | 15 |
| `Timestamp.as` | Refuses a time or a timescale past 2^53 | 136 |
| | Gives fractions of a tick, where ours is the nearest tick | the rest |
| `decodeDataSegment` | Refuses a time past 2^53 | 4 |
| | Refuses a `trun` that has the first sample's flags only ahead of its table | 10 |
| | Refuses samples that don't follow each other from the start of the `mdat` | 4 |
| | Gives an empty list for a fragment without samples, where ours is an error | 13 |
| | Says 0 where a sample ahead of another has no duration, where ours is an error | 9 |
| | Takes a fragment without a `tfdt` as one at 0, or one without a `tfhd` | 2 and 1 |
| | Gives a negative time | 1 |
| | Rounds to microseconds, where ours keeps the track's timescale | the rest |

## Other languages without rust2

`snek ffi` writes the C, the C++, the [Go](#go), the [Swift](snek-ffi/swift/) or the [Python](#python) of a proven crate from [its package](#the-package-of-a-crate), with no `rustc` and no rust2. **What crosses is Rattle too**, a crate of small functions over the proven one and [its runtime](#who-may-use-a-handle), which Rattle proves too and [LLVM builds](#a-library-that-c-calls). So no such library has Rust in it. [One library may hold several crates](#a-library-of-several-crates), as `rattle2-moq`'s does for C, C++, Go and Python. Its TypeScript stays on rust2 until [its quest](quest/m13/README.md).

```bash
rattle/snek.sh ffi slab --lang c     # slab.h and snek/std.h in .tmp/ffi/slab, and the functions under them as Rattle in rattle/slab_c
just mir slab_c                      # prove those. Git has the result, so no later step needs Rattle
just c slab_c --target all           # libslab_c.so, .dylib, .dll and .a, for each platform
rattle/snek.sh ffi slab --lang cpp   # the headers of C, slab.hpp and snek/std.hpp
rattle/snek.sh ffi slab --lang go    # the headers of C, and a package for cgo
rattle/snek.sh ffi slab --lang swift # the headers of C, their Clang module and Swift
rattle/snek.sh ffi ffi --lang c      # one library of the crates that ffi/library.toml lists
```

```c
snek_status status = 0;
slab_Cache *cache = slab_Cache_new(65536, 64, 1 << 20);
slab_option_TrackId track = slab_Cache_open(cache, &status);
slab_option_GroupId group = slab_Cache_begin(cache, track.value, &status);
slab_Cache_push(cache, group.value, slab_Bytes_view(bytes, len), &status); // borrows C's bytes, which slab copies
slab_Bytes_ref chunk = slab_Cache_chunk(slab_Cache_as_ref(cache), group.value, 0, &status); // a borrow, and no copy
slab_Cache_push(other, newest, chunk, &status); // into another cache from where it lies
slab_Bytes *copy = slab_Bytes_clone(chunk, &status);
```

**What Rattle gives stays Rattle's, in every language**, until the caller converts it:

- **A type with memory is a handle**, `T`, and a borrow of one a `T_ref`, or a `TRef` in Go and Python. A function that takes a `String` moves the caller's, and one that takes a `&str` takes a borrow. So what one call gives goes into the next without a copy.
- **A type of numbers alone is a plain value**, which the language copies as its own.
- **Each conversion is a call.** `view` borrows the language's own bytes, text or numbers, and `clone` copies to a value of Rattle's. The documentation of each function says what passing its values copies and allocates.
- **Fields** are read by getters, where they lie. `from_fields`, `into_fields` and their like for the variants of an enum move and don't copy.
- **`==` and a hash** are there where Rattle derives the `==`, but no hash if the crate writes its own. A type that hides its fields only has them if it is `Copy` and has numbers alone, with no enum such as an `Option`.
- **Two libraries share no type.** Each has its own `Bytes`, and lends another a view, which copies what it keeps. So link all crates that an app uses into [one library](#a-library-of-several-crates).

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](#what-is-proven-and-what-is-only-tested) says | **Proven** by Rattle, for 64 bits. That ends at the MIR: no proof covers what LLVM makes of it, or C, C++ and Go |
| A C function calls the crate's only where its `requires` holds, stays in bounds and never overflows. It panics only if the crate may, as `boundary` does. Else it ends the process where C broke a rule that it can see, such as a null handle | **Proven** by Rattle, about the MIR of [each crate that `snek ffi` writes](rattle/slab_c). No contract says what a function gives back |
| Who may use a value that has a handle, and how long a borrow stands | **Proven** [of the runtime](#who-may-use-a-handle), for any number of threads |
| No function leaks what it takes, frees it twice or uses it after | **Checked by Rattle's compiler**, by types that are linear. No theorem states it. `unsafe` could get around it, so [a test](snek-ffi/tests/committed.rs) looks for it in all that `snek ffi` writes: no body has any |
| Each of the 1,468 C functions of `boundary`, `moq_wire`, `slab` and [a small library written by hand](rattle/lent) does what Rattle's interpreter does, through LLVM | **Tested** by [`snek-ffi/test.sh`](snek-ffi/test.sh), with AddressSanitizer in C and in the library: each call that the interpreter recorded. It fails if no test calls a function |
| Each of the 1,620 C++ functions over them does too, and every value is freed once | **Tested** by the same calls [from C++](snek-ffi/examples/replay/cpp.rs), also with AddressSanitizer |
| A string, a list, a message and bytes go from one call into another with no copy | **Tested** in [C](snek-ffi/replay/handles.c), [C++](snek-ffi/replay/handles.cpp) and [Go](snek-ffi/go/uses_test.go), by counting copies and allocations |
| A handle that moved, and a borrow whose value was changed, moved or freed since a function lent it, are refused, and not read | **Tested** there too, also from several threads |

**What C has to see to itself**, as nothing checks it:

- Each handle is freed once, also one whose value moved out, which stays as an empty shell. No thread uses a handle while another frees it, and no `T_ref` that `T_as_ref` made is used after that. A second free, and a use after one, are only seen with AddressSanitizer.
- Each `slab_hold` is released. A handle may be freed during one: nothing new may use its value then, and whatever ends the last use drops it, on its thread: a `slab_release`, a call through a borrow, or the free itself if both happen at once.
- `ptr` and `len` of a borrowed text or list are read before anything changes what lent it. If another thread may do that, `slab_hold` keeps the borrow until `slab_release`, and such a call fails meanwhile. A hold allocates nothing: the caller gives it room.
- What `view` borrows stays as it is for as long as anything borrows from it.

**Any thread may use a handle**, and many at once may read one. If its type isn't `Sync`, only one call at a time may use it, and another fails with a status, also one within the first. Each call then ends what the value lent before, also one that changes nothing. The header says so at each such type.

**A value that no type has ends the process**: an enum whose number no variant has, or null for a handle that isn't optional. `status_holder` gives no name of who else uses a value yet, so it is always null.

**C++ is a header over C's**, for C++23 with exceptions:

```cpp
slab::Cache cache = slab::Cache::new_(65536, 64, 1 << 20);
slab_TrackId track = cache.open().value;
slab_GroupId group = cache.begin(track).value;
cache.push(group, slab::Bytes::view(bytes));
slab::Bytes_ref chunk = cache.as_ref().chunk(group, 0).value(); // a borrow, and no copy
other.push(newest, chunk); // into another cache from where it lies
slab::Bytes copy = chunk.clone();
```

- A handle is a class that moves, never copies, and frees itself. A `T &&` parameter takes the value out of one. Plain values are C's own structs.
- What Rust's borrow checker would refuse throws a `snek::error`, and takes nothing from the caller.
- The methods that only borrow a value are those of its `T_ref`, and the others are the class's.
- Reads through `ptr` and `len` are as unchecked as in C, and so is a `T_ref` of `x.as_ref()` that outlives `x`.

[All that `boundary` gives C++](snek-ffi/surface/boundary.hpp) is there for a review to read.

**What it refuses, by name**, and the whole crate with it:

- a type that isn't `Send`
- a result that borrows from more than one value, from one that the call takes, or from a plain one
- a result that borrows what borrows itself or isn't `Sync`, and a `&mut` in a result of anything but bytes
- a type that keeps a borrow, inside another type or of what it got as a `&mut`
- a callback that takes or gives a borrow, and an optional callback
- for C, C++ and Go, a value that keeps a borrow of a handle, as `boundary`'s `Reader` does. No type of Rattle says yet that it goes before what it borrows from, once a handle owns both. Python has these
- an optional `&mut`, an optional borrow of a plain value, and one in a field
- a `&Vec<T>` or a `&String`, where a `&[T]` or a `&str` is fine
- an `Option` in an `Option`, or a `Result` in another type, if it has memory
- a struct without fields, an array without items, and two names that are the same in C

Five crates never crossed, as each exports one of those shapes: `comb`, `kodecs_h264`, `kodecs_h265`, `kodecs_rtmp_wire` and `moq_json`. `boundary` has more shapes than any other crate, to test `mir2rs`. [Eleven of its exports](snek-ffi/replay/refused.rs) are refused, [each by its reason](snek-ffi/tests/committed.rs), and [five more](rattle/boundary/snek.toml) for C. The tests here replay the rest.

rust2 has futures, callback traits and constants too, which we left out, as no proven crate exports any.

**A change that breaks callers is refused.** `snek ffi --lock` writes what a crate exports to its `api.json`, as for [`moq_wire`](rattle/moq_wire/api.json), [`slab`](rattle/slab/api.json) and [`ffi`'s library](ffi/api.json). Each later run compares C's declarations with those, the types that are the same in C, such as `Cache` and `Option<Cache>`, and which handles many threads may read at once. `--breaking` lets a change through, and `just ci` fails if the file isn't of the MIR. For `boundary`, whose examples may change, [its C surface](snek-ffi/surface/boundary.h) is there for a review to read.

**What it costs:** a handle for each value with memory, and one lock that a use of it takes twice, to begin and to end. A call that only reads a handle's own value takes [the lane past the lock](#who-may-use-a-handle) instead, unless something else had the value alone since the last one, and one that lends a field takes the lock once. A read through a borrow that a call lent, bytes or text as an argument, and a `&mut` still take it twice. That is still more than the Rust that C called before, which kept readers apart without a lock, and nothing for a function of numbers. These are from before there was a lane:

| From C, in ns and instructions | In Rust | In Rattle |
|---|---:|---:|
| Call a function of numbers | 0.4 / 9 | 0.4 / 9 |
| Read a field of a value | 12 / 85 | 32 / 185 |
| Borrow the bytes of a value | 12 / 104 | 33 / 205 |
| Borrow them, and compare them | 22 / 246 | 46 / 198 |
| Make a handle, and free it | 26 / 304 | 62 / 385 |

| | In Rust | In Rattle |
|---|---:|---:|
| `ffi`'s `.so`, in bytes | 1,943,824 | 1,128,096 |
| The `.so` of `moq_session` and `moq_ietf_session` | 1,760,224 | 1,432,616 |
| CPU time to build `ffi`'s | 16.2 s | 14.1 s |
| The same of the sessions' | 23.4 s | 20.8 s |

Medians on one core of a shared Core Ultra 7 270K, with fat LTO for the Rust and `-O3` for both. **Most of the difference is the lock**, about 20 ns for the two atomic exchanges of each time that it's taken and let go. The lane, getters that take the lock once, and holds in C's own room changed that, as `swole` measures calls of `moq_wire_c` and `boundary_c` on a busy Xeon 6973P-C, with the least of eight runs in turn:

| From C, in ns and instructions | Before | Now |
|---|---:|---:|
| Read a field of a value | 42 / 240 | **15 / 121** |
| Borrow the bytes of a value | 45 / 272 | 41 / 275 |
| Hold borrowed bytes, and release them | 42 / 323, and one allocation | 44 / 249, and none |
| Make a handle, and free it | 85 / 432 | 85 / 486 |

A call that lends has to say at which epoch, which only the lock tells it, so the lane doesn't help that one.

**To prove `moq_wire_c`**, the 1,143 functions that `moq_wire` makes, takes 13.4 s of CPU time for the theorem and 4.0 s for the MIR.

Both C and C++ copy a payload once for a push, a copied frame and a datagram read, twice for one written, and never for a borrow or a `GROUP`.

### A library of several crates

A `library.toml` lists proven crates and what the library exports of each. [`ffi`'s](ffi/library.toml) has `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`:

```toml
name = "rattle2_moq"

[[crates]]
crate = "slab"
module = "slab"               # the crate's name, without this
exports = ["slab::cache::*"]  # all of `[rs] exports` but the `interpreted` ones, without this
```

`rattle/snek.sh ffi ffi --lang c,cpp,go` writes its headers, its Go and one crate, [`rattle2_moq_c`](rattle/rattle2_moq_c), and `just c rattle2_moq_c` builds the shared and the static library. What one crate gives goes into another's function as it is:

```c
rattle2_moq_mux_to_length_prefixed(unit, &payload, &nal_error, &status);
datagram = rattle2_moq_wire_Datagram_from_fields(3, none, 4, payload, &status);            // moves mux's bytes into wire's message
rattle2_moq_slab_Cache_push(cache, group, rattle2_moq_Bytes_as_ref(bytes, &status), &status); // slab copies what wire wrote, once
chunk = rattle2_moq_slab_Cache_chunk(rattle2_moq_slab_Cache_as_ref(cache), group, 0, &status);
rattle2_moq_wire_read(version, kind, chunk, &read, &read_error, &status);                 // wire reads it where slab has it
```

- **A name has the library and the module in front**: `rattle2_moq_slab_Cache` in C, `rattle2_moq::slab_Cache` in C++ and `rattle2moq.SlabCache` in Go. What has no name in Rattle, such as `rattle2_moq_Bytes`, is the library's, and all crates share it.
- **One program.** `snek ffi` [joins](rattle-ir/src/join.rs) the crates' interfaces, and refuses two that differ under one path, as if two versions of a crate were proven. The crate that it writes uses all of the listed ones, so Rattle proves them together, and what two of them use is there once.
- **A type belongs to the crate that declares it.** `moq_session` and `moq_ietf_session` both name streams by `session_edge::Stream`. If a library lists all three, `session_edge` has it, and a stream of one session goes into a function of the other. `session_edge` needs no proof of its own for that.
- **Refused, by name:**
  - a type that two modules would each define. The error says which crate to list, whose module then has it
  - two items with one name in one module
  - an export that the crate doesn't have, and a pattern without any
  - a crate with a [stand-in](#stand-ins) or a `#[global_allocator]` of its own

| Claim | How we know |
|---|---|
| Each of the four crates' MIR has what its section says | **Proven** by Rattle, and so are the library's C functions over them, as [those of one crate](#other-languages-without-rust2) |
| Each of the 960 C, 979 C++ and 916 Go functions of `ffi`'s does what Rattle's interpreter does | **Tested** by [`snek-ffi/libraries.sh`](snek-ffi/libraries.sh), with AddressSanitizer, on the 409 calls that the interpreter recorded of them. [Tests by hand](ffi/test.c) write and read a message of four kinds. It fails if no test calls a function |
| Bytes of `moq_mux_core` move into a message of `moq_wire` and stay where they are. `slab` copies what `moq_wire` wrote only into its slab, and `moq_wire` reads it there | **Tested** there in C, C++ and Go, by the address, and in C and C++ by counting allocations |
| A stream of `moq_session` is one of `moq_ietf_session` too | **Tested** in [C](snek-ffi/replay/sessions/test.c) and [C++](snek-ffi/replay/sessions/test.cpp). These are the only two crates whose exports share a type |

The 33,480 calls that TypeScript and Python make no longer go through C. They vary what the crates compute, which is the same MIR, and not how a value crosses. A few errors are in no recorded call, so nothing checks their numbers in C but [the shared generator's tests](snek-ffi/test.sh).

**How large it is** is [above](#other-languages-without-rust2). Most of it is a C function for each getter, constructor, comparison, hash and text for debugging of each type, and an app that links the static library only gets those that it calls. There is no `.wasm` of it any more, as `mir2llvm` has no such target. [`mir2wasmgc`](mir2wasmgc) is for a browser.

### Go

`snek ffi --lang go` writes a package over that C, for [cgo](https://pkg.go.dev/cmd/cgo): `go/slab/` with the headers it needs. The caller builds the library, and names it in `CGO_LDFLAGS`.

```go
cache := slab.NewCache(65536, 64, 1<<20)
defer cache.Free()
track, err := cache.Open() // an Option[TrackId], a plain value
group, err := cache.Begin(track.Value)
kept, err := cache.Push(group.Value, slab.Bytes_View(payload)) // borrows Go's bytes, which slab copies

chunk, err := cache.AsRef().Chunk(group.Value, 0) // an Option[BytesRef]: a borrow, and no copy
err = chunk.Value.Read(func(bytes []byte) { hash.Write(bytes) }) // where they lie
kept, err = other.Push(newest.Value, chunk.Value) // into another cache from there
bytes, err := chunk.Value.Copy() // Go's own

read, err := moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Group, moqwire.Bytes_View(wire)) // a Result
parts, err := read.Value.IntoFields() // moves the message out
sent, err := moqwire.Write(moqwire.Version_Lite07, parts.V0) // and into the next call
```

- **A `*T` owns a value.** `Free` ends it, or else the garbage collector does, which may take minutes. `Free` may be called again, and one during a call or a `Read` returns at once: the last user frees the value.
- **A `TRef` is a borrow**, which needs no `Free`, and keeps its lender from the garbage collector. It blocks nothing: a call that changes the lender ends it, and each later use returns `ErrOutlived`. Only during a `Read` does such a call return `ErrBorrowed`.
- **An `error` is only a call that Rattle's borrow checker would refuse**, and which did nothing: `ErrFreed`, `ErrExclusive`, `ErrBorrowed` or `ErrOutlived`. It never waits. What the crate itself returns as an error is in the `Result[T, E]`, a value.
- **`Copy`** makes a value of Go's own of text, bytes and lists of numbers, and `Read` looks at them where they lie. Only the function given to it may use the bytes, and only those of a `BytesMut` may be written to. Go can't check either, nor that what `Bytes_View` borrows stays as it is.
- **Go's `==`** only compiles where it is Rattle's too. Others, such as the ids of `slab`, have `Equal`, and `Hash` unless their crate has its own, and can't be the key of a `map`.
- **Left out**, and refused by name: callbacks, and what every language refuses. So `fanout` and `wait` don't cross.

**None of the Go is proven**, only [the C functions that it calls](#other-languages-without-rust2). [The tests](snek-ffi/go/) are part of [`snek-ffi/test.sh`](snek-ffi/test.sh), with AddressSanitizer and Go's own check of pointers:

- Go makes each call that Rattle's interpreter recorded of `boundary`, `moq_wire` and `slab`, and gets the same, through 1,422 functions. One that no test calls fails them.
- [Others](snek-ffi/go/uses_test.go) use values and borrows after and while another goroutine frees them, take them twice, panic in a `Read`, and leave them to the garbage collector.
- [One](snek-ffi/go/cut_test.go) has [a library written by hand](snek-ffi/cut/cut.c) cut a borrow of nothing from the end of Go's own bytes, as no proven crate has such a function yet. Go gets the address of a constant for it, as its garbage collector stops the program for one behind the bytes.
- On a Mac, where Go has no AddressSanitizer, they run without it. So nothing there finds a leak or a use after free.

**A borrow costs less than by rust2, and a message more**, as each message is a handle: about 190 ns with its memory in Go, the finalizer that ends it if nobody does, and the call that frees it. The CPU time of the whole process for each call and the `Free` of what it returned, with a payload of 1,200 bytes, by [the same benchmark](snek-ffi/go/bench_test.go) in the words of each:

| | In Rattle | In Rust | rust2 |
|---|---:|---:|---:|
| Call a function of numbers | 25 ns | 26 ns | 19 ns |
| Call a method | 69 ns | 48 ns | 41 ns |
| Borrow a chunk of `slab`, and look at it | 176 ns | 140 ns | 424 ns |
| Look at it again | 77 ns | 64 ns | |
| Borrow one, and copy it | 287 ns | 265 ns | 622 ns |
| Get a plain value | 113 ns | 87 ns | 191 ns |
| Make a handle, and free it | 191 ns | 152 ns | 159 ns |
| Make one, and leave it to the garbage collector | 291 ns | 238 ns | 314 ns |
| Read a `GROUP`, and look at it | 363 ns | 310 ns | 93 ns |
| Write one, and look at it | 623 ns | 495 ns | 135 ns |
| Read one, and write it | 890 ns | 704 ns | 238 ns |
| Read a datagram, and look at it | 554 ns | 470 ns | 419 ns |
| Write one, and look at it | 1,171 ns | 897 ns | 476 ns |
| Read one, and write it again | 956 ns | 763 ns | 980 ns |

The first is the median of five rounds. The others are of nine earlier ones on the same shared Core Ultra 7 270K, when C's functions were Rust. rust2's function of numbers is another one, and it makes handles in batches, which we left out.

### Python

`--lang python` writes a CPython extension as Rattle, whose functions CPython calls with no C ABI of ours between, and the package around it with its types. One build works on every CPython from 3.11 on, and another, by `--python abi3t`, from 3.15 on also without a GIL. **Not on Windows yet:** `snek c` refuses that, as it can't say there which file has CPython's functions.

```bash
rattle/snek.sh ffi slab --lang python             # the package and the Rattle extension
just mir slab_py                                   # prove it. Git has the result, so no later step needs Rattle
rattle/snek.sh c slab_py --python abi3 --out LIBRARY
cp LIBRARY/libslab_py.so .tmp/ffi/slab/python/slab/_native.abi3.so # .dylib on a Mac
```

```python
cache = slab.Cache.new(65536, 64, 1 << 20)
group = cache.begin(cache.open())
cache.push(group, slab.Bytes.view(b"frame"))  # borrows Python's bytes, which slab copies
chunk = cache.chunk(group, 0)  # a slab.BytesRef: a borrow, and no copy
other.push(newest, chunk)  # into another cache from where it lies
cache.push(group, slab.Bytes.view(b"next"))  # ends the borrow: each later use of `chunk` raises BorrowError
```

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](#what-is-proven-and-what-is-only-tested) says | **Proven** by Rattle |
| A function that CPython calls uses the crate's only where its `requires` holds, stays in bounds and never overflows | **Proven** by Rattle about the MIR of [each crate that `snek ffi` writes](rattle/slab_py), if [these 66 contracts](rattle/slab_py/imports.axioms) hold. The generated Python glue has no separate panic-freedom theorem. No contract says what a function gives back |
| Who may use a value, and how long a borrow stands | **Proven** [of the runtime](#who-may-use-a-handle), for any number of threads |
| A `Reader` or `Slip` keeps its lender in use across shared calls, moves and clones | **Proven** in [the glue's MIR](rattle/cpython_glue/src/kept.rt), under the same foreign contracts. Each instance owns a reading. Its shared-call count equals the number of outstanding linear pieces of its own lifetime. A move or exclusive call requires a zero count. A clone acquires a separate use of the same runtime lender, including its epoch. For foreign views, the lifetime of the backing object depends on CPython reference counting. |
| CPython keeps those 66: 40 are of functions of its stable ABI, and 26 of small ones that [`mir2llvm` writes](mir2llvm/src/python.rs) for what a macro or a table of CPython's has | Assumed, from its documentation. [Calls of each shape](rattle/cpython_cases) are **tested**, and `clang` compares each signature with `Python.h` |
| No reference to an object is lost or given back twice | **Checked by Rattle's compiler**, as [such a reference is linear](#cpythons-rules-as-types). No theorem states it. No function that `snek ffi` writes has an `unsafe`, which [a test](snek-ffi/tests/committed.rs) looks for |
| Each function of `moq_wire`, `slab`, `boundary` and [`rattle2-moq`](#a-library-of-several-crates) does what Rattle's interpreter does, but for the [eight of `boundary`](rattle/boundary/snek.toml) that Python refuses | **Tested** by [`snek-ffi/python/test.sh`](snek-ffi/python/test.sh) on CPython 3.15: each recorded call, by position and by name. CPython 3.11 and 3.15 without a GIL make only `boundary`'s, by position. AddressSanitizer checks the extension, and finds what leaks but on 3.11, which leaks by itself. It fails if nothing calls a function |
| A string, a list, a message and bytes go from one call into another with no copy, and no call allocates without saying so | **Tested** [there](snek-ffi/python/test.py), by [counting](snek-ffi/python/allocations.c) each allocation |
| Threads may use one value, free it and read what it lent, all at once, and load the extension at once | **Tested** there too, with eight threads. That each use of a class's data names the class that has it, as CPython asks where there is no GIL, is only by reading |
| A call or a drop that waits for another thread lets that one have the GIL, and a value that isn't `Sync` has one user at a time | **Tested** with [a crate for it](rattle/waits/src/gate.rt), as no other proven crate has either yet |
| The types fit | **Tested**: `mypy --strict` checks each recorded call, and `stubtest` the names |

- **Every type is Rust's.** A `T` owns a value, and a `TRef` is a borrow of one. A function that takes a `T` moves the value out and leaves an empty `T`, and one that takes a `TRef` takes a `T` too. A `TRef` keeps the value that lent it.
- **Each conversion is a call.** `Bytes.view`, `String.view` and `Vec_u64.view` borrow Python's own memory, `clone` copies to a value of Rust's, and `copy` to one of Python's. `read` gives a `memoryview` of the numbers where they lie, and `Bytes.as_mut().write()` one that can be written to. Until that is released, no call may change what it is of.
- **`view` takes `bytes`**, and a `memoryview` of those or of what `read` gave. Another thread may write to any other buffer, so `TypeError` asks for a copy.
- **A plain value** has only numbers and never changes. It has `from_fields` and a `get_` for each field. Numbers, `bool`, tuples and enums without data, as an `IntEnum`, are Python's own.
- **A `Result` raises** an exception of its error's class, whose `error` has the value. A call that breaks a rule of Rust's borrows raises `BorrowError` and does nothing.
- **`==`, `hash()` and `repr()`** use Rattle’s traits, without a conversion, [where they are there](#other-languages-without-rust2). `==` raises `TypeError` for any other type.
- **Losing the last reference drops a value**, and so does `free`, which raises `BorrowError` while something borrows it.
- **A library of several crates** is one package with a module for each, as `rattle2_moq.wire`, which has the names of its own crate. What they share, such as `Bytes` and `BorrowError`, is one type.
- **`BorrowError` doesn't say who** has the value, only how to end that.
- **It refuses, by name:** what [every language does](#other-languages-without-rust2), callbacks, a `&mut` of a plain value, a tuple of more than four, and an `Option` or a `Result` in another that Python couldn't tell apart. A value that keeps a borrow has to keep one slice of numbers, and a call may only return it by itself, not in an `Option`, a `Result` or a tuple. If its fields are private, its crate needs a `from_parts` and an `into_parts`, named by `parts` in its `snek.toml`.

**A call takes 1.2 to 1.5 times as long as when this extension was Rust**, and copies as much. `just snek-ffi-python-measure` makes the same calls through this and through rust2's Python, in turn and in one process. Each starts from Python's `bytes`, `str` and `int` and looks at all that it gets:

| With a payload of 1,200 bytes | Copies of it | By rust2 | `snek ffi` | In Rust | rust2 | `snek ffi` without a GIL | In Rust |
|---|---:|---:|---:|---:|---:|---:|---:|
| Read a `GROUP` | | | 526 ns | 394 ns | 430 ns | 670 ns | 451 ns |
| Write one | | | 677 ns | 519 ns | 576 ns | 817 ns | 583 ns |
| Read one, and write it | | | 908 ns | 630 ns | 756 ns | 1,075 ns | 794 ns |
| Read a datagram | 1 | 1 | 969 ns | 668 ns | 623 ns | 1,121 ns | 788 ns |
| Write a datagram | 2 | 2 | 1,161 ns | 805 ns | 734 ns | 1,327 ns | 902 ns |
| Read one, and write it again | 2 | 3 | 1,018 ns | 734 ns | 1,170 ns | 1,106 ns | 861 ns |
| Put a frame in the cache | 1 | 1 | 466 ns | 388 ns | 369 ns | 572 ns | 462 ns |
| Get one | 0 | 1 | 299 ns | 220 ns | 260 ns | 388 ns | 308 ns |
| Find the sample of a fragment | 0 | 0 | 726 ns | 582 ns | 876 ns | 860 ns | 626 ns |
| Find an Annex B unit | 0 | 0 | 605 ns | 499 ns | 661 ns | 759 ns | 506 ns |
| Rescale a timestamp | | | 129 ns | 111 ns | 507 ns | 202 ns | 147 ns |
| Authorize a path | | | 1,399 ns | 908 ns | 915 ns | 1,566 ns | 976 ns |

These are medians of nine rounds of CPU time on a shared and busy host, with CPython 3.15, so only compare them with each other. Python uses the shared handle lock. The [fast path for reads](#who-may-use-a-handle) applies to C-family callers.

### Leaf calls

Python's GIL or a garbage collector may wait for a call that never waits itself. So each function in `api.json` has two facts, for the languages that need them. C only has them in the file. Python keeps the GIL across a call that has both, and Go gets `#cgo nocallback` for one with the first, and for a `Free` that only frees memory: Go panics if a call that is marked so calls back.

| Fact | What the crate's function never does, with all that it calls |
|---|---|
| `no_foreign_callback` | Run code that isn't the crate's own: a callback, or a [stand-in](#stand-ins) |
| `no_block` | Loop, call itself again, wait on a futex, make a system call, or allocate or free, as an allocator may take a lock |

[`rattle-lower`](rattle-lower/src/mono/effects.rs) reads both from the MIR of the function and of all that it calls. **A wrong yes is a deadlock, so whatever it can't follow is a no**: a function pointer or a method of a `dyn` loses both facts, and so do a stand-in, a function that isn't `#[total]`, and one where the glue may drop a value that another thread left behind. A function that calls itself again loses only `no_block`, unless it reaches foreign code too.

**These facts are about the crate's code, and not about the glue around it.** C's allocates a handle for each value with memory that a call returns, and takes the locks of the allocator, of its own pools and of each handle that it uses. No thread runs any code of the crate's while it holds one of those, but a getter that lends a field reads that under the handle's lock. A call or a release that ends the last use of a value whose handle C freed meanwhile drops that value too, whatever these facts say, which Go rules out as its `Free` waits for each use. A check of a borrow fails instead of waiting for whoever has the value. So a caller may hold the GIL meanwhile, but each language has to see to the same for its own glue. [Python's](rattle/cpython_glue/src/lib.rt) allocates and frees while it has the GIL, and lets go of it to drop a value whose type, or that of a part, hides its fields or borrows, as only such a drop may run code of the crate's.

This is **tested**, and not proven. [Its tests](rattle-lower/src/mono/effects/test.rs) have a small program for each rule, and [others](snek-ffi/tests/committed.rs) check functions of `boundary`. 20 of `slab`'s 37 functions have both facts, and 5 of `moq_wire`'s 44, as most of its functions allocate or call through a pointer.

## Routes

The route layer of `kixel-net` at [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987): how relays tell each other which broadcasts they reach. [`kixel_route`](rattle/kixel_route) is the rule for one route or claim, [`kixel_relay`](rattle/kixel_relay) the router that keeps them, [`kixel_node`](rattle/kixel_node) the node that sessions share, with its outbox and GOAWAY, and [`moq_net`](rattle/moq_net) what `moq-net` adds. [`moq_route`](rattle/moq_route) is what Rust can call: [the node and a session's drain](rattle/moq_route/src/node.rt), with plain values in place of the types that keep an invariant. No contract says that these stand for the right ones, so that is only **tested**, by the recorded calls. All of it has one owner and no I/O, where `kixel-net` has a lock and wakers.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the messages and their order | **Proven** by Rattle, for `usize` of 32 and 64 bits |
| Each step on a route or a claim is [the rule](rattle/kixel_route/specs/Rule.antt): offering, taking, exporting, adopting, joining and ordering | **Proven**, for paths of any length. `kixel-net`'s Kani harnesses say it up to a few hops, and at the limit |
| No route that follows the rule meets a node twice or crosses more than 32, even if every node acts on old news, and no relay is twice on a claim's chain | **Proven** [of the rule](rattle/kixel_route/proofs/Rule.antt): `walk-has-no-loop`, `walk-is-short` and `adopted-has-no-loop` |
| No link improves a route, and one that costs something makes it worse | **Proven** of the rule. It's what `kixel-net`'s Agda proof of convergence needs of it |
| Relays settle on the same routes, whatever is late or lost | Proven in Agda by `kixel-net`, and **not here**. But [its rule is ours](#the-rule-of-the-agda-proof) |
| Every lookup by prefix finds what a scan of the whole map does | **Proven** of [all of them](rattle/kixel_route/src/prefix.rt), for any map or set, also of those that go on from where the last one stopped and take a part at a time. So is that no `Path` ends in a `\` that escapes, since such a text would have nothing below it. Beyond that, only what `Path::new` makes is **proven** to be a valid path: of the other ways to make one, it's **tested** |
| The router's steps for a route are the rule: what it may use of a neighbour's, the least of those by its order, and what it offers on | **Proven** of [`usable`, `reselect` and `offer_for`](rattle/kixel_relay/src/routes.rt) |
| No route that a router heard, uses or sent leads through itself or crosses more than 32 nodes | **Proven**, always: it's an invariant of [`Routes`](rattle/kixel_relay/src/table.rt), which owns them all. A route it sent ends with this node, which is on it nowhere else, unless as its own marked identity, where that route starts |
| The router takes these steps whenever it should, its 15 or so indexes agree, and a neighbour is sent what `Routes` says it was | **Tested** |
| The router's steps for a claim, and the node, keep to the rule | **Tested**. They call the proven steps, but their own proofs only say that they end and don't panic |
| [What a peer asks for](#asking-below-many-claims) queues at most one message at once, however many claims lie above its prefixes. The rest is queued as the peer reads, a part of 64 claims at a time and at most two messages for each | **Proven** of [`defer` and `work_off`](rattle/kixel_relay/src/backlog.rt), for a peer that trades no routes. That the work grows no faster than that is **tested** |
| Restating claims stops because nothing is left, and not after its limit of turns | **Tested**: `Router::is_settled`. `kixel-net` has no limit |
| All of it does the same as `kixel-net` and `moq-net` | **Tested** by `just parity moq_route`: 100,000 random scripts for each of five parts in each run. They reach 94% of the lines of `kixel-net`'s router, 91% of its outbox's and 83% of its node's, whose rest is mostly for tunnels. We planted five mistakes, such as an edit that is told all at once, a part of 63 claims, and a count that never goes down, and it saw each |

### The rule of the Agda proof

`kixel-net` proves in Agda that relays settle, for a rule that it states there. `just route-algebra` translates that rule to AnTT, and Rattle's prover checks that ours equals it.

| Step | How we know |
|---|---|
| Agda's rule converges | **Proven** by `kixel-net` in Agda. We don't run Agda |
| [`AgdaRoute.antt`](rattle/kixel_route/proofs/AgdaRoute.antt) and [`AgdaClaim.antt`](rattle/kixel_route/proofs/AgdaClaim.antt) are Agda's rule | **Tested**. [`agda.py`](rattle/agda.py) writes them from `Route.agda`, `Claim.agda` and `Increasing.agda`, and refuses what it doesn't know. What Agda's libraries and `Order.agda` define is [by hand](rattle/kixel_route/proofs/Agda.antt). The translation gives Agda's result in all 649 cases that tie the proof to `kixel-net`'s router |
| Our rule for a route is that one: a node's own, each step, and the better of two | **Proven** for [every route that nodes can hold](rattle/kixel_route/proofs/BridgeRoute.antt), of any length and over any link |
| Our rule for a claim is that one: given by its publisher or across a grant, taken over a route in a domain, and the better of two | **Proven** for [every claim within the limits below](rattle/kixel_route/proofs/BridgeClaim.antt) |
| The code's steps are our rule | **Proven**, as above. For a route, so are the router's own steps. That it takes them whenever it should is **tested** |

The proofs that the rules are equal assume, and don't show of the router, that:

- A session that is closed by name is below a floor too. Agda knows only floors. `kixel-net` tests this.
- No next hop is in use yet. The router prefers that one among equals, and the order in `Route.agda` has no such thing. `kixel-net` proves in `Sticky.agda` that the rule still settles with it, which we don't translate.
- Two routes to choose from come from different neighbours, and two claims differ in their claimant or giver.
- A priority is at most 127, as an `i8` is.
- A claim's cost stays below its cap of 2^62 - 1, where ours saturates and Agda's goes on.
- A claim's chain names no relay twice, and one taken within a domain ends with its announcer and doesn't name the receiver, which Agda refuses and ours doesn't.

Agda has no unavailable claims, so nothing here speaks of those. Its down links and the step in which a publisher sets a claim's run have no counterpart in our rule.

**The Rust is tested** on [its recorded scripts](rattle/moq_route/mir/cases.txt), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Rattle's interpreter runs them all, and Miri [some](#which-cases-miri-runs).

**A GOAWAY speaks only of its session.** What the peer gives over that one ranks last from then on, and other sessions to the same peer rank as usual. A session that this side leaves ranks last at both ends. That the routes over a session with such a mark rank as draining, those it gives and those it is offered, is **proven**, as part of the router's steps above. That each of the two sets just that mark, and at once, is **tested** by those scripts. Older relays say `DRAIN` of a whole node. The router checks it and does nothing, and ours never sends one: [`Answer`](rattle/session_answer/src/answer.rt) has no code that writes it.

### Asking below many claims

A peer that asks for many prefixes below the same claims is told each claim at each prefix. Both `kixel-net` and our port once queued all of that as the edit came in, whether or not the peer ever read it. moq fixed that [as a vulnerability](https://github.com/moq-dev/moq/pull/13366), and we ported it. What one edit costs, in instructions of the translated Rust:

| | Before | Now |
|---|---|---|
| 16 prefixes below 64 claims | 17,634,613 | 140,608 |
| 1,024 prefixes below one claim | 27,732,114 | 13,604,578 |
| 1,024 prefixes below 64 claims | 1,335,400,463 | 13,576,908 |

- **The contract of `defer` would have caught it.** It lets an edit add one message to what is queued, and fails once we put the old step back.
- **It counts messages, and not work**, so [a test](generated/moq_route/tests/edits.rs) counts how often memory is taken. For an edit that is the same below one claim and below 64, and for one read it is the same with 16 prefixes and with 1,024. The old code took it 40,079 and 1,352,866 times for 1,024 prefixes.
- **A peer that reads it all** costs 619 million instructions for that last row, and `kixel-net` 701 million. `just rs-bench moq_route` has these, and what a change of a claim and the end of the session cost.
- **What is told is still held for each prefix**, so [a session has a limit](#sessions) for it.

## Groups and frames

What `moq-net` decides about groups and frames, apart from its cache, at the same commit as the wire codecs. [`moq_data`](rattle/moq_data) has its tables, [`moq_record`](rattle/moq_record) which groups a reader got, skipped or lost, and [`moq_pace`](rattle/moq_pace) how fast a frame is read and when a group expires. All of it has one owner and no lock, clock or I/O. [`moq_model`](rattle/moq_model) is what Rust can call. [`rattle-model`](model) wraps that in safe Rust, with [our DEFLATE codec](#deflate), and with random hash keys for maps that a peer fills. The rest is only called by test scripts so far.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the calls and their order | **Proven** by Rattle, for `usize` of 32 and 64 bits |
| An account never holds more than its maximum. It takes a charge just when that fits | **Proven** ([`Account`](rattle/moq_record/src/account.rt)) |
| The map and the list behind an ordered map agree: every key has its own node, and that node has the key | **Proven** ([`Ordered`](rattle/moq_data/specs/Ordered.antt)). That the list goes from the newest entry to the oldest is only **tested** |
| A slot's key is never used again, and finds the value that was put there | **Proven** ([`Slots`](rattle/moq_data/src/slots.rt)) |
| A group is handed out once, unless it was given back | **Proven** ([`Delivered`](rattle/moq_record/src/delivered.rt)), over the proven [ranges](#ranges) |
| The segments of a frame that is read never have more bytes than it declared, only a frame of exactly that size is whole, and all of them together have room for at most twice the bytes that they hold | **Proven** of [`Output`](rattle/moq_data/src/flate.rt), which [the codec](#deflate) writes to |
| A reader ends once its record has more than 4,096 gaps that nothing accounts for. What only counts up to that is whether a record may have so many, so its caller has to ask | **Tested** |
| A peer can't pick keys that collide | **Trusted** to SipHash and the system's random numbers. Rattle's `HashMap` promises nothing of a hasher with keys, so a map hashes [a tag](rattle/moq_data/src/seeds.rt) that SipHash made. That equal keys have equal tags is only **tested** |
| What it reports as skipped or lost, which reads it wakes, and every other answer is `moq-net`'s | **Tested** by `just parity moq_model`: 500,000 random scripts for each of eight parts, and 125,000 groups of frames that each side compressed, some of them broken, [but for one kind](#where-it-differs-from-zlib-rs) |

What differs from `moq-net`:

- An account has a hard maximum. Once it is full, a new skip takes the room of the lowest older one. `moq-net` has no such maximum, so the scripts compare accounts with room, and check that a full one keeps what is new.
- Of tasks that a driver runs in one pass, `kio` picks the order. The scripts compare which ran.
- Ranges that go away and come back between two calls of `settle` are the same ones here. `moq-net` compares where they are in memory, so it retires what they left behind once more. The scripts give it the old ones.
- Some of `moq-net`'s accessors aren't here, as nothing calls them yet.

**The Rust is tested** on [its recorded scripts](rattle/moq_model/mir/cases.txt), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Rattle's interpreter runs all but three that would take it hours, whose names end in `_long`, and Miri [some](#which-cases-miri-runs).

## DEFLATE

[`flate`](rattle/flate) is the codec of `moq-net`'s compressed groups: one raw DEFLATE stream (RFC 1951) for a group, with a sync flush after each frame, whose last four bytes aren't sent (RFC 7692, 7.2.1). `moq-net` has `zlib-rs` for it, behind `flate2`. Rattle's own `examples/zlib` compresses a whole input at once, so we added what keeps a window from one frame to the next, a block writer that ends in a flush, and an encoder and a decoder around them. [`rattle/zlib`](rattle/zlib/NOTICE) has the crates of that example that we use, with [our changes](rattle/zlib/changes.patch), most of them for the constant tables of the fixed codes.

| Claim | How we know |
|---|---|
| All frames of a group that our encoder writes, our decoder gives back as they were, however many, and whatever they hold | **Proven** by Rattle, about its MIR ([`round_trip`](rattle/flate/src/trip.rt)), for `usize` of 32 and 64 bits |
| Neither panics, overflows, or reads out of bounds, whatever the bytes, and both always end | **Proven** |
| A frame that the decoder takes has the size that it declared, and is what [the specification](rattle/flate/flate_flush/specs/Flush.antt) says its bits mean after the frames before it. One that it calls malformed has no meaning there | **Proven** ([`Answers`](rattle/flate/flate_inflate/specs/Lib.antt)), over that example's specification of a block |
| What the encoder sends is within `moq-net`'s own `flate::bound` | **Proven** |
| Between frames, the encoder keeps at most 64 KiB of what the group had, and the decoder 65,858 bytes | **Proven** |
| A frame makes tables only if one of its blocks has codes of its own | **Proven** ([`Flow::blocks`](rattle/flate/flate_inflate/src/flow.rt)): what the decoder has for them is as before otherwise |
| The constant tables of the fixed codes read those codes | **Proven** of [what the compiler made](rattle/zlib/inflate/src/fixed.rt), [by looking at each entry](rattle/zlib/inflate/proofs/Fixed.antt) |
| While it reads a frame, the decoder's window and segments have room for at most 98,625 bytes and twice what the frame gave so far, whatever size it declared | **Proven** ([`Flow`](rattle/flate/flate_inflate/src/flow.rt)), in every state between two calls. Rattle's `Vec` promises only at least the room that was asked for, so of the window this is its length |
| With all that comes on top, `rattle-model` allocates for a frame at most its length, three times what it gives, and 192 KiB | **Tested** with [an allocator that counts](model/tests/flate_memory.rs). On top are a copy of what was sent, a block's own tables, and what is copied from while a window or a segment grows |
| That specification is DEFLATE as others have it | **Tested**: `zlib-rs` reads what we write, we read what it writes, and both refuse the same broken frames, [but for one kind](#where-it-differs-from-zlib-rs) |

`just parity flate` compares it with `zlib-rs` on seven tracks that moq's own encoders make, 1,152 frames in all, and on random groups. The 40,000 that it takes by default had 966,000 frames, of which both refused 232,000, and ours another 43,000 that stop inside a block. **The Rust is tested** on [cases](rattle/flate/mir/cases.txt) that Rattle's interpreter runs too, and on some of those tracks and random groups, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri runs [some of the cases](#which-cases-miri-runs).

### Where it differs from zlib-rs

- **A frame that stops inside a block is refused.** `zlib-rs` gives what it has so far, and waits. No writer that flushes sends one, so for `moq-net` it's a broken frame.
- **The decoder refuses a size that no frame this short can have** (about 1,032 bytes for each that was sent), before it allocates anything for it. Any other costs what it gives. One of 32 KiB that declares 32 MiB and gives 3 bytes makes `rattle-model` allocate 128 KiB. What a frame really gives can still be 1,032 times what was sent, so a caller has to cap the size, as `moq-net` does at 32 MiB.
- **It gives segments of 1 MiB**, the last of which can be shorter.
- **The encoder has one level.** It tries up to 16 places for a match, where `zlib-rs` tries up to 128 at level 6, and it takes no dictionary.

### What it costs

For a frame of each track, in user space on one core of a Core Ultra 7 270K Plus. Reading is of what `zlib-rs` sent at level 6, which is `moq-net`'s. `just flate-native` measures all three, with Rattle's own compiler for x86-64 as the last:

| Track, and bytes per frame | Sent by `zlib-rs`, and by ours | Instructions to write: `zlib-rs` | `mir2rs` | Rattle `-O3` | To read: `zlib-rs` | `mir2rs` | Rattle `-O3` |
|---|---|---|---|---|---|---|---|
| Telemetry, 321 | 59.5, 56.5 | 44,424 | 16,765 | 15,126 | 5,853 | 3,435 | 2,706 |
| Routes, 113 | 23.8, 23.1 | 24,873 | 6,050 | 5,488 | 2,932 | 2,492 | 1,876 |
| `moq-stats`, 1,872 | 301.0, 290.7 | 155,008 | 130,320 | 115,000 | 31,427 | 24,681 | 21,026 |
| A log, 140 | 35.8, 35.5 | 30,827 | 7,574 | 6,913 | 3,797 | 2,835 | 2,169 |
| Catalogs, 1,466 | 429.3, 425.2 | 158,015 | 112,702 | 98,933 | 43,833 | 43,535 | 34,149 |
| `moq-net`'s `group_inflate`, 223 | 8.7, 8.7 | 15,849 | 4,273 | 3,713 | 1,776 | 1,688 | 1,259 |
| `moq-net`'s `group_compressed_updates`, 513 | 26.0, 24.0 | 24,591 | 8,503 | 7,070 | 5,276 | 3,458 | 2,338 |

- **It writes 1.4 to 8.5 times as fast** as `zlib-rs` by the clock (`just rs-bench flate --wall`, through `mir2rs`), and sends a little less. For each frame, `zlib-rs` clears a buffer of 48 KiB, and for each group a table of 128 KiB, which costs it more than most of these frames do.
- **It reads 0.7 to 1.3 times as fast**, with a decoder that is used again. It wins on `moq-stats`, telemetry and catalogs, takes as long on `group_compressed_updates`, and loses on the other three, by up to 0.04 µs a frame.
- **Segments cost a copy more**: about 240 instructions for a small frame, most of them for the list of its segments, up to 16% more than without them. A frame of 3 MB that doesn't compress takes 0.29 ms, and `zlib-rs` 0.13 ms. One of text takes 0.86 ms, and `zlib-rs` 1.67 ms.
- **A new decoder costs 0.05 µs**, or 1,800 instructions, for the memory of its window. The tables of the fixed codes are constants, as those of `zlib-rs` are. They add 7 KB to a program. So a group of one tiny frame takes 0.22 µs, and 0.17 with `reset`. `moq-net` makes a new one for each group.
- **An encoder has up to 210 KiB**, and that of `zlib-rs` 384 KiB.

[`rattle-model`](model) calls it. Its `Decoder::reset` starts another group in the same memory, also after an error. **Tested**: what it reads then is what a new one does, over `flate`'s own `reset`, which is proven to forget the group. Beside the `zlib-rs` that it had, and which it also made anew for each group to read, a frame of those seven tracks takes this many instructions:

| Track | To write, before | Now | To read, before | Now, with a new decoder | And with `reset` |
|---|---|---|---|---|---|
| Telemetry | 113,662 | 17,818 | 7,549 | 4,183 | 4,181 |
| Routes | 94,013 | 7,104 | 4,635 | 2,954 | 2,952 |
| `moq-stats` | 225,596 | 132,722 | 33,422 | 27,056 | 27,008 |
| A log | 99,931 | 8,879 | 5,461 | 3,364 | 3,363 |
| Catalogs | 412,171 | 114,893 | 94,453 | 50,445 | 43,886 |
| `group_inflate` | 103,396 | 8,228 | 6,106 | 2,016 | 2,005 |
| `group_compressed_updates` | 286,731 | 12,379 | 56,449 | 5,187 | 3,726 |

These are `swole`'s, which counts what clears memory byte by byte, so they are higher than those above. By the clock, reading with a new decoder takes 0.7 to 1.4 times as long as before on the first six. Groups of a frame or a few read faster: `group_compressed_updates` went from 0.65 to 0.22 µs a frame, and groups of one frame of 21 bytes from 0.57 to 0.22 µs. With `reset`, both take 0.16 µs. Writing one of those went from 3.4 to 0.4 µs, and from 3.2 to 0.1 µs.

## Tracks

What `moq-net`'s tracks, groups, readers, datagrams and cache do, for one worker, at [`1331ffe`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e), but for [what differs](#beside-moq-net). It has one owner. Commands go in by `&mut`, and `pop_woken` and `pop_event` give what they cause. There is no lock and no reference count, and no `unsafe` but for [the slabs' one](#slabs). [`rattle-track`](track) wraps it in safe Rust with the tasks' `Waker`s, and wakes all of them when it is dropped. Only Rattle can call its datagrams, its pace and `track_subscriber` so far.

| Crate | What it has |
|---|---|
| [`track_ledger`](rattle/track_ledger) | What each group and track costs, for which account, and the tables that they are in |
| [`track_parts`](rattle/track_parts) | A group, a track's groups by key with the gaps between them, and who waits for what |
| [`track_late`](rattle/track_late) | When groups came and how far their media goes, which says how late one is |
| [`track_demand`](rattle/track_demand) | What readers ask for, and what that adds up to for the publisher |
| [`track_datagrams`](rattle/track_datagrams) | Tracks of datagrams |
| [`track_engine`](rattle/track_engine) | The engine: eviction, readers, pace, and sources that another one replaces |
| [`track_subscriber`](rattle/track_subscriber) | One subscription to any number of ranges by time: which group is next. It opens a reader of the engine for each |
| [`moq_track`](rattle/moq_track) | What Rust calls, and the scripts that both sides run |

What must not be forgotten is a linear value, which Rattle lets nobody drop. A reader that parks leaves an [`Owed`](rattle/track_parts/src/owed.rt), and only waking it takes that away. A group's or track's space in the budget is a `Bill`, and a cost that changed is an [`Unbilled`](rattle/track_ledger/src/ledger.rt) until it is billed.

| Claim | How we know |
|---|---|
| Every command ends, and none panics, overflows, or reads out of bounds, whatever the calls and their order | **Proven** by Rattle |
| A reader is told to wait only if a group, a gap or the track's end keeps its `Owed` | **Proven**: `Step::Wait` needs a [`Ticket`](rattle/track_parts/src/owed.rt), which only parking makes |
| No `Owed` is lost: it stays where it is until it is settled, also when a group is evicted or a track closes | **Proven**, by its type. That the wrapper which Rust holds closes the engine is **tested** |
| Nobody waits in a group for a chunk that is there, or in one that ended | **Proven** ([`Group`](rattle/track_parts/src/group.rt)) |
| Nobody waits at the track's end or in a gap for a group that is there, nor in the part of a gap that a caller says won't come | **Proven** ([`Timeline`](rattle/track_parts/src/timeline.rt)) |
| Once a group, a gap or a track's end is asked at a time, nobody waits there for that time or an earlier one, by the clock or by the media | **Proven** (`expire` of each). That each frame and `advance` ask those that are due is only **tested** |
| A reader that changes its range or budget no longer waits for what it wanted before, and is woken if it did | **Proven** ([`retune`](rattle/track_engine/src/asks.rt)) |
| A writer only waits for readers while its group is open and has the chunk that the fastest one takes next | **Proven** ([`Group`](rattle/track_parts/src/group.rt)). That this one's next step wakes it, or its leaving, is **tested** |
| A writer that waits for room is woken before its group ends or is evicted. There is one for each group, and another that takes its place wakes it | **Proven**, by the type of its [place in line](rattle/track_engine/src/stall.rt), which can only be settled. That it is woken once there is room, and the first in line once a tick to evict what can go by then, is **tested** by [scripts](generated/moq_track/tests/stalled.rs) |
| The newest group up to a key isn't after it | **Proven** ([`newest`](rattle/track_engine/src/engine.rt)). That there is none between them, how many frames it has and whether it is over is **tested** |
| A subscription is given no group twice, also after its ranges changed | **Proven** ([`poll`](rattle/track_subscriber/src/subscriber.rt)): what it is given it didn't have, and has from then on, and no call takes a group from what it had |
| The group that it is given is there and in one of its ranges, and goes before every other one that is there, in a range, not had, and not found too late: the newest first, or the oldest. So a missing group holds nothing up, and if it is given none, then none is left | **Proven** ([`poll`](rattle/track_subscriber/src/subscriber.rt)), but for the answer that there is no room for a reader. Which groups are too late, and where a range by time starts, is **tested** |
| It passes over no group as had that is there and that it wasn't given, unless that is from before its `floor` | **Proven** ([`Takes`](rattle/track_subscriber/specs/Unread.antt)), for those that are there at the time. That a group that failed is still given if it comes again is **tested** by `wanted`. That the floor only rises once it would tell apart more than 4,096 runs of groups, or is asked to free some, is **tested** by [our own script](generated/moq_track/tests/folded.rs), as is that late groups count too. `moq-net` ends the subscription instead, [as below](#beside-moq-net) |
| In a range that asks for order, keys only go up | **Not so**, and not in `moq-net` either: a group that comes late is given after a later one. [`track_engine`](rattle/track_engine)'s own reader keeps the order. What is **proven** is that the oldest one there goes first |
| The frame that a reader goes on with after some are gone is the first one there | **Proven** that a group counts each whole frame that it dropped ([`Group`](rattle/track_parts/src/group.rt)). That the reader is told of that count is **tested** |
| Everyone who waits for a datagram is woken once the next one or the end comes | **Proven** ([`Held`](rattle/track_datagrams/src/held.rt)) |
| If a session has too much, what pays next is the first of these: a floor, frames that readers took and that the source can give again, a live edge that nobody reads and nothing brings back, frames that readers took and nothing brings back, any live edge. Of each kind it is the lowest rank, and of that the oldest | **Proven** ([`next`](rattle/track_engine/src/turns.rt)). That each track is filed as the kind that it is, and that paying in this order sheds what `moq-net` sheds, is **tested** by `heads` |
| A track has at most 4,096 gaps between its groups once it counted them, as many runs as `moq-net` keeps. A peer says how many there are, and a late group or a skip looks at all | **Proven** ([`trim`](rattle/track_parts/src/timeline.rt)). That the engine counts them after each group and skip is **tested** by [our own script](generated/moq_track/tests/gaps.rs) |
| A peer that says a skip again changes nothing and wakes nobody | **Proven** ([`skip`](rattle/track_parts/src/timeline.rt)), if the skip ends before the newest group and no gap opened there since |
| What is billed is never more than the maximum. It is the sum of all bills, and each account has the sum of its own | **Proven** ([`Ledger`](rattle/track_ledger/src/ledger.rt)) |
| When a write or an eviction changes a group's content, its bill becomes what the group costs then | **Proven**. For which accounts it counts then is only **tested** |
| A quiet group that moves to the heap keeps no byte in a slab, and nothing else about it changes. If the engine says that this was enough, a slab is free | **Proven** ([`move_out`](rattle/track_parts/src/group.rt), [of the engine](rattle/track_engine/src/policy.rt)). That its bytes stay the same, and that a write is only cut short while more than half of the slabs' room is in use, is **tested** by [our own script](rattle/moq_track/src/quiet.rt) |
| A wake reaches the task | **Tested**. It is in `rattle-track`, after the proof |
| It answers as `moq-net` does | **Tested** by `just parity moq_track`, [as below](#beside-moq-net) |
| Frames that come in parts, payloads that readers pin, slabs that run out, and sessions that share a budget with others | **Tested** only by [our own scripts](rattle/moq_track/src/cases.rt), which check each byte, that nobody was stranded, and that the bill adds up |

### Beside `moq-net`

`just parity moq_track` runs eight scripts on `moq-net`'s own code and on ours, each on 500,000 random inputs, but `ahead` on 15,625, since it fills frames of 4 MiB. After each step, both have to say the same:

| Script | What it does |
|---|---|
| [`cache`](parity/net/moq-net/cached.rs) | Writes to three tracks until groups go. Compares the bytes of every recent group, what is used, pinned and floating, what readers have on record, parked encoders, and groups that are asked for again |
| [`late`](parity/net/moq-net/late.rs) | Groups come late or never, with frames of any time, and four readers in order change their budgets and where they stop. In half of them the groups come from a session, so that their frames may be as late as the next one's start. Compares why a group was dropped too: too late, or gone |
| [`ahead`](parity/net/moq-net/ahead.rs) | Writers wait while they are a window ahead of their group's fastest reader |
| [`moves`](parity/net/moq-net/moves.rs) | Readers ask for groups, from a route that breaks off or that another one replaces |
| [`heads`](parity/net/moq-net/heads.rs) | A session is over its budget, so that live groups of three tracks lose their middle, or all, and keep their first frames for new readers. Some tracks have readers, or a source that gives groups again. Compares the newest group, its newest frame, and whether it is over |
| [`asked`](parity/net/moq-net/asked.rs) | Readers change their ranges, priorities and orders, and the publisher sees what they add up to |
| [`wanted`](parity/net/moq-net/wanted.rs) | One subscriber has up to four ranges, which overlap, change and end, in both orders, over groups that come late, end, fail, come again and expire. Compares which groups it is given, in which order, when it has to wait, whether it was woken before each, and when its ranges are over |
| [`datagrams`](parity/net/moq-net/datagrams.rs) | Datagrams of up to 64 KiB, and readers with priorities, some of whom come too late |

What differs from `moq-net`, which the scripts leave out:

- **Room.** Ours has a hard maximum too, and a number of slabs. A write that doesn't fit evicts more, and then takes only a part, and says so. `hold` then has the writer wait until there is room, also if there was no memory for a slab, and drops its group once it got nowhere for the config's `grace`. `moq-net` never waits for memory. Small groups that moved to the heap can take up to half of the slabs' room beside them, which `allocated` leaves out. A track forgets its oldest gaps and evicted groups if there is no room to remember them. If no whole group can go, live edges that grow lose their oldest frames.
- **Two tracks can't show one group.** It is in one track.
- **What one reader reads.** The engine's own reader takes one run of groups by their keys, in order. `track_subscriber` has any number of ranges by time, and takes them in one order, as `moq-net`'s `track::Subscriber` does: that of the range with the highest priority. `moq-net` can also give each group as it comes, says which ones it left out, and asks the source for those that were evicted. Ours does none of these, so a range ends without the groups that are gone.
- **Which groups a subscription waits for.** These cases differ, so `wanted` leaves them out or compares no more after them:
  - `moq-net` may give a group once more that left the ranges and came back, or wait for it for good. Ours never does.
  - Once a later group was given, `moq-net` forgets missing ones that would be too late. Ours keeps them until the engine gives them up, so it still gives one that comes to a range that waits longer now, and says later that its ranges are over.
  - A group between two ranges makes the ones before it late in ours, and not in `moq-net`.
  - If a group fails that a range had yet to get, and that range starts before all that is there, `moq-net` waits for good, and ours is over.
  - If the ranges leave a group that was too late for its publisher's own limit, and come back, `moq-net` may give it after all, once a later group failed or another one came between. Ours doesn't.
  - If a group that was too late fails and comes again, and what made it late failed too, `moq-net` gives it. Ours remembers that it was late.
- **Batches.** `moq-net` takes frames in batches, counts them as read before it gives them, and still gives them once their group is aborted. The scripts' readers take whole batches, or all that is there, where both count the same.
- **Gaps.** `moq-net`'s reader decides that a missing group is too late when it takes the group before it, and ours when it comes to the gap. So ours still gives one that lands in between, in order. That shows only if the reader's range ends before the next group. A group whose reader has more time again is waited for again in ours, if nobody passed it yet.
- **A group that comes again.** `moq-net`'s reader in order still knows that it was dropped, if that was after the reader took the group before it. If the new one is too late when the reader comes to it, it isn't given any more. [Ours gives it](https://github.com/kixel-ai/rattle2/issues/221) if the group that made it late is dropped. `moq-net` also still counts the times that the group had before, and ours starts over.
- **Groups from a session.** `moq-cli` 0.22.0 to 0.22.4 ends each group with a frame at the time of the next one, so `moq-net` allows that in what a session receives, until 0.23. Ours does for a track that its session called [`receive`](rattle/track_engine/src/engine.rt) for, as [`moq_session`](#sessions) does for each with times.
- **Who is told when.** The most patient reader says how long all of them wait for a missing group. If that one's budget shrinks, `moq-net` wakes the others when the old time is up, and ours at once.
- **Too many gaps.** A publisher that leaves more than 4,096 gaps between its groups, and doesn't say that nothing comes there, ends each of its subscriptions in `moq-net`, with an error after which it may subscribe again. Ours goes on: the engine closes the gap that is there for the longest, and `track_subscriber` its lowest, so a group that comes there later isn't given, and nobody is told. [`moq_record`](rattle/moq_record) and [a session](#sessions) do as `moq-net`.
- **Skips.** `moq-net` drops the unfinished groups in a range that a publisher skips, and refuses those that come later. Ours leaves them alone, and the publisher aborts them.
- **Routes.** `moq-net` has a copy of a track for each route, and ours has one for all. So ours keeps what an old route gave, and asks the new one only for the rest. Both ask a route at most twice for the rest of a group, but `moq-net` counts a frame that a new route goes on with apart. If a route refuses the rest, `moq-net` waits for the next one, and ours leaves that to its caller, as [`track_resume`](#resuming-a-track) does.
- **Asking again.** Ours remembers, and bills, which groups can be asked for again, and in `moq-net` that is any key. An answer stays in ours while its reader is in it, and in `moq-net` until the reader took it.
- **Once a track ended,** ours forgets its gaps, makes room for what its readers have on record, and can still be asked for groups that it lost. `moq-net` bills those gaps until the track is gone, and makes no room. The scripts have no broadcast, so in them `moq-net`'s can't be asked any more, and [our own script](rattle/moq_track/src/cases.rt) tests that alone.
- **Short of memory.** If all tracks together have too much, `moq-net` drops what readers took of live groups before it drops cold ones, and asks for the middle again if somebody wants it. Ours drops cold groups first, and a reader that fell off the front goes on where the group still has frames, and is told which frame that is.

**What moq's TypeScript does.** `just track-js` gives three of the scripts to [`js/net`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e/js/net), at that commit, on 20,000 random inputs and the recorded ones. `asked` and `datagram` always give what `moq-net` gives, but for the bytes that are kept in the end, which it has no name for. `late` does so for 99% of its inputs, if we don't count the frames that `js/net` still gives of a group before it says that it was dropped. We looked at a few of the other 1%, which most often have a dropped group or one without a frame:

- A dropped group still limits the times of those before it.
- A reader gives a late group up for good when it first looks. So it doesn't come back to it if the group that made it late is dropped.

`cache`, `ahead`, `moves` and `heads` ask about costs, windows and routes, for which `js/net` has its own rules, so we didn't compare those.

**What the scripts see.** We planted 18 mistakes in the engine by hand, such as three asks where two are allowed, a deadline one tick late, or a shorter budget that wakes nobody. The scripts saw 16, and the proof refused another. `<` for `<=` at the edge of the pacing window stays unseen. In `track_subscriber` we planted four: a group that two ranges get twice, a wait for a missing group, a range that starts one group late, and a group that isn't given if it failed and comes again. Of 20,000 inputs, `wanted` saw the first three in 7% to 44%, and the last in 6. The proof refused the first two. Since the engine sheds in the order above, we planted three more: no edge counts as unread, one that a reader has yet to take does, and a session's frames may not be as late as the next start. `heads` saw the first two and `late` the third, each in 20,000 inputs. Of the contracts above, each refused a planted mistake: unread edges after taken frames, one gap too many, and a skip or a late group that wakes others.

**The Rust is tested** on [its recorded scripts](rattle/moq_track/mir/cases.txt), with the answers of Rattle's interpreter and, for three of the ten functions, of `moq-net`, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs).

**It takes fewer instructions than `moq-net`**, also for one reader. `just rs-bench moq_track` writes groups to a full cache of 64 KiB, and each reader reads every frame as it comes. Instructions for one group:

| Frames of a group | Readers | `moq-net` | engine | |
|---|---:|---:|---:|---:|
| 1 of 64 B | 1 | 56,150 | 10,413 | −81% |
| 1 of 64 B | 64 | 1,463,366 | 86,649 | −94% |
| 1 of 64 B | 512 | 14,268,353 | 609,089 | −96% |
| 30 of 64 B | 1 | 189,255 | 40,883 | −78% |
| 30 of 64 B | 64 | 5,330,478 | 746,980 | −86% |
| 30 of 64 B | 512 | 44,022,715 | 5,760,155 | −87% |
| 30 of 1200 B | 1 | 176,878 | 40,343 | −77% |
| 30 of 1200 B | 64 | 5,310,177 | 744,811 | −86% |
| 30 of 1200 B | 512 | 43,836,601 | 5,743,835 | −87% |

Timestamps, budgets that change and the pace cost the engine 16% to 40% more for a group of one frame, 12% to 15% more for 30 frames and one reader, and nothing for 30 frames and more readers.

These don't do the same work. `moq-net` locks, since its readers may be on other threads. The engine is for one thread, and copies each frame into a slab, where `moq-net` shares the caller's `Bytes`. That is why it takes more where payloads are large and few read them: 2.2 times as much for the recorded `ahead` and 1.9 times for `datagrams`. `heads` takes the same. `memcpy` and `memset` are 98% of `ahead`. `memset` clears slabs whose memory was used before, and [counts for more than it costs](#what-a-count-of-instructions-misses). For threads there would be [one engine each](#workers).

[moq#13065](https://github.com/moq-dev/moq/pull/13065) made a group dearer for one reader, from 242,000 instructions to 375,000, through a relay's whole front. The engine has no such layer, so that number isn't compared here.

**A subscription costs a third of `moq-net`'s,** for each group that it is given: one reader takes 1,024 groups of one frame with `poll_recv_group` or `track_subscriber`, without reading the frame. Instructions beyond those of the same track with no reader:

| The groups are read | `moq-net` | `track_subscriber` | The engine's reader |
|---|---:|---:|---:|
| as they come | 17,610 | 5,507 | 1,576 |
| in the end | 14,494 | 5,343 | 2,192 |

This is for groups with nothing missing between them. Where one may still come between any two, each is a run of its own until the engine gives those up. Each group that is given then takes about 1,200 instructions more for every such run whose groups are still in the cache.

So a session [has its own search](rattle/session_serve/src/find.rt), which asks the engine for the next group of each range. It wouldn't get shorter by `track_subscriber`: it tells the peer each run of groups that it left out, which that one doesn't say.

### What each lever is worth

Each change alone, by `swole sim`. A row of the first table is measured on top of the one before it. These are in the Rattle source, so the proofs above are about the code with them:

| Change in Rattle | Where | Instructions |
|---|---|---:|
| Read an object's properties where they are, and write what stays to one buffer, with no list of them | Object properties | 7,117,722 to 5,172,682 (−27%) |
| Our benchmark's own script appends a varint without a buffer for each, as moq's does. This makes no codec faster | Object properties | 5,172,682 to 4,032,679 (−22%) |
| Look a path's heads up by their text, once, and not by a new `Path` that is taken out and put back | Namespace requests | 9,608,457 to 7,483,680 (−22%) |
| Keep the newest announcement of a head beside its set, which is then mostly empty | Namespace requests | 7,483,680 to 6,844,497 (−9%) |
| Share a path's text with its last head, and work out a size before making the text | Namespace requests | 6,844,497 to 6,359,130 (−7%) |
| Write a namespace's fields from the path, with no `Vec` for each | moq-transport messages | 6,777 to 6,477 (−4%) |
| Look a reader and its group up fewer times for each frame | Tracks with 1, 64 and 512 readers | −2% to −7%, −11% to −18%, −12% to −19% |
| Move only the end of a run of groups that grows, and not take the run out of three trees and put it back | The ledger's steps with 0, 10 and 100 in 256 late | −52%, −49%, −34% |

Without the script's change, object properties would take 6% fewer than moq's. `kongest` and `slab` have none of these, and take what they took.

What we tried and left out:

| Lever | Wire codecs | `kongest` | `slab` | Tracks |
|---|---:|---:|---:|---:|
| `noalias` on every pointer that a function takes, before the changes above | −1.6% to +0.5% | ±0.0% | −0.9% to +1.2% | −4.1% to −2.4% |
| The same, after them | −1.6% to +2.3% | ±0.0% | the same | −2.4% to −0.7% |
| Move large values rather than copy them | ±0.0% | not measured | ±0.0% | ±0.0% |
| `select_unpredictable` for how far a group was read | | | | 0.0% to +0.5% |

- **`noalias` isn't sound that way**, and is only here as the most that a sound pass could add. MIR doesn't say which pointers were a `&mut`, so `mir2rs` would have to take that from elsewhere, and a mistake would be undefined behavior. The compiler can't know it, but the source can: fewer lookups gave the engine up to five times as much, and that is proven.
- **Moves** are sound, since `rustc` checks them, but changed nothing, so LLVM seems to leave those copies out already.
- **`arena::Arena`** has nothing left to hold. Only `Vec` and `Box` take an allocator, and a path is an `Arc<str>`. The one list that lived as long as a call, an object's properties, is gone.
- **`extend_zeroed`** saves clearing memory, which none of these paths do.
- **`std::algebra::Half`** is only there for proofs, and is no code. The engine has one owner, so there is nobody to agree with.

## Sessions

One path of a `moq-lite` session, version 07, as steps for one owner, from both sides: SUBSCRIBE and its answers, groups with their frames, the times and the compression of these, their headers alone, updates, an unsubscribe, the end of a track, tracks of datagrams, announcements, and which tracks a broadcast has. So are the session's own streams: SETUP, tokens and their grants, probes, and GOAWAY. Bytes, what happened to a stream, and the time go in. `next` gives what to open, write, finish, reset or stop, and `due` when to come back. There is no IO, future, lock or clock. [The plan](rattle/PORTING.md#6-session-drivers) has what is left of `moq-net`'s session drivers.

- [`session_parts`](rattle/session_parts) has the send halves, the buffers and the timers, and [`session_streams`](rattle/session_streams) the table of streams with the queue of those that have work. Neither knows a protocol, and the session of [`moq-transport`](#one-path-of-moq-transport) runs on them too.
- [`lite_parts`](rattle/lite_parts) has the messages.
- [`session_ranges`](rattle/session_ranges) has the ranges that a peer asks for, what each makes of a group, and the account of what became of each group. [`session_serve`](rattle/session_serve) answers for them from the [track engine](#tracks): it places each range, finds the next group, and names those that won't come.
- [`session_tracks`](rattle/session_tracks) sends one group, and takes a track from a peer. It [codes its messages](#wire-codecs) with `moq_lite`.
- [`session_frames`](rattle/session_frames) has what a frame says of itself: its time, and its size and bytes once inflated, by [`flate`](#deflate).
- [`session_control`](rattle/session_control) decides who may do what until when, how long a session goes on, and when a probe is due.
- [`session_answer`](rattle/session_answer) tells a peer what it asked to hear of, [`session_asks`](rattle/session_asks) asks a peer and files what it says, and [`session_routes`](rattle/session_routes) runs both as one neighbour of the [route layer's node](#routes).
- [`session_lists`](rattle/session_lists) keeps the tracks that this side offers, tells a peer of them, and hears of the peer's.
- [`session_datagrams`](rattle/session_datagrams) serves a [track of datagrams](#tracks) to a peer or takes one from it.
- [`moq_session`](rattle/moq_session) gives each stream its role.
- [`session_checks`](rattle/session_checks) is not part of a session. It connects two endpoints of either protocol, for random scripts. Nor is [`range_checks`](rattle/range_checks), a model of all that a peer was told about its ranges.

| Claim | How we know |
|---|---|
| Every step ends, and none panics, overflows or reads out of bounds, whatever a peer sends and whatever the order of calls | **Proven** by Rattle |
| A session has at most 256 streams, and buffers at most 65,553 bytes from the peer and 8,192 for it on each, and up to 18 more of a frame's header that came or goes in pieces. Its tracks are in the engine, which has a maximum of its own | **Proven** ([`held`](rattle/session_streams/src/streams.rt)), but for those 18, of which each half is. Its count of each kind, ours or the peer's and in one direction or both, never passes a quarter of the streams ([`Within`](rattle/session_parts/specs/Lib.antt)). That the count is right is **tested** |
| `due` is later than now, so a driver that sleeps until then never spins. A timer that is reached is taken out and given back, so it isn't forgotten either | **Proven** ([`due`](rattle/moq_session/src/session.rt), [`Timers`](rattle/session_parts/src/timers.rt)). That the session then does the right thing is **tested**. How old a group may get isn't among these timers, and only **tested** |
| A session that says GOAWAY with a time, or finishes, ends by then. `due` is no later than that. Once `advance` reaches it, each `next` ends a subscription of ours or closes the connection, and does nothing else, so the connection closes after at most one more call than there are subscriptions | **Proven** ([`IsLast`](rattle/moq_session/specs/Lib.antt)), if the driver calls `advance` at `due` and `next` until it is idle |
| The peer has a right only while something that gives it is live. A token that is refused or withdrawn gives nothing any more, and neither does one whose time is over | **Proven** ([`Access`](rattle/session_control/src/access.rt), [`refuse`](rattle/moq_session/src/control.rt)) |
| A stream with a track or its groups gives the driver bytes only with a permit of the rights as they are now. A permit is made only for a path that they cover, and is void once they change, also after any number of changes | **Proven** ([`Permitted`](rattle/moq_session/specs/Lib.antt), [`still_covered`](rattle/session_control/specs/Lib.antt)). That a stream's permit is for its own path, and what the driver already took, aren't. The first is **tested** |
| **A datagram leaves only for a subscription that is live**, which had its DATAGRAMS_INFO and hasn't ended, with its ID and a permit of the rights as they are now. It has at most 1,200 bytes, and no more than the transport takes | **Proven** ([`Leaves`](rattle/moq_session/specs/Lib.antt), [`next`](rattle/session_datagrams/src/serve.rt)). That a permit is for its own path, and which datagram goes first, is **tested** |
| A datagram that comes reaches a track only if it has at most 1,200 bytes, and its subscription is live and had its DATAGRAMS_INFO | **Proven** ([`aim`](rattle/moq_session/src/datagrams.rt)). That the others are dropped without a word is **tested** |
| What waits for a slow driver or reader has a limit: 212,992 bytes for each track, with 64 more for each datagram, or a single one. All tracks together have at most 256 slabs of 64 KiB | **Proven** ([`Held`](rattle/track_datagrams/src/held.rt), [`slab_store`](rattle/slab_store/src/store.rt)). That nothing older than 20 ms leaves is **tested** |
| **A peer gets each group of its ranges at most once**, whatever the ranges are and however they change: a group that gets a stream had none, wasn't named and isn't covered by the end of another one, and nothing is said of it later | **Proven** ([`Opens`](rattle/session_serve/specs/Lib.antt), [`Account`](rattle/session_ranges/src/account.rt)) of the subscription's own record. That each group in it reaches the wire is **tested** |
| A subscription is only taken for done once each range has its answer, and each of its groups got a stream, is covered or was named: those before the end of the track, or all if it goes on | **Proven** of [`is_served`](rattle/session_serve/src/end.rt) and the subscription's record. That it ends when that says so, and that a group is named with the right cause, is **tested** |
| No range waits for a stream to get its answer. The subscriber reads no group before that, so the groups that have the streams would never end | **Tested** with `klaw` and random scripts. It was proven while there was one range |
| All subscriptions of a session have at most 256 ranges beyond the first of each, and 16 KiB of them, or what `Config.ranges` says. One tells at most 4,096 runs of groups apart, and ends with TOO_FAR_BEHIND once there is another | **Proven** ([`Budget`](rattle/session_ranges/src/budget.rt), [`Account`](rattle/session_ranges/src/account.rt)). That one range or run more ends that subscription alone, and the subscriber may ask again, is **tested** |
| A message is only written where the protocol allows it: no grant after a refusal, one message on a stream with a token or a GOAWAY, no PROBE before the stream has its type, SUBSCRIBE before its updates, at most one START for each range, no DROP before the first one, at most one END, no frame within another or after GROUP_END, and nothing after the end of a stream | **Proven** ([`talk`](rattle/lite_parts/src/talk.rt), [`control`](rattle/lite_parts/src/control.rt)) |
| A send half is finished or reset once, or the connection closes, and the driver is told of that once. It isn't finished while bytes wait | **Proven**: [`Half` and `Ending`](rattle/session_parts/src/half.rt) are linear |
| What a peer announces stays within what the application allows: claims and routes together, the places that the claims are filed at, and the bytes of their paths. By default that is 100,000 and 16 MiB | **Proven** ([`Claims`](rattle/session_asks/src/held.rt), [`Routed`](rattle/session_asks/src/routed.rt)). What else is kept for each of them, that a peer can ask for no more than one ANNOUNCE_REQUEST holds, and that what waits for a peer that doesn't read grows with what there is and not with each change, is **tested** |
| A peer whose prefixes have the node hold more claims above them than that number is cut off, however slowly it reads. A claim counts once for each such prefix | **Proven**: a [`write`](rattle/session_routes/src/routes.rt) that succeeds, and leaves the stream open, found the node's count within the limit. That the count is right is **tested**. moq has one limit for these and for what the peer announces, and here each has its own |
| On an Announce Stream, no route or claim goes before the first OK, each OK answers one edit, nothing comes between the parts of an edit or between claims and the floor that ends their batch, and only a relay that talks to another says routes and floors | **Proven** ([`Says`](rattle/lite_parts/src/announce.rt)) |
| When an open session knows its peer, and has room for a message but none to write on that stream, all that the node gave it is said. An edit of the peer's without its OK is then with the node, and what this side wants was asked for, or is once the peer has answered the edit before | **Proven** ([`write`](rattle/session_routes/src/routes.rt)). That the node then answers is **tested** |
| **A list of tracks is within its limits**, in number and in the bytes of their names, by default 1,000 and 256 KiB for each list. A broadcast of this side has at most 256, and its peer is owed at most 256 tracks that went, however often they come and go | **Proven** ([`Known`](rattle/session_lists/src/hearing.rt), [`Shelf`](rattle/session_lists/src/shelf.rt), [`Listing`](rattle/session_lists/src/listing.rt)). That a list past its limits ends, and the session goes on, is **tested** |
| **SYNCED comes once**, and again only after a TRACKS_INCOMPLETE, both in what this side says and in what it takes from a peer. Nothing follows the end of a list | **Proven** ([`Lists`](rattle/lite_parts/src/listing.rt), [`Follows`](rattle/session_lists/specs/Lib.antt)). That a TRACKS_INCOMPLETE goes only to a peer whose SETUP allows it, and that a track that is there already or was never there closes the session, is **tested** |
| When a list has room for a message and none to write, no track that went is left to tell of, and as many tracks were told as the broadcast has. The peer has its SYNCED if those are all. If it knows TRACKS_INCOMPLETE, it has that if they aren't. A broadcast that ended leaves nothing but the end | **Proven** ([`Rests`](rattle/session_lists/specs/Lib.antt)), of the broadcast that `write` is given. That these are the right names, and that the session wakes each list after a change, is **tested** |
| When `route` says that nothing is left to do about announcements, it has last looked at the peer's rights since they changed. What it then takes for the peer to subscribe to is just what they cover | **Proven** ([`Goes`](rattle/moq_session/specs/Lib.antt), [`subscribe`](rattle/session_control/src/access.rt)). That nothing outside them is announced, and no claim taken outside of what the peer may publish, is **tested** |
| The driver does what it is told | **Tested**. It is Rust, after the proof |
| The times that a session says and reads never go down within a group, from its key on, and each is the one before it plus the delta on the wire. A group ends no earlier than its last frame. A time that breaks this is refused, whether it comes from the peer or from the application | **Proven** ([`Times`](rattle/session_frames/src/times.rt), [`write` and `close_at`](rattle/track_parts/src/group.rt)). That these deltas are the ones on the wire is **tested** |
| A compressed frame says how large it is, and nothing is inflated unless that is within the reader's limit, at most 32 MiB, and its slice isn't longer than `flate` makes of so many bytes. A reader gets a frame only with just as many bytes as it says. An `Inflater` keeps at most what `flate` does, and one slice | **Proven** ([`check`](rattle/session_frames/src/pack.rt), [`Gives`](rattle/session_frames/specs/Lib.antt), [`held`](rattle/session_frames/src/inflate.rt)) |
| Each group is compressed by an encoder that starts anew, a frame comes out as it went in, and the engine is billed for each encoder | **Tested**. `flate` alone is proven to [read back what it wrote](#deflate) |
| Answers are the right ones: that a range gets its START, which groups are sent, what is called lost or whole, when a subscription is over, which broadcasts and tracks a peer hears of, which code it hears, and what an estimate is | **Tested** by the checks below |
| Two endpoints come to rest, the subscriber gets the whole track or a reason, and each shows what the other announces, and which tracks it has, as far as the rights go | **Tested** with `klaw` and random scripts, below. **Not proven:** the contracts of `pump`, `write` and `route` rule out some kinds of stall, and none speaks of the others |

**Two endpoints come to rest.** [A model](generated/moq_session/tests/model/mod.rs) runs the translated code itself in `klaw`, in three test programs, for [a track](generated/moq_session/tests/model_tracks.rs), [what takes time](generated/moq_session/tests/model_times.rs) and [announcements](generated/moq_session/tests/model_news.rs). It has one track of at most three groups, over streams that hold 64 bytes or 9. It tries every order of deliveries in 23 scenes, which have 322 to 236,978 states: a whole track, one with times and compressed frames, the headers of that alone, one without groups, one that isn't there, one of a broadcast that the subscriber names while a newer one has its path, full streams, a subscriber that leaves, one that asks for another end, and sessions with so few streams that groups wait for one, or for the subscriber to read. In six of them time passes too, and each timer may fire as soon as it is set: rights end, a token is presented again or withdrawn, and either side drains or closes. No group leaves after the rights to it ended, and a session closes in time and with the right code. A peer takes the streams of a kind in order, and leaves those that it has no room for. The subscriber's reader looks after each step. In each fair run both sides come to rest, and the subscriber gets the track or a reason. It finds a planted START that is lost, a planted reset of a group that should have ended, and an identity that the subscriber leaves out.

Sixteen more scenes, of 158 to 136,089 states, are about announcements: some that go one way, both ways, through streams that hold 9 bytes, before the SETUP, or beside a track, two relays that trade routes, wants that change while the last change is under way, and an end that leaves. In others the rights change, whether or not the other side asks what they are, or end with the token that gave them or with the session. In each fair run both sides come to rest, and each shows just what the other announces and the rights let through. If any of the first four writes to an Announce Stream is lost, the model finds it.

Eleven more, of 28 to 1,312 states, list the tracks of a broadcast while they come and go, through streams that hold 9 bytes too: before the SETUP, once and once more, until the broadcast or the rights to it end, and with a publisher that may not know of all. In the end the subscriber has just the tracks that there are, or the reason why not. If any of the first three writes of an answer is lost, the model finds it.

Nine more, of 84 to 220,515 states, have a track of datagrams that get lost, come twice and overtake each other, also through streams that hold 3 bytes, with one end that leaves or closes and with rights that expire. Any of them may be missing at the subscriber, but none is there that wasn't sent, and none leaves after the rights to it ended. If the answer to a DATAGRAMS is lost, the model finds it.

All this says nothing of longer tracks, of two tracks at once, or of a delivery that takes a part of what waits.

[Random scripts](generated/moq_session/tests/interpreter.rs), 5,000 in each run, go further: 40 bytes in each direction, any part of what waits, time that passes, and a session of any of these sizes. Each has to come to rest too. [Another kind](rattle/moq_session/src/life.rt), also 5,000, plays the life of a session: tokens that are granted, refused, changed, expire or are withdrawn, estimates and targets, GOAWAY and its deadline, with time that likes to stop right at a deadline or 1 ms before it. A ledger beside them says what each peer may have, and nothing else may come. [A third](rattle/moq_session/src/announcing.rt), 5,000 more, changes what each side announces, wants and grants, by the connection or by tokens that expire, with as few as 12 streams. In the end each shows just what the other announces and the rights let through. [A fourth](rattle/moq_session/src/naming.rt), 5,000 more, changes the tracks of a few broadcasts, and who lists them. A copy that the subscriber keeps from the news has to be what the publisher has. [A fifth](rattle/moq_session/src/framing.rt), 5,000 more in release and 1,000 in debug, has a track of any kind, with or without times, compression and payloads, whose groups say where they end or don't. Every group that arrives has to be the one that was written. Half of the subscribers have an engine without room for the track. They may lose groups, and still have to come to rest within a few seconds. [A sixth](rattle/moq_session/src/feeding.rt), 5,000 more, trades datagrams on tracks that come, change their priority, lose their rights and end, over a transport that loses, repeats and swaps them and whose limit changes. [A seventh](rattle/moq_session/src/serving.rt), 5,000 more, is a peer that asks for ranges and changes them, while groups come late, out of order, or not at all, get old, and are aborted or evicted, and few of them can have a stream. [A model](rattle/range_checks/src/audit.rt) has all that the peer was told, and knows what it may expect: one answer for each range, one stream or one word for each group, for the right reason and not too late, the most urgent group first, the end of each group that a range cuts short, and a word on each key in the time of a group that ended without saying so to the peer. The same scripts run once more on a track with times, where a group also says until when it goes, and gets too old by the media. Besides, [every script of four steps](generated/moq_session/tests/ranges.rs) out of eleven runs, in three settings.

**It talks with `moq-net`.** `just parity moq_session` connects one of ours with one of `moq-net`'s, in memory. Each is publisher and subscriber, and client and server. They exchange whole tracks, 500 groups at once, and groups that `moq-net` ends without saying where. They join a live edge, start at a time, update, unsubscribe and refuse. `moq-net`'s subscriber asks ours for several ranges, and gets each group once. [One scripted peer](parity/wire/tests/session/ranges.rs) asks both publishers for the same ranges of the same track, by hand and at random, and changes them. They say the same, but for differences that the test names. On a track with times, only eleven cases by hand compare them. Of several broadcasts of a path, each gets the one that it names. Each hears what the other announces, changes and ends, also as relays that trade routes. That follows the rights of either side as they change, come with a token, and expire. Each also lists the tracks of the other, with what they say of themselves, as they come, finish or go, across one of `moq-net`'s relays, and up to the limit of either. What was listed can be read. Datagrams go both ways, of up to the largest size, until the track ends, the subscriber leaves or the rights do. An identity that a session minted stays one, whether we list such a broadcast or announce it further.

[Random tracks](parity/wire/tests/session/frames.rs) go between the two in each direction: with any timescale or none, compressed or not, with payloads or headers alone, in slabs of several sizes, and with holes between the groups. Each frame, time, size and end has to arrive, without anybody waiting for a timer. A run has 150 in each direction, and 200,000 passed once.

A subscriber that loses a group before it hears where that ends may never hear which keys come behind it. As in `moq-net`, it waits a second for them, and then takes them for lost up to the next group that has started or was named, or up to the track's end once the publisher said it. This holds for tracks with times alone, and is **tested** only. A subscription that asks for an end, and loses the last group before it, may stay open until the publisher says END or the application unsubscribes: nobody can tell that from a group that is still to start.

**The Rust is tested** on [conversations](rattle/moq_session/mir/cases.txt) that Rattle's interpreter runs too, some with hostile bytes, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri.

Tests found six mistakes that the proof allowed, while we wrote it. A GROUP in two pieces closed the session. After an update, a START left out groups that were still under way, groups were named twice, and a DROP of an old range closed the session. A stream that the peer had stopped was never reset. A STOP that came before its RESET hid the reason. A review found nine more, and [each has a test](generated/moq_session/tests/endpoints.rs) that fails without its fix:

- A reader left out the first group if the second came earlier.
- No group said GROUP_END, and one that came without it was taken for whole.
- The end of a frame in a chunk of its own became another frame.
- A subscriber that kept up lost a group whose front the engine had dropped.
- A group whose stream was stuck outlived the subscriber's max age.
- An update dropped that max age.
- A subscription that didn't fit ended the application's track, and stopped streams that nobody had opened.
- A Track Stream stayed open after its subscription.
- An answer woke a reader of the application that didn't wait.

Later reviews found twelve more, and fixing those another one. Each has a test there too:

- **Both sides stopped for good.** If an update came before START, and the groups had all the streams that a subscription gets, the publisher waited for a stream before it answered, and the subscriber for the answer before it read. The model had never run out of streams, and now does. A contract rules it out too.
- An update that no newer group followed was never answered.
- Once all 256 streams were taken, groups that were still in the cache were given up. Now they wait for a stream, and the subscription that waited for longest gets the next.
- A stuck group lost its deadline once the engine had evicted it.
- A reader waited a second for a group that a DROP, a SKIP or a GROUP_END had already ruled out.
- A group without frames was lost if its stream ended before START.
- START called a group over that had been cut short.
- A max age was over up to 99 ms early.
- An update of the max age didn't hold for the groups that were under way.
- A reset of the Track Stream ended a subscription that already had its answer.
- A request for a broadcast of a certain identity got another one's groups.
- A group that was still the newest was called old once the engine had dropped its front.
- A session that closed itself over a mistake of the peer's left its subscriptions open, and their readers waiting.

Times, compression and headers had four, all found by these tests:

- **A slow group was lost behind 64 later ones.** On a track with times each group is a run of its own, and a subscriber that kept 64 of them gave up the lowest gap, though the group in it was still coming. Now it gives up one that no open group is in, if there is any.
- A reader waited a second at each hole, although the group before it said where it ends.
- A stream that was blocked didn't hear that its group had got too old by its media.
- To compress a frame of a group that was finished left its encoder in use.

Reviews found eight more in them. All but the last have a test that fails without the fix:

- **A subscription never ended.** Its engine had no room for a group on a track with times, so nobody said which keys came behind it.
- A frame over the limit of one reader ended the group for all of them. Now only that reader loses the group.
- A group that was stopped after its GROUP_END was queued left the keys behind it unnamed.
- A group that `append` started too early stayed open without a frame, and the track never got past it.
- A first frame at another time than its group's key went in, and then every subscriber's stream was reset. Now the application hears it.
- A frame that was refused for its length still said where its group starts, so the group before it had to end there.
- The keys behind a lost group were given up when the next one ended, not when it started.
- An encoder stayed after its track was closed or its group evicted, until another group needed one.

A planted mistake went unseen at first: a frame's time stayed for a later one that has none. [A test](generated/moq_session/tests/endpoints/frames.rs) now sees it.

With many ranges, the model, the talks with `moq-net` and tests of the draft's rules found five more that the proof allowed:

- A slice that ended just where its group did said no GROUP_END, so the subscriber couldn't tell that no more frames come.
- A stream stayed open if an update moved its end before what it still had to say.
- An update left the end of a group that was under way where it was.
- A closed session still had something due.
- A second SUBSCRIBE with an ID that is in use was served. That is a violation.

Reviews found four more:

- **A subscription with 4,096 runs gave up its lowest gap, also if a group waited in it** or one before it was still going to say what is there. Now it ends.
- **Where 64 gaps or more were before a subscription, it didn't hear of new ones.** One step of the search looked at so many, and then took it for done.
- A group that got too old just as the peer's stream had no room left was never named.
- A live join that goes further back than the first group started with a group that never was, and no test had looked at that. Now the model and the random talks with `moq-net` do.

Ranges on a track with times brought seven more. The [random scripts](rattle/moq_session/src/serving.rt) found the first five, and a look at the draft the sixth:

- **A subscription never ended.** The keys that a group on its way could still account for weren't looked at again once that group was lost.
- The same happened to keys past the newest group once a group before them ended without a word on where it ends.
- Keys in the time of a group that had no stream yet were named, and then the group went out and accounted for them again.
- A stream that ended could still get a new priority.
- A group that was evicted while it was the newest never got too old, so its stream kept a priority that no range asked for.
- A gap that the publisher declared was named as dropped, not as skipped.
- **All gaps were named at once, before the groups between them went out.** Our subscriber tells 64 runs of keys apart, so it gave up a group that was still to come. A test of slow groups found that one.

So the proof kept out panics, endless loops and buffers without a bound, and none of these 56, which are about what a session should say and when.

Announcements had twelve mistakes that the proof allowed as well. Talks with `moq-net`, the scripts and the model found five:

- Their stream started with the number of another one. Our own two ends agreed on that.
- An end that left before the peer's SETUP failed.
- Broadcasts were still shown after their peer had finished its stream, and a grant that changed after that closed the session.
- A region that was granted and taken away again left a prefix waiting for good.

The other three came up while we stated `write`'s contract, for which it had no proof. A side that left in the midst of the peer's edit closed the session over it. When the peer left in the midst of our batch, its floor was lost, and our side could never leave. When it left in the midst of our edit, the rest was lost.

A review found four more:

- **Broadcasts that came and went piled up without a bound** if the application never asked for the news.
- So did changes of what a peer lets us ask for, while it left our edit without an answer.
- A relay that decides on another one's rights after it has read its SETUP closed the session before. No script had begun without rights. Now they do, and find it.
- A relay that asked for all anew, in one edit, wasn't told what there is.

Each has [a test](generated/moq_session/tests/announce.rs) that fails without its fix.

Lists of tracks had six. The random scripts found one: a second request for the same list replaces the first, but the first may arrive later, and then it replaced the newer one. Now the order counts in which the peer opened them. A review found three more, of which the last cost time only:

- A track that had finished before it was offered was told of as removed.
- `publish` told peers a maximum age that this side didn't keep to. Now it does.
- To hear of one track copied all that waited behind it.

A later round found two more:

- **A broadcast whose identity a session had minted couldn't be listed by it**, since an application got only the text. Now it gets an `Identity`, which only `announced` can give as a minted one, and each call takes that.
- A new broadcast hid the one that was announced at its path as soon as it had a track, before it was announced itself.

Datagrams had one that the proof allowed, and the random scripts found it: **no datagram ever left**, as a subscription forgot that it had some once its stream was looked at.

**Which broadcast a request gets that names no identity:** the newest of those that are announced at its path, as with `moq-net`, even if that has no track yet. So publish the tracks of a new one before announcing it. `moq-net` has nothing for the peer if none is announced, and ours then gives the newest that has a track. A [talk](parity/wire/tests/session/tracks.rs) takes both through the same nine steps.

**One that names an identity gets that broadcast or is refused,** by `subscribe` as by `list`. If that one is announced no more, a subscription goes on as long as its track does. Once the track is closed, the subscription fails, and no other broadcast of the path takes over. So does `moq-net`. Both say UNROUTABLE if the broadcast is gone, so that the subscriber asks elsewhere, and INTERNAL_ERROR if only its track is. All this is tested, not proven.

**It takes fewer instructions than `moq-net`.** `just rs-bench moq_session` compares the first two, and `swole` counts all three. It sends one group from one session to another. "Steps" has no transport, and the other two use the same one, in memory:

| Frames of a group | `moq-net` | ours | | steps |
|---|---:|---:|---:|---:|
| 1 of 64 B | 140,116 | 36,843 | −74% | 23,641 |
| 30 of 64 B | 472,995 | 87,446 | −82% | 73,032 |
| 30 of 1200 B | 476,435 | 272,013 | −43% | 144,880 |
| 30 of 1200 B, each as it comes | 1,276,170 | 452,963 | −65% | 189,262 |

These don't do the same work. `moq-net` also has statistics, and works across threads. Times and compression aren't in use here. That a session knows of them costs a group of small frames 1% to 2%, most of it once for each group, and one of large frames nothing. Ours copies each frame into a slab, which is what most of the third row is, where `moq-net` shares its bytes.

**More ranges cost more, for each of them.** In instructions, for a session that publishes to a scripted peer, with its transport. In the first two rows all ranges are live joins, and each group goes to all of them at once. In the last they are of older groups:

| Ranges | 1 | 16 | 200 |
|---|---:|---:|---:|
| A group | 37,000 | 66,000 | 419,000 |
| An update that retunes one | 18,000 | 37,000 | 449,000 |
| One that removes one and adds another | 28,000 | 49,000 | 430,000 |

So a session [has a limit](rattle/session_ranges/src/budget.rt), `Config.ranges`, by default 256 beyond the first of each subscription. A SUBSCRIBE or an update that goes past it ends that subscription with NOT_SUPPORTED.

**Ranges.** A group goes out for the most urgent range that still wants it, by that one's priority and order, also after an update: `Event::Priority` then says how urgent its stream is now. Only what live joins alone want gets too old, by the largest max age among them. A gap that nobody declared isn't named while the track goes on, since a group may still come there. A gap is named only once the group before it went out or has a name, so a subscriber has few runs of keys to tell apart. On a track with times a live join goes back by the media, a group is named with all of its time, and keys that a group before them may still account for wait for that. `Event::Wanted` says that a subscriber wants a new group, if the track's [`Info`](rattle/moq_session/src/edge.rt) offers a refresh.

**A subscriber without room** leaves a group's bytes to its stream, whose flow control then holds the publisher back. Only a group that gets nowhere for a second is lost, as `EVICTED`.

**A track says what its frames have.** `publish` takes it in an `Info`: a timescale, whether frames are compressed, a max age, a priority, and how often to ask again. A group of a track with times has the time of its first frame as its key, which `append` picks like `moq-net`'s `append_group`. The max age holds for the publisher's track and, once TRACK_INFO came, for the subscriber's. Where the copies and conversions are:

- `deflate` makes a compressed frame, and `inflate` one that isn't, into buffers of their own. The engine has only what is on the wire, so a relay passes frames on without either.
- `subscribe_headers` asks for the times and sizes of frames without their payloads. It has a `Headers` and a `HeadersReader` of its own, so nobody can take these for the frames, and nothing can offer them to others.
- moq-lite 08 plans to drop those sizes, so don't build on them.

**Datagrams** need a transport that has them, so the driver says how large one may be, and 0 over QMux. Then nobody can subscribe to such a track, which gets NOT_SUPPORTED, where `moq-net` answers and sends nothing. After `Event::Datagrams`, `next_datagram` and `datagram` lend the next one, the most urgent first. A driver without room for it drops it. The bytes are copied into a slab when they are written, and once more into the one that leaves. On both sides a track drops a time of 2^61 or more if its times have units, as `moq-net` does. The draft doesn't say what becomes of a subscription whose subscriber finishes its half: ours ends with a FIN if it had its answer, and else with a reset, as with `moq-net`.

**What it can't do:** asking for more than one range itself. It mounts nothing elsewhere, and speaks no version before 07, though `moq-net` does for clients that are deployed. Two relays tell each other all, so between them announcements begin once each has the rights to all. After a GOAWAY, its node takes what goes through the session as the last choice. An endpoint has one session, so nothing here tests what that does to others. Nor does the node know which peer is a client, as [`session_routes`](rattle/session_routes/src/routes.rt) always passes `local: false`. With several sessions on one node, a client could name another relay as its claim's announcer, and by ending the claim hold back that relay's own.

The driver measures the bandwidth, and sends the padding that a peer asks for to find more of it. An application decides on tokens, and closes a session whose last right is gone if it wants that, as with `moq-net`. A peer has at most 8,192 bytes to hear of its rights in, a GOAWAY's address and our tokens 8,000, and a reason of over 1,000 is left out. [The plan](rattle/PORTING.md#6-session-drivers) has the rest.

### One path of moq-transport

The same path in the IETF's `moq-transport`, draft 23, the newest that `moq-net` speaks: SETUP, SUBSCRIBE and its answer, groups with their objects, updates, an unsubscribe and PUBLISH_DONE, from both sides. It is a spike, for [the plan](rattle/PORTING.md#6-session-drivers).

- [`ietf_tracks`](rattle/ietf_tracks) publishes a track to a peer or takes one from it, knows the tracks by their aliases, and has the messages. It runs on the engine and on `session_parts` and `session_tracks`, as `lite` does.
- [`moq_ietf_session`](rattle/moq_ietf_session) gives each stream its role, in the same [`session_streams`](rattle/session_streams).

A group can overtake the SUBSCRIBE_OK that names its track. Its stream then waits, with nothing read after the header, so its bytes stay with the transport. At most 16 do, so that strays never take most of the 64 streams that groups may have. They wait for a second, as in `moq-net`, and only while a SUBSCRIBE has no answer. One more is stopped.

| Claim | How we know |
|---|---|
| Every step ends, and none panics, overflows or reads out of bounds, whatever a peer sends and whatever the order of calls | **Proven** by Rattle |
| A session has at most 256 streams, and buffers at most 65,553 bytes from the peer and 8,192 for it on each. It offers at most 256 tracks. Its count of each kind of stream never passes a quarter of them | **Proven** ([`held`](rattle/session_streams/src/streams.rt), [`Whole`](rattle/moq_ietf_session/specs/Lib.antt)). That the count is right is **tested** |
| At most 16 streams wait for an alias | **Proven** ([`Aliases`](rattle/ietf_tracks/src/alias.rt)). That each goes on, or is stopped in time, is **tested** |
| `due` is later than now | **Proven** ([`due`](rattle/moq_ietf_session/src/session.rt)). That the session then does the right thing is **tested** |
| Once the peer broke the protocol, each `next` ends a subscription of ours or closes the connection, and does nothing else, so the connection closes after at most one more call than there are subscriptions | **Proven** ([`IsLast`](rattle/moq_ietf_session/specs/Lib.antt)) |
| When a subscription's groups wait for a stream, it has said SUBSCRIBE_OK and answered each update that it read | **Proven** ([`pump`](rattle/ietf_tracks/src/publish.rt)) |
| A message is only written where the protocol allows it: SUBSCRIBE before its updates, and each update after the answer to the one before. One OK or error for a SUBSCRIBE, no group before the OK, one answer for each update, and PUBLISH_DONE last. No object within another or after the group's end, and nothing after the end of a stream | **Proven** ([`talk`](rattle/ietf_tracks/src/talk.rt)) |
| PUBLISH_DONE goes only when no stream of its subscription is open, and says how many there were | **Proven** ([`Response`](rattle/ietf_tracks/src/talk.rt)), if each stream's `Ticket` goes back to the subscription that gave it. It is linear, so none is forgotten. That it is the right one is **tested** |
| A send half is finished or reset once, or the connection closes, and the driver is told of that once | **Proven**, as in `lite` |
| Answers are the right ones: which groups are sent, what is called lost or whole, when a subscription is over, and which code a peer hears | **Tested** by the checks below |
| Two endpoints come to rest, and the subscriber gets the whole track or a reason | **Tested** below, and **not proven** |

**Two endpoints come to rest.** [`tests/model.rs`](generated/moq_ietf_session/tests/model.rs) runs the translated code in `klaw`, with one track of at most three groups. It tries every order of deliveries in 11 scenes, which have 26 to 6,722 states: a whole track, one without groups, one that isn't there, streams that hold 9 bytes, a group that comes before its name, a subscriber that leaves or asks for less, updates and groups while streams run out, and time that passes at any moment. It finds a planted answer that is lost, and a planted reset of a group that should have ended. It has no word on longer tracks, or on two at once. [Random scripts](generated/moq_ietf_session/tests/interpreter.rs), 5,000 of two endpoints and 5,000 of a hostile peer in each run, cut the bytes anywhere, and each has to come to rest too.

**It talks with `moq-net`.** `just parity moq_ietf_session` connects one of ours with one of `moq-net`'s, in memory, as publisher and as subscriber: whole tracks, a backlog of groups, a live edge, an update, an unsubscribe, a refusal, and a track that is given up.

**The Rust is tested** on [conversations](rattle/moq_ietf_session/mir/cases.txt) that Rattle's interpreter runs too, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](#which-cases-miri-runs) in Miri. Of the mistakes that we planted in the code by hand, a contract refuses 19, and 12 more, which the contracts don't rule out, fail [a test](generated/moq_ietf_session/tests/endpoints.rs).

The proof allowed three mistakes that we know of. The interpreter found the first and a review the others, which each have a test now:

- A stream that waited for its name and was given up kept its role, and so was worked on again and again. Each step ended, and `next` never came to rest.
- A track that left out 64 groups in different places lost its subscription.
- A group that came while its subscription wanted less was waited for once it wanted more.

**It takes fewer instructions than `moq-net`**, counted as for `lite`, which is beside it:

| Frames of a group | `moq-net` | ours | | steps | ours for `lite` |
|---|---:|---:|---:|---:|---:|
| 1 of 64 B | 140,220 | 32,871 | −77% | 20,170 | 33,761 |
| 30 of 64 B | 505,239 | 86,833 | −83% | 73,471 | 83,992 |
| 30 of 1200 B | 508,582 | 267,025 | −47% | 139,591 | 269,153 |
| 30 of 1200 B, each as it comes | 1,769,283 | 418,056 | −76% | 179,000 | 441,700 |

These don't do the same work either, for the same reasons.

**What it can't do** is in [the plan](rattle/PORTING.md#6-session-drivers): among others fetches, namespaces, PUBLISH and datagrams. It refuses such a request with a reason. A subscriber that asks `moq-net`'s way for the group under way gets the next one, as that takes a fill.

## Priority queue

[`moq_priority`](rattle/moq_priority/src/priority.rt) is moq-net's [`priority.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-net/src/priority.rs), which ranks a session's group streams: the first 255 in a sorted list, and the others in a set. It started as [a port in Rattle's dialect of Rust](rattle/GUIDE.md#port-in-the-dialect-of-rust-first).

**It runs no code of an executor.** Whoever waits is a number, and a change gives a [`WokenTicket`](rattle/wait/src/ticket.rt) for each that has to wake. The queue has one owner and no lock. [`rattle-priority`](priority/src/lib.rs) is safe Rust around it, with moq's API: handles that end when dropped, one `Waker` for each entry, and the lock, which is open whenever a waker runs or goes.

| Claim | How we know |
|---|---|
| Every function of the queue ends and none panics, whatever the calls. So each `expect`, `assert!`, index and `remove` that moq's file has too can't fail | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| `insert`, `remove` and each half of `steer` give one ticket for each entry with a waiter whose rank changed, and no other. Whoever waits on one that kept its rank still does | **Proven** ([`Woke`](rattle/moq_priority/specs/Wakes.antt)). A proof fails if the queue loses a ticket, gives one twice, wakes someone whose rank stayed, or leaves the waiter there beside its ticket: we planted each |
| No ticket is lost in the queue, or by who calls it from Rattle | **Proven.** They are linear, so losing one doesn't compile. A Rust caller gets numbers from `pop_woken`, which it can ignore |
| The rank that a handle or `watch` gives is where its entry is | **Proven** ([`Ranks`, `Parked`](rattle/moq_priority/specs/Wakes.antt)) |
| The list and the set are in order, nothing in the set ranks above the list, and each entry says where its item is | **Proven**, as [one invariant](rattle/moq_priority/specs/Queue.antt) |
| [A handle in Rattle](rattle/moq_priority/src/queue.rt) has its entry until its `end` | **Proven**, by [claims](rattle/moq_priority/src/claims.rt) that exist only in the proof. For the handles of `rattle-priority`, which threads share, it is only **tested** |
| The set is empty unless the list is full | **Tested** only |
| `rattle-priority` wakes the right task once, with the lock open, and a change allocates nothing once its buffers have grown | **Tested** by [its tests](priority/tests), on x86-64 also with AddressSanitizer. A waker that panics leaves no stream behind. They saw all three mistakes that we planted in it |
| It ranks and wakes as moq's own file | **Tested** by [`just parity moq_priority`](parity/priority/src/lib.rs), wrapper included, on 2,000 random scripts of 293,095 steps |
| The Rust does the same as Rattle's interpreter | **Tested** on [recorded scripts](rattle/moq_priority/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7) |

**A change takes 13 to 43% fewer instructions than in moq's file, and one that wakes many takes 10 to 14% more,** wrapper included. `just rs-bench moq_priority` opens some streams, and then 1,000 more, each of which closes the oldest. In `churn` they wait once, and in `parked` each that is woken waits again:

| Instructions | 16 streams | 200 | 1,000 |
|---|---|---|---|
| `churn`, moq's file | 2,220,457 | 13,027,950 | 15,932,380 |
| ours | 1,922,623 | 7,369,293 | 10,945,234 |
| the port before, with moq's wakers in it | 1,948,989 | 9,222,113 | 12,262,819 |
| `parked`, moq's file | 3,269,225 | 26,947,697 | 44,600,376 |
| ours | 3,593,175 | 30,578,892 | 49,276,877 |

- moq's file has `#[inline(always)]` on `update_location` here, as the port has. Without it, it takes more.
- The loop that renumbers what is behind a change got cheaper, since it moves no waker. Each wake costs about 40 instructions more, since its `Waker` has to be found by its number.
- This is Cargo's default release profile, where rustc splits the code in ways that a small edit moves: `parked` was also 3 to 10% more once. With one codegen unit, moq's file gains more: `churn` then takes 7 to 37% fewer than it, and `parked` 15 to 20% more.

**What differs from moq's file:**

- A drop and `watch` drop the old waker once the lock is open, since that may run code too.
- A search of our own stands in for `binary_search`, whose contract in the dialect says too little.
- `Priority` has no `Ord`, `PartialEq` or `Debug` in Rust, as `mir2rs` writes no such `impl` for a type with private fields.

As in moq, `steer` takes a stream out and puts it back, so it also wakes streams in between whose rank ends the same.

## Cancellation

[`rattle/cancellation`](rattle/cancellation) has one small task twice, to decide if our state machines should be futures. A frame comes on a stream into a [slab](#slabs). Whoever stops early must give the slab its bytes back and tell the peer to stop. It is native Rattle with a stream in memory, and nothing ships it.

- [`steps.rt`](rattle/cancellation/src/steps.rt) is the sans-IO way: a linear `Receiver` that borrows the store for each step, and one `end` for all ways to stop.
- [`task.rt`](rattle/cancellation/src/task.rt) has `receive`, an `async fn` with a `canceled` clause, and `receive_all`, a `#[linear]` one around the steps.

**We decided:**

| | | Why |
|---|---|---|
| Coroutines in `mir2rs`, and in a translator to JavaScript | **No** | A pass of about 1,000 lines that only tests would check, for futures that we don't want to write |
| `async fn` in native Rattle binaries | **No** for a protocol's state. At most a thin shell around steps, which then is `#[linear]` | It proves less, with more lines, and is no faster |
| `canceled` clauses | **Yes** on any `async fn` that can be dropped and holds something. **No** as a reason to write one | They find real mistakes, but neither a hang nor `mem::forget` |

| Claim | How we know |
|---|---|
| Both leave the same behind, wherever their executor stops them: the whole frame, or no piece of the slab and a stream that is told to stop | **Proven** by Rattle, as [one contract](rattle/cancellation/specs/Lib.antt) for both |
| The steps have a result once they waited more often than twice the bytes that the stream has left, plus one | **Proven** for the steps. **No clause can say it of a future** |
| Dropping the future at any `await`, or before its first poll, does the same | **Proven**, by its `canceled` clause |
| They agree on 5 streams, each stopped after 0 to 11 waits | **Tested** by `just cancellation-sim` |
| A waker is called | **Nothing says so,** of either. The stream in memory never needs one |

**What each can say:**

| | Steps | `async fn` | Linear `async fn` around the steps |
|---|---|---|---|
| Stopping early cleans up | `end`, which linearity makes everyone call. It says how to end the stream, and only the driver's contract says that this was done | `canceled`, and a guard whose `Drop` does it | Can't be stopped early |
| `mem::forget` | Doesn't compile | **Passes:** the piece stays out and the stream open | Doesn't compile |
| Progress | A clause of `push`, and one of the driver | Can't | Can't, but `push` still does |
| Two at once on one store | They can borrow it in turn, but [see below](#what-the-cancellation-example-lacks) | No, as each borrows the store until it ends. In a `RefCell`, contracts see nothing of it | No |

**A stuck task passes.** [`hang`](rattle/cancellation/src/task.rt) waits forever and never reads, and is proven `#[total]` with the clauses of `receive`. That is no mistake in Rattle, whose docs say that no contract says that a future is ever ready. A `push` that takes nothing and asks for more fails its `progress` clause.

**What they cost.** Lines leave out blanks, comments and the 150 lines of proof that all share. Instructions are those in user space for each frame at `-O3`:

| | Steps | `async fn` | Linear `async fn` around the steps |
|---|---:|---:|---:|
| Lines of source, with the driver | 88 | 78 | 40, and 65 of the steps |
| Lines of proof | 102 | 175 | 73, and 25 of the steps |
| A frame of 64 B in one read | 194 | 194 | 172 |
| 1200 B in one | 323 | 322 | 300 |
| 4096 B in 8 | 1,184 | 1,204 | 1,182 |
| 4096 B in 64 | 5,423 | 5,612 | 5,590 |

The linear one takes 22 fewer than the `async fn` for every frame, as its driver counts no waits and has no guard to drop. With 64 reads it still takes more than the steps.

The `async fn` needs more proof for its guard, for each `await`, and to carry its clauses through an executor that takes any future. Its body reads better, as one loop with no `Step`.

**What `mir2rs` would need.** In the MIR, `receive` is a struct with a tag and what lives across an `await`, and plain functions that make, poll, finish and drop it. Only `poll` is new: it starts with `entry resume`, which jumps to one of its `label`s by the tag, and here one of them is in a `switch` in a loop. Rust has no such jump.

- With those three lines taken out of a copy, `mir2rs` translated all the rest, the `Waker` included. So the jump is all that is missing inside a crate.
- Rattle has [a pass](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/passes/common/resume) that turns the jump into nested blocks and copies the rest of a loop's turn. It is 1,004 lines of Rattle, and 2,389 of contracts and proofs. Ours would have no proof, and make the 11,200 lines that we only test up to a tenth longer, with the most intricate control flow in them.
- To hand Rust such a future also takes `Pin`, wakers and lifetimes at the [boundary](#what-safe-rust-can-call), which we haven't estimated.

So [`mir2rs` refuses a coroutine by name](mir2rs/tests/refuse.rs), as **tested**. If a crate that we ship ever needs one, port that pass first.

### What the cancellation example lacks

- **A frame in several pieces.** A piece only grows while nothing is written behind it. So if two receivers take turns on one store, the first gives up its frame, although the store has room. [`cache.rt`](rattle/slab/src/cache.rt) starts another piece there, and a real receiver has to as well.
- **A promise that a frame arrives.** Any version may give up, and the contract only says what is left then. That a whole frame comes when there is room is **tested**.
- **A real socket or runtime.** The stream is in memory, with one owner.

## Authorization

What moq's [`moq-auth`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987/rs/moq-auth) decides, in [`moq_auth`](rattle/moq_auth): what a token, a key's scope and an auth server's grant allow, and when a lease is due or over. It stands on [`kixel_net`](rattle/kixel_net)'s prefixes, which the wire codecs use too.

A path below is its list of segments, so `foo` doesn't cover `foobar`, and `a\/b` is one segment. A set grants a path if one of its prefixes starts it. Each of these is a contract of the function that runs:

| | **Proven** by Rattle, about the MIR |
|---|---|
| 1 | `Prefix::matches` and `overlaps` compare by segments |
| 2 | `Prefixes::covers` is true exactly if all that the other set grants, this one does |
| 3 | `rooted` grants beneath the root what the set grants, and nothing outside the root |
| 4 | `rebase` grants a path exactly if the set grants the root and that path |
| 5 | Making a set, `insert` and `intersect` lose nothing and add nothing |
| 6 | What `Claims::authorize` grants at a path is exactly what the token grants beneath it, for each role |
| 7 | If `Scope::allows` a token, the scope grants all that the token does, in the same role, so [`Scope::authorize`](rattle/moq_auth/src/claims.rt) never gives more than the scope |
| Leases | The deadline is as long after now as the expiry is after the wall clock. Once it has come, `due` says so, even if a re-check is due too. A re-check or a failure doesn't move it. What ended a lease first stays, and no grant changes it then. A valid grant hasn't expired, and has an expiry if it asks for re-checks |
| Limits | A valid grant has at most 1,024 prefixes in each of its lists |
| The wire | A pattern reads as the prefix that it spells. `link` with a false `peer` is an error. An expiry in seconds is never late, and a not-before time never early |

Every function ends, and none panics or overflows.

[`decide.rt`](rattle/moq_auth/src/decide.rt) has all that Rust and [other languages](#other-languages) can call. It takes and gives texts, numbers and lists, and a refusal is a code and a message. Rows 6 and 7 are **proven** of its functions too, for a scope and claims whose prefixes may be malformed.

**Not proven:** that `authorize`, `rooted` and `allows` refuse only what they must, what an error says, which roots, tiers, details and metadata are valid, and what `Prefixes::overlaps` answers. These are only tested.

**It does the same as moq's own crate**, by [`just parity moq_auth`](parity/auth/src): on every text of up to 7 of the characters `a`, `.`, `/`, `\` and `*`, every root, prefix and path of up to 3 of `a`, `b`, `/` and `\`, every scope and token of up to 2 of `a`, `/` and `\`, all pairs of 191 small sets, the tree and corpus of moq's own tests, and 4 million random inputs of each of five kinds. [Some of them](rattle/moq_auth/mir/cases.txt) are recorded, where Rattle's interpreter and our Rust give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [a part](#which-cases-miri-runs), and finds no undefined behavior or leak.

What stays in Rust, and is trusted: signatures and the check of a token's times, serde, which refuses a field that it doesn't know, HTTP, wakers, and reading the clocks. [Read the monotonic clock first](rattle/AUTH_PORTING.md#2-the-boundary), or a pause makes a grant longer.

What differs from moq's code: a caller passes in the time and the jitter. The jitter is in thousandths, so a delay may be a nanosecond longer. An expiry past the clock's range is `OutOfRange` and not `None`, though a lease never ends by it either. `Scope::authorize` is new. A whole grant is written by Rust, so moq's error for one that is too long to write isn't here.

As in moq, `authorize` doesn't check the token's root. [A malformed one](rattle/AUTH_PORTING.md#prefix-confinement-and-delegation) is read literally at or beneath it.

## A relay that leaves

What [`moq-relay`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay) decides when it is stopped, when a new one takes its place, which other relays it dials, and when the token of such a link changes. Each part has one owner and gets the time as an argument. Rust carries out what it says: DNS, TLS, GOAWAYs on the wire, Unix sockets and file descriptors stay there.

| Crate | Decides | Ports |
|---|---|---|
| [`moq_drain`](rattle/moq_drain) | Who gets a GOAWAY, who is closed, and when a drain is over. The links to other relays may have a drain of their own, and one session can have to reconnect while the relay goes on | [`shutdown.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/shutdown.rs), and what `drain` in [`relay.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/relay.rs) and a lease in [`connection.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/connection.rs) do with it |
| [`moq_dial`](rattle/moq_dial) | Which relays are dialed, and when a dial starts, changes or stops, as the configuration, the API's list, handles and the local network ask | `DialSources` and `DialMap` in [`cluster.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/cluster.rs) |
| [`moq_handoff`](rattle/moq_handoff) | Which sockets the old relay sends, when it stops to accept, and what the new one adopts | [`handoff.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/handoff.rs) |
| [`moq_rotate`](rattle/moq_rotate) | When a link asks, dials, waits, and lets its old connection go | `run_remote_session` and `Redial` in [`cluster.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/cluster.rs) |

[`moq_relay`](rattle/moq_relay) is the program that runs them on scripts.

| | |
|---|---|
| **No panic or overflow, and every call ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **A drain has one deadline**, fixed when it starts, over any run of calls ([`one_deadline`](rattle/moq_drain/specs/Theorems.antt)). Each GOAWAY says how much of that is left, also to a session that is served later. From the deadline on, nobody gets in, and `next` names each session that is still open until none is left that wasn't closed. A link that is still being dialed ends as soon as the drain starts ([`Does`, `IsQuiet`](rattle/moq_drain/specs/Drain.antt)) | **Proven**, if Rust calls `next` at the deadline and closes what it names |
| **No session gets two GOAWAYs**, and one that was open when it stopped waiting for its own got exactly one ([`at_most_one`, `exactly_one`](rattle/moq_drain/specs/Theorems.antt)) | **Proven**, for any number of sessions |
| **A drain is over once the last session has left**, and stays so. Nobody gets in after that | **Proven** |
| **A session that has to reconnect** gets its one GOAWAY and a deadline of its own. A drain that starts meanwhile sends no other, closes it by the sooner of the two deadlines, and counts it as forced if one of them had to ([`Reconnects`, `is_forced`](rattle/moq_drain/specs/Drain.antt)) | **Proven**, if Rust also calls `next` when `wake` says so |
| **With two drains, each session is in exactly one.** The first never sends a link a GOAWAY, and admits nobody new on a public port once it has started. A dialed link is released early only when neither has an accepted session open. Over any run of calls on both, each keeps its own deadline and nobody gets two GOAWAYs ([`Drains`](rattle/moq_drain/src/drains.rt), [`one_of_both`, `own_deadline`](rattle/moq_drain/specs/Pair.antt)) | **Proven** |
| **Each relay that a source wants has one dial, and no other has any.** A relay never dials itself. If the source that the dial follows lets go, the first that is left takes over: the configuration, the API, a handle, the local network ([`Dials`](rattle/moq_dial/src/dials.rt), [theorems](rattle/moq_dial/specs/Theorems.antt)) | **Proven** |
| **A dial always has the newest target**, and only other rights replace it. One that gave up starts again once more than its token changed. Once the links' drain has started, no source changes the set | **Proven**, if Rust reports with `ended` that a dial gave up before it tells of the next change |
| **A stranger on the local network can't fill the set.** It has at most as many relays from there as the caller says, and finds them by SipHash, whose seeds Rust has to draw at random. Rust also has to limit how long a name and an address from there are. The other sources belong to the operator, so nothing limits them | **Proven**, but for how well SipHash spreads names |
| **The old relay accepts on all its sockets until the new one confirms**, which counts only after all were sent. That stays so if the new one stops halfway ([`Giver`](rattle/moq_handoff/src/giver.rt)) | **Proven** |
| **A new relay that hangs is given up** at a time that is fixed when it connects. Until then the old one neither drains for want of a successor nor gives its sockets to be closed, as the new one may have yet to receive some | **Proven**, if Rust calls `due` when `wake` says so |
| **The new relay can confirm only with all sockets**, and gives each on or back to be closed: to the listener that asked, or as not wanted ([`Taker`](rattle/moq_handoff/src/taker.rt)) | **Proven** |
| **A link's live connection goes only when a new one serves**, by a deadline of its own. Whatever else happens to its token or its dials, the live one stays, unless it ends by itself or the relay stops ([`Rotation`](rattle/moq_rotate/src/rotation.rt)) | **Proven** |
| **Only an answer to the newest token counts.** Each ask has a number, and an answer to an older one changes nothing, or the link would settle on a token that the peer refused | **Proven** |
| **No connection, socket or dial is lost.** A contract says where each goes, and the crates don't know that one can be dropped, so the compiler refuses code that does | **Proven**. Rust still has to close what it is given |
| **Two relays never leave a socket without an owner**, the old one goes only once the new one serves or nobody takes over, and the handoff ends if nobody is killed, stopped or slow | **Tested** by [`klaw`](generated/moq_relay/tests/handoff.rs), on every schedule of three sockets, up to three new relays in a row, up to two kills, a relay that is slow, and an old one that is left or stopped at any time. It has to find three bugs: both relays close the sockets, the new one confirms before it serves, and the old one exits while the new one is taking over |
| The Rust answers as Rattle's interpreter and as `moq-relay` | **Tested** on [recorded scripts](rattle/moq_relay/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity moq_relay` on 1,000 random scripts of each of six kinds, with `moq-relay`'s own sessions, simulator and Unix sockets |

**What no step can prevent:** if the old relay is killed before the new one has the sockets, the system closes them. The old relay also goes by what the new one said, even if that one has been killed since. `klaw` leaves both out.

**Not compared with `moq-relay`:** the time limit of a successor, which moq doesn't have, the deadline of a replaced connection that still carries something, and what a link does when its live connection ends by itself. Then the one that is being set up is the live one, and if that fails, the link has ended too. Rust has to say so with `lost`, and not with `failed`. Nor are a report that a dial gave up which comes after another has replaced it, and the limit on the local network, which moq doesn't have.

**It differs from `moq-relay`:**

- It gives up a successor that hangs, and drains then if its stand-in has left. In moq, [a successor that connects and never answers](https://github.com/moq-dev/moq/issues/13473) keeps the old relay from draining. `just parity moq_relay` shows both.
- A session whose handshake ends after the deadline is refused. moq serves it, and closes it at once.
- While it dials a connection with a new token, the live one isn't given that token too. moq does that and ignores the answer.
- If a link's live connection ends by itself, those that it replaced are given back with their deadlines. moq drops them.
- It dials at most as many relays from the local network as the caller says, and refuses the rest. moq has no limit.

**What stays in Rust:** mDNS, fetching the API's list, and bringing each relay's URL to one spelling, by which the set knows it.

## Reconnecting

What [`moq-net`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) decides about the connection to one peer: which address to dial, how long to wait, where a GOAWAY leads, when to leave a fallback for the better transport, and when to give up. The policy does no I/O. Rust tells it what happens, and `next` gives one thing to do at a time. Times and random numbers are arguments. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`moq_redial`](rattle/moq_redial) | How long each wait is, which redirect is allowed, and when peers send us around in a loop | [`redirect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect/redirect.rs), and `Backoff` in [`reconnect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) |
| [`moq_dialer`](rattle/moq_dialer) | All the rest, in one [`Policy`](rattle/moq_dialer/src/policy.rt) with one owner | `Core` in [`reconnect.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect.rs) |

[`moq_reconnect`](rattle/moq_reconnect) has [what safe Rust calls](rattle/moq_reconnect/src/export.rt), and runs scripts. The contract of `next` is [`Nexts`](rattle/moq_dialer/specs/Rules.antt), and [`Step`](rattle/moq_dialer/specs/Rules.antt) has a rule for each line:

| | |
|---|---|
| **No panic or overflow, and every call ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **One dial at a time.** A new dial, probe or question for credentials comes only while none is in flight, with a number that no other has. Each ends once, by its answer or an `Abandon`, or with the policy. The numbers are linear, so code that forgets one doesn't compile | **Proven** |
| **At most two sessions**, the live one and the one before it, a dial for the next one included, and Rust gets each back exactly once. The live one stays unless it closed, was told to go, has to make way, or its peer didn't answer the credential in time | **Proven** |
| **The old session serves for long enough.** It ends when it closes, when its time is up, when the live one is told to go too, or with the policy. A time that its peer gave never changes. If we left by ourselves, its time runs only while another session is established. It is asked to close early only once that one has all that its peer announced and the old one carries nothing | **Proven** |
| **Each wait before a walk** over the addresses is from a quarter of the delay to all of it, or what is left of the window for giving up. The delay grows up to its cap. Only a session that was established and healthy, and closed no loop, resets it. The window starts again then, and after the wait for a peer that restarts or a young session that the caller replaced | **Proven** |
| **No busy loop.** Each `Wait` ends later than now. At one instant, each action but a wait [takes from the work that is left](rattle/moq_dialer/specs/Work.antt), so only so many come unless Rust tells something new. This leaves out a first delay of 0, which turns the waits off, and the clock's last instant, after 584 years | **Proven** |
| **Nothing is left undone.** When the policy waits, no GOAWAY, close, answer or time that Rust told is left to act on, and the wait ends when the next one is due | **Proven** |
| **`Done` comes once**, with no session, dial or news left. It takes the policy with it, so nothing can be asked after it | **Proven** |
| **It gives up only for a reason:** the only session ended, the window has passed, there are no credentials, a redirect is refused, or no session was ever established and the caller didn't ask for retries | **Proven** |
| **It dials only an address that it was given**, or one that an allowed redirect named: no weaker scheme, and the limits on hosts, local addresses and pinned certificates. A redirect of the live session's peer that isn't allowed ends the policy | **Proven**, given what Rust says of each URL |
| **A loop is reported only if an endpoint really came twice** ([`loops_are_real`](rattle/moq_redial/specs/Theorems.antt)) | **Proven** |
| **It decides the same as moq's own policy, and knows the same after each call**: every time, delay, error and address | **Tested** by `just parity moq_reconnect`, which runs the port [beside moq's policy](parity/reconnect/moq-net/lockstep.rs) on 100,000 random scripts, in the 94 tests that `moq-net` has for this, and in `moq-tokio`'s search of moq's model with [`klaw`](https://github.com/kixel-ai/klaw), whose 3.5 million states cover each order of answers, GOAWAYs, closes and times of one address. A planted mistake that the proof lets pass, a young session that doesn't sit out a restart, fails two of each |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [recorded scripts](rattle/moq_reconnect/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**This holds only if Rust does its part:** it calls `next` until that says `Wait`, and again by that time and after all that it tells. When a probe got through, it does so before it goes on with the handshake, so that the session it leaves has given up its credentials. It answers each dial, probe and question by its number, says each GOAWAY, close and change of idleness, closes what it is told to close, and calls `end` if it stops early.

**The proof doesn't say** which of two allowed things comes first, or that a choice is the best one. So the comparison came first, and it found two mistakes: credentials that came too late for their dial left the policy waiting forever, and the error of such a dial had the number of a later one. Rules forbid both now.

**It differs from moq's policy:**

- Each dial, probe and question has a number, and an answer to an old one changes nothing. moq takes any answer for the dial in flight, and its caller has to drop the old one.
- It says when to stop each probe or question, and when to close each session. In moq they end as the policy drops them, and its caller has to know when a probe does.
- When a probe gets through, `next` says to leave the live session. moq's `probed` does that itself, before it returns.
- If a session closes just as its probe gets through, the close always goes first. In moq that depends on which of its two watchers wakes first.
- Spans are 64-bit nanoseconds, and the jitter draws an integer.

**What stays in Rust:** URLs, DNS, TLS, the dials, tokens and [their queue](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-net/src/reconnect/dials.rs), and the text of errors. `Machine` also has `state`, `told`, `set_clock` and `forget`. They are only for the comparison and the search, and nothing is proven of what they give.

## Fronts

What [`moq-net`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/front.rs) decides about one broadcast that several routes reach: which route serves it, which copy each of its tracks is read from, and what a reader gets next when a route changes, drains, refuses or closes. [The origin](#origins) has the table of routes, and Rust does all I/O. The front is told what happens, and each step gives a list of commands. It has one owner and no lock, and times are arguments. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`front_track`](rattle/front_track) | What one track is read from, whom it asks next, and when it ends | The tracks of [`front.rs`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/front.rs) |
| [`moq_front`](rattle/moq_front) | Which route is asked and which serves, the standby of each track on another route, and when nobody needs the front any more | The rest of it |

[`moq_origin`](rattle/moq_origin) has [what safe Rust calls](rattle/moq_origin/src/export.rt), and runs scripts. Each step of a front keeps [`Well`](rattle/moq_front/specs/State.antt), and that has [`Sound`](rattle/front_track/specs/Track.antt) for each track:

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **Something always comes next.** Until a front ends, a source serves, or a route is asked, or the table is to be read. If the table had no route, a claim that lost its session may still come back | **Proven** |
| **The best route serves or is asked** after each read of the table that names one | **Proven** |
| **No reader waits for nothing.** A track that somebody reads has a copy or asks for one, unless there is a reason to wait: nothing serves, another route is asked, the table is to be read or had no route, the source that serves is closing, or its route lost the track and the table hasn't been read since | **Proven** |
| **A track asks only the source that serves, or that of the other route that it moved to**, which the front still holds. While nothing serves, the one that did may still answer. It reads only their copies, or one that it had before | **Proven** |
| **A source that refused a track while it served isn't asked for it again** while the track goes on, and one whose route lost the track only once the table was read again. A track that has finished may ask the source that serves for its last groups, whatever that said before | **Proven**. That another route which refused is left alone is only **tested** |
| **A copy that has ended isn't read again.** Each step of a track reads only copies that it had, or the one that has just answered | **Proven** for each step of a track, and not for a front over many |
| **Each source, question and reader is settled once.** They are linear, so code that forgets one doesn't compile | **Proven** |
| **It decides the same as moq's front, and knows the same after each step**, but for the lines [below](#where-a-front-differs) | **Tested** by `just parity moq_origin`, which runs the port [beside moq's](parity/origin/moq-net/lockstep.rs) on 200,000 random scripts, and in the 2,433 tests that `moq-net` has for its model. Of 21 mistakes that we planted by hand, the proof refuses 5 and the comparison sees 15. The last one, which keeps an older error of a track, changes nothing that we found |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [recorded scripts](rattle/moq_origin/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**This holds only if its caller does its part:** it reads the table when told to, and says which route is the best and which are gone, for which there is [the origin](#origins). It says of each source when it closes, and answers each question. It does the commands in their order. It also says when a copy lags behind the one that `Watch` named, which moq judges in [`standby.rs`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/standby.rs).

**The proof doesn't say** which commands a step gives, or that a track should move. It has no groups either. Which source brings which group, and that a reader gets each one once, is for [the resume](#resuming-a-track).

**What a peer can make it cost.** Peers name tracks and announce routes, so [`Config`](rattle/moq_front/src/config.rt) bounds both:

| List | Bound |
|---|---|
| The tracks | `tracks`, **proven** |
| The other routes that are looked at | `alternates`, **proven** |
| The routes that are held for standbys | Those, and the ones that served since the last `alternates`. Not proven |
| The routes that a track left, or that refused it | Those that stood at the last `alternates`, and what it left since. Not proven |
| The routes whose source closed | Those that Rust hasn't called gone. Not proven |

An event of one track looks at each other route, and at the lists of that track for each. That takes 7,000 instructions with 8 other routes and 18,000 with 32. News of a route does it for every track, for 5,000 to 6,500 and 17,000 to 19,000 instructions each. These are from Valgrind, with tracks that have left all other routes.

### Where a front differs

- In three places, a track deals otherwise with a source that it has left or that has ended. `just parity` [changes these lines](parity/origin/patch.sh) in moq's front, so that all else can be compared.
- It numbers the sources itself, and never takes one that nobody waits for.
- It says when nobody waits for an answer any more, and what becomes of the readers and of those who asked for the broadcast when it ends. moq's caller finds out by asking.
- It bounds the tracks and the other routes, and moq's callers do.
- A track that somebody reads can't be forgotten. moq's callers never try.

## Origins

What [`moq-net`'s origin](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/origin.rs) decides: which route serves a path, which [front](#fronts) a request gets, and who hears of a change. Rust does all I/O, asks the routes, and says what came of it. Times are arguments, and nothing has a lock. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`origin_route`](rattle/origin_route) | Whom a route may serve, who may see it, how routes rank for a path, and which is the best | `origin.rs` |
| [`origin_index`](rattle/origin_index) | The routes of each prefix by their rank, their stream, how late their run is, and the relays that they lead through | `origin.rs` |
| [`origin_table`](rattle/origin_table) | Which routes there are, which one a path gets, and which streams a judge found silent | `origin.rs` |
| [`origin_fronts`](rattle/origin_fronts) | Which front a request gets, what each front reads of the table, and whether an answer still counts | `origin.rs` |
| [`origin_list`](rattle/origin_list) | What a listing shows, and what its reader has yet to hear | `announced.rs`, `follow.rs` and `origin.rs` |
| [`origin_judge`](rattle/origin_judge) | That the copy which is read lags, or that its stream is silent while another one goes on | `standby.rs`, `rival.rs` and `origin.rs` |

[`moq_origin`](rattle/moq_origin) has what [safe Rust calls](rattle/moq_origin/src/routes.rt), and runs scripts.

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`) | **Proven** |
| **The best route.** It stands, covers the path, may serve it, is one that the reader sees, and isn't among those that failed. No later run of its publisher and no closer way to its claim replaces it, and [none such comes before it](rattle/origin_route/specs/Rank.antt). There is none only if no route is left, or if the first one serves nobody there and hides the others. A judge's verdict puts another one in its place, but never leaves a path without | **Proven**, but for the verdict's choice of another, which is just what [the specification](rattle/origin_route/specs/Pick.antt) says |
| **The index changes no answer.** It has just the routes of the table. The walk through it gives what a look at every route that covers the path would | **Proven** |
| **A change stays at its prefix.** An announcement, an update, a withdrawal and a retraction file just the route that they should. The other routes there change at most in whether they may serve, and since when. Every front at or below the prefix is told, and any other would get the route that it had | **Proven** |
| **A request gets a front of the route that would serve it**, or hears why not: no route, a handler that stands back for what is published here, or no room | **Proven** |
| **A front hears just which of the routes that it left out are gone**, and the best of the others. `moq_front` relies on that | **Proven** |
| **Whether an answer still counts.** One for a front's best route comes too late if the route or the front has another stream by now, or the path has another stream or a later run. If the route has left, it still counts as long as nothing better has come. One for another route of the front, or for a judge's rival, comes too late if the route has left or has another stream, or whoever asked wants another one. A later run doesn't matter to these | **Proven** to be [what the specification says](rattle/origin_fronts/specs/Fronts.antt), and **tested** to be what moq does |
| **A listing's reader hears what the listing shows now.** It hears of a start only if it knew no stream by the name, of a restart only for another one, and of an end only of the one that it knew. Once nothing waits, it knows the stream that is shown. At each prefix, that is of the best route which the listing's scope and its reader admit | **Proven** |
| **It decides the same as moq's origin** | **Tested** by `just parity moq_origin`, on 200,000 random scripts, and beside moq's in the 2,433 tests that `moq-net` has for its model |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [more of the recorded scripts](rattle/moq_origin/mir/cases.txt) in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**Only tested:** when a listing is in sync. Which other routes a front hears of, and in what order. `follow`. When a copy lags, which streams a judge watches, that it takes turns at all, and when it calls one silent. When a route goes stale, and which verdicts are dropped.

**We planted mistakes**, to see what each check is worth:

| In | Mistakes | Seen by |
|---|---|---|
| The code alone | 48 | The proof refuses 39. The recorded answers see 8 of the others, which are about what is only tested: a listing that picks nothing or is in sync at once, a judge with no turns, no streams or a late deadline, a front that hears of no other route or doesn't ask for them once it has a source, and a relay forgotten too early. [A test](generated/moq_origin/tests/late.rs) sees the last, a listing that shows routes after the origin's end |
| The code and its specification alike | 24 | Lemmas about the specification refuse 2, one of which let an earlier run of a publisher serve. The proof of an update refuses a third only because it names a step that is gone. The recorded answers see 15, and the tests of late answers there the other 6, which nothing saw before |
| The Rust that `mir2rs` makes | 43 | The recorded answers see 39, more random scripts one, moq's own tests one, and the tests of late answers one. A judge that keeps probes which have left only costs memory, which its proof bounds |

**What a peer can make it cost.** Peers choose how many routes a path has. [The index](rattle/origin_index/src/index.rt) keeps those of each prefix in their order, as moq's table does, so a pick takes the first one that may serve. It looks at the others of its stream only if one of them is of a later run, or if that first route isn't the closest way to its claim. Instructions by Valgrind, for ours as Rattle compiles it, with this many claims at one prefix:

| | 1 | 100 | 1,000 |
|---|---|---|---|
| The best route for their own path | 1,706 | 1,922 | 2,391 |
| The same if all have one stream | 1,702 | 1,839 | 1,881 |
| moq's | 2,576 | 2,728 | 2,798 |
| A request for their own path | 3,821 | 4,076 | 4,568 |
| The same if all have one stream | 3,821 | 3,997 | 4,086 |
| A request for a path that they don't cover | 1,475 | 1,475 | 1,475 |
| Opening a listing | 7,396 | 9,303 | 17,795 |
| One more announcement, with no listing or front | 7,145 | 8,267 | 9,170 |
| The best route for a path below them, if all tie | 2,023 | 51,750 | 472,910 |
| moq's | 3,940 | 92,210 | 894,579 |
| moq's, if a listing has just that path as its root | 4,396 | 7,089 | 32,421 |
| A request for a path below them, if all tie | 5,975 | 58,451 | 488,179 |

So these still cost more with more routes, and each session has to limit its peer's:

- A path below claims that tie. A hash of the path says which of them is the first, so no one order holds for all paths. Those that rank lower cost nothing.
- Routes that rank first and that the reader doesn't see, and those of a stream with a later run.
- A request that finds nothing looks at every route which covers the path, to say why. moq does so too.
- An announcement or a withdrawal at a prefix that a relay has taken back goes over the hops of every route there.

A request picks once, twice if it names another stream than the best route's, and three times if a handler serves that. A change picks once for each listing that it reaches, and up to three times for each front.

| List | Bound |
|---|---|
| The fronts, and what finds them | `Bounds::fronts`, **proven** |
| What waits for a listing's reader | One change for each name that it knows or is shown, **proven** |
| What a lag has yet to see | 256 runs of frames, **proven** |
| What a judge keeps | Its probes, and the routes at its path, **proven** |
| The other routes that a front has heard of | As many as covered its path when that list last changed, **proven** |
| The relays that took a prefix back | As many as the routes there have hops, so none where no route is left, **proven** |
| The routes and their hops, the verdicts, the listings and the judges | The caller's. One limit for all would let a peer keep the others out, so each session has to limit its peer |

**Left out:** the rule by which a claim of moq-lite-07 replaces a route of moq-lite-06 while relays migrate, that version's holds and quarantine, mounts, interests, replay, and feeds of frame headers.

## Resuming a track

[`track_resume`](rattle/track_resume) says how a track's readers go on when its route changes, or when a session is lost and comes back. It ports [`model/resume`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/resume.rs) of `moq-net`. moq doesn't use it yet.

It holds no frames and knows no time. [`Resume`](rattle/track_resume/src/resume.rt) takes what happened, and gives [commands](rattle/track_resume/src/command.rt): ask this source for these groups, stop asking it, give these up, or drop a group that nobody brings any more. A [front](#fronts)'s `Splice` and `Reroute` are its `splice`, its `Park` is `park`, and its `Release` is `release`. The groups are in [`track_engine`](#tracks), which has one track for all sources, and `track_subscriber` reads them. [`resumes.rt`](rattle/moq_origin/src/resumes.rt) puts all three together.

A new route takes over at the newest group that has begun, the **boundary**. It is asked for all that readers still want. The routes before it are only asked for what is below that, until those groups are whole.

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`) | **Proven** |
| **No group twice.** A feed may begin a group only if nobody did and it is neither whole nor given up, and may go on with one only if somebody began it. By either it is the group's writer | **Proven** ([`begin`](rattle/track_resume/src/resume.rt)). That a reader isn't given one twice is proven of [its subscription](#tracks) too, also if a group was given up, and then comes from the next route |
| **Nothing from the boundary on comes from a route that was replaced**, however many there were | **Proven** (`Well.under`, and `allowed` of `begin`) |
| **A switch leaves no gap open.** Each group that readers want and that isn't settled is owed by the new route, which was asked for it now or before. After every step, some source owes each such group, unless there is no route and the front has yet to name the next one | **Proven** (`asked` of `splice`, and `Well.asked`) |
| **What is given up is reported**, in the same step, but for groups that the caller itself says are whole or won't come | **Proven** (`told`), for each step |
| **The track isn't over early.** It says so only once every group that readers want is settled, also while there is no route | **Proven** (`ends`), for each step |
| **No waiting reader is forgotten.** Each group that has begun is a linear [`Owed`](rattle/track_resume/src/command.rt), which only its last frame or a `Drop` settles. While it is there, a source writes it, or its rest is wanted and owed as above | **Proven** (`Well.awaited`, and by its type) |
| **It decides as moq**, but for [what differs](#where-the-resume-differs) | **Tested** by `just parity moq_origin`, on 200,000 random scripts of three sources and eight groups: which frames a reader has after each step, what is lost, what the route is asked for, and when the track is over |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [some of the recorded scripts](rattle/moq_origin/mir/cases.txt) in debug, release, AddressSanitizer, wasm32 and armv7, and on some of them in Miri |

moq checks the same with [`resume_model`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/resume_model.rs), on random switches of its own code. The proof holds for any number of routes and groups.

**Only tested:** that a route is asked twice for the rest of a group and no more, that a route which was replaced stays the writer until the new one has more, and that the track is over as soon as it can be. **Not run by any script:** `park`, `end`, `start` and `reopen`. Only the proof covers these.

**This holds only if its caller does its part:** it obeys the commands in their order, writes only what `begin` allows, says when a feed ended a group, a stream or itself, and gives each `Owed` back or drops its group. It decides by the clock what comes too late, as with `skip`.

**What a peer can make it cost.** Each step first trims to 4,096 runs what is settled, what only the routes so far didn't have, and what the route doesn't have. That these stay so few isn't proven. Too many settled runs give up the lowest gap and report it, where moq ends the reader. A step looks at all runs, at each feed, and at each group that has begun and isn't whole. The caller has to limit those groups, as by the engine's budget.

### Where the resume differs

The scripts leave these out. [Tests of our own](generated/moq_origin/tests/resumes.rs) have the first three and the end, and nothing tests the other two:

- **One source writes a group.** In moq, a reader goes on from whichever copy has more of it. Ours takes only the frames of one source, until the route has more.
- **A route that lacks a group ends nothing.** If a reader is in a group from a route that was replaced, moq cuts it off once the new one says that it doesn't have that group. Ours goes on while the old one brings it.
- **Whose fault a cut is.** Both ask a route twice for the rest of a group. moq also counts what a route before it cut, and a session that was lost, and then gives the group up. Ours counts only what this route cut, and else waits for another source that owes it, or for the next route.
- **A loss is reported at once.** If it is below the boundary, moq says so only by an error at the track's end. If a group that was given up still comes from a later route, moq gives it to the same reader, and ours only to those that ask for it then.
- **The end.** Ours is over once every group is whole or given up. moq also waits for the route to close its stream, and gives up what a replaced copy may still have once the reader's budget of time is spent. In ours, the caller says that by `skip`.
- **What a replaced route is asked for.** Ours may ask for a bit more: all below the boundary that it was asked for before.

## MSF catalogs

A broadcast lists its tracks in a catalog, as JSON. [`moq_msf`](rattle/moq_msf) ports what moq's [`moq-msf`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-msf/src/lib.rs) and [the reader in `moq-mux`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-mux/src/catalog/msf/consumer.rs) decide about it: which are valid, and which of their tracks a player can choose. It takes and gives plain values. moq doesn't use it yet.

| [Function](rattle/moq_msf/src) | **Proven** by Rattle, about the MIR |
|---|---|
| All of them | Each ends and none panics or overflows, on any values |
| `read` finds each track's init data, which may be in a list that tracks share | It accepts exactly the catalogs where no two entries have one identifier, each reference leads to an inline entry, a track that says its data twice says the same, and the data has at most 32 MiB in all. It gives each track that data |
| `write` moves init data into that list | `read` accepts it and gives each track the same data, if that has at most 32 MiB in all |
| `list` says what each track is | Of the tracks with one name at most one is listed, the last. It is listed exactly if its role, codec and packaging say so. The join interval is the longest group of the audio and video, if each says one above 0 |
| `Packaging` and `Role` | Each name has one meaning, and what is written reads as the same |
| `read_group` and `write_group` | A whole number of milliseconds up to 2^53 - 1 reads back as it was written. Any other duration is written as the next whole millisecond, or refused if that is too large |
| `fits` and `renditions_fit` | At most 1 MiB of JSON, and 256 tracks with a role, a whole MPEG-2 multiplex aside |

**Not proven, only tested:** which reason a refusal gives, which namespaces lead somewhere and where, which names are reserved, versions, durations and frame rates that are floats, where an audio track's numbers come from, and that `list` refuses only what it must.

**It does the same as moq's own crates**, by [`just parity moq_msf`](parity/msf/src): on 4 million random inputs of each of three kinds, and on 32 MiB of init data and a byte more. [Some of them](rattle/moq_msf/mir/cases.txt) are recorded, where Rattle's interpreter and our Rust give the same answers.

What stays in Rust, and is trusted: JSON, base64, how a `jitter` or `delay` is read, whether a codec's text is valid, and what an init segment says.

### Where moq's Rust and TypeScript differ

`moq_msf` does what the Rust does. `just msf-js` asks both about moq's fuzz seeds, its shared `catalog-names.json` and 200,000 random catalogs. We reported [what we found](https://github.com/moq-dev/moq/issues/13513), with an input for each:

| | Rust | TypeScript |
|---|---|---|
| Audio outside CMAF with no sample rate or channels, and no init data for a codec that is known | Refuses | Assumes 48 kHz and 2 channels |
| The same, with a malformed OpusHead or AudioSpecificConfig | Refuses | Assumes 48 kHz and 2 channels |
| CMAF without init data | Refuses | Leaves out the track |
| CMAF with init data that is no init segment, or one without the video's codec | Refuses | Lists the track |
| Video or audio with init data that isn't base64 | Refuses | Leaves out CMAF, and lists any other |
| Base64 without its padding | Refuses | Reads it |
| Video or audio with no codec | Refuses | Leaves out the track |
| A malformed video codec | Refuses | Lists the track |
| A count too large for its type | Refuses | Reads it |
| A count with a fraction, even `1.0` | Refuses | Reads `1.0`, and refuses others only in the size, sample rate or bitrate of a track that it lists |
| `null` for an optional member | Reads it as absent | Refuses |
| `mpeg2tsPcrPid` outside 1 to 8190 | Reads it | Refuses |
| `mpeg2tsMuxRate` or `generatedAt` over 2^53 - 1 | Reads it | Refuses |
| `bitrate`, `jitter` or `delay` over 2^53 - 1, in a track that is listed | Reads it | Refuses |
| Text with the codec `""` | Lists the track | Refuses |
| Video with the codec `""` and a size of 0 | Refuses | Leaves out the track |
| `maxGroupDuration` of all audio and video | The longest is the catalog's join interval, `sync.interval` | Ignored |
| Video or audio with the codec `""` | Lists the track | Leaves it out |
| Text in a packaging that has no container | Lists it, with an unknown container | Leaves it out |
| Role `""` with a codec of text | Lists it as text | Leaves it out |
| CMAF text with the `initData` `""` | Lists it | Leaves it out |
| Video with the `initData` `""` | An empty description | No description |
| `delay` 0 | 0 | Absent |
| `channelConfig` over 32 bits | No number, so from the init data | 4294967296 channels |
| CMAF audio with no sample rate or channels | From the init segment | Assumes 48 kHz and 2 channels |
| Writing over 32 MiB of init data | [Writes what it then refuses](https://github.com/moq-dev/moq/issues/13512) | Refuses |

A refusal is of the whole catalog.

## JSON tracks

A JSON track of moq starts each group with a value, and then sends merge patches ([RFC 7396](https://www.rfc-editor.org/rfc/rfc7396)) that bring its readers to each next value. [`moq_json_doc`](rattle/moq_json_doc) says which values there are, [`moq_json_patch`](rattle/moq_json_patch) finds and applies patches, and [`moq_json`](rattle/moq_json) is the encoder and the decoder of [`moq-json`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-json)'s `snapshot`. [`rattle-json`](json) is a Rust crate around them, for text and the types of `serde`. [Its streams and windows](#streams-and-windows) are ported too. moq doesn't use it yet.

```rust
let (mut writer, mut reader) = (Encoder::new(Default::default()), Decoder::new(max_block));
if let Some(frame) = writer.update(&value)? {
    if frame.is_snapshot() { reader.snapshot(frame.text())? } else { reader.delta(frame.text())? }
    frame.commit(); // One that is dropped instead counts as lost, so a snapshot follows.
}
```

| Claim | How we know |
|---|---|
| No call panics, overflows or runs forever, whatever a peer sends | **Proven** by Rattle, about the MIR of the three crates |
| **A reader has the writer's value** after each frame, from any snapshot on, whatever it had before and whichever groups it lost | [**Proven**](rattle/moq_json/lemmas/Converges.antt), of frames as [blocks](#a-value-is-one-block) |
| `merge(old, diff(old, new))` is `new`, unless `new` has a null that a patch can't say. Then the encoder sends `new` itself | **Proven**, [as defined here](rattle/moq_json_patch/specs/Patch.antt) after the RFC |
| A reader whose limit holds each of the writer's values takes each frame. No value of a reader exceeds its limit | **Proven** |
| A value is taken exactly if its keys ascend with none twice, its text is UTF-8, its floats are finite, and at most 127 arrays and objects are inside each other. So is what a patch makes | **Proven** |
| A group has at most 256 frames, and at most 32 MiB of text or the limit that a caller sets, given how long the caller says that each text is | **Proven** |
| **Text**: that a block and its JSON are the same value, and that `serde` writes a type as `serde_json` does | **Tested** only, by [these](json/tests/serde.rs) and all below |
| It does the same as `moq-json`: a snapshot, a patch or nothing, with the same value and as many bytes, and refusals for the same reason | **Tested** by [`just parity moq_json`](parity/json/src), on a million random scripts of values, edits, lost frames and broken texts, but for [the differences below](#what-differs-from-moq-json) |
| Its patches merge as in the `json-patch` crate | **Tested** on the 400,000 patches in those |

**The Rust is tested** on [759 recorded scripts](rattle/moq_json/moq.txt) with moq-json's answers, and on [inputs](rattle/moq_json/mir/cases.txt) that Rattle's interpreter runs, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes some of them.

**What `moq-json` promises of a value**, and we do too:

- **Integers** from -2^63 to 2^64 - 1 are exact. Any other becomes the nearest `f64`.
- **Floats** are exact. `1` and `1.0` are different values. `1e400` is refused, and `1e-400` is 0.0. NaN and the infinities are written as null.
- **A key** that an object repeats is refused at any depth, also if one of them is escaped.
- **Null** in an object, but not in an array, forces a snapshot once it is new, as a patch would delete the member. A patch of `null` makes the whole value null.
- **Order** of keys isn't kept, and equal values may have different texts.

### What differs from moq-json

- [A change between 0.0 and -0.0](https://github.com/moq-dev/moq/issues/13561) is sent.
- [A value whose type writes a key twice](https://github.com/moq-dev/moq/issues/13559) is refused by the writer, and not only by each reader.
- Our reader always has a limit, `max_block`, of the value as a block: at most 8 bytes for each of its text, and 8 more. `max_size` in `moq-json` is of the text. [A patch may have twice that](https://github.com/moq-dev/moq/issues/13560), as it can be larger than both values.
- `rattle-json` borrows what it reads, and an error doesn't name the field.

Rust and TypeScript already send different frames of some values, so one core for both can't agree with both. We do what the Rust does. `just json-js` compares them on 20,000 random scripts:

| | Rust | TypeScript |
|---|---|---|
| Integers beyond 2^53 | Exact in 64 bits | The nearest double |
| `1` and `1.0` | A change | The same |
| The text of 1.0, -0.0 and 10^20 | `1.0`, `-0.0` and `1e+20` | `1`, `0` and `100000000000000000000` |
| When a group is full | By Rust's text | By TypeScript's, so it can be a frame sooner or later |
| After a value that no group has room for | The group goes on | A new group, even if the value is the old one |

### A value is one block

A value is one slice of bytes: a header of 8 bytes, then text, a number, or what is inside, with the members of each object in the order of their keys. So equal values are equal bytes, a diff skips what is equal without looking inside, and neither side has a tree to allocate. Instructions, by `just rs-bench moq_json`, on the documents of moq-json's own benchmarks:

| | Send a change | Read it | Read it, with a limit in `moq-json` too | A new reader's snapshot |
|---|---|---|---|---|
| 1,024 integers, 1% new | 570K, **0.66x** of `moq-json`'s | 38K, 2.5x | 0.07x | 894K, 0.27x |
| 1,024 integers, all new | 1.1M, 0.40x | 1.0M, 0.57x | 0.43x | 894K, 0.27x |
| 1,000 objects, 1% new | 6.8M, **1.26x** | 583K, **10x** | 0.06x | 17.7M, 0.45x |
| 1,000 objects, all new | 11.7M, 0.62x | 4.7M, 0.80x | 0.30x | 17.7M, 0.45x |
| A vehicle's telemetry | 37K, 0.65x | 25K, 0.78x | 0.41x | 48K, 0.45x |
| 80 routes that stay, 4 counters new | 246K, 1.34x | 18K, 3.3x | 0.05x | 598K, 0.44x |

**What it costs**: our reader copies the whole value for each patch, where `moq-json` changes its tree in place. That is the 10x. But with a limit, `moq-json` writes the whole value again after each patch, to measure it. `moq-json`'s writer compares the text of the root's members, and never looks inside those that are the same. Ours makes a block of the whole value first, which is the 1.26x.

### Streams and windows

A stream is a log: one group, in which each frame is an entry. A window has the last entries of a log: each group starts with a header that says what the window is, and goes on with pushes at the end and pops from the front. [`moq_json_window`](rattle/moq_json_window) is `moq-json`'s `stream` and `window`, and `rattle-json` has them as [`stream`](json/src/stream.rs) and [`window`](json/src/window.rs).

| Claim | How we know |
|---|---|
| No call panics, overflows or runs forever, whatever a peer sends | **Proven** by Rattle, about the MIR of the crate |
| **A window's reader has the writer's entries**, each once, in order and at its index, and never more than the window. That is so after each frame that it takes, from whichever group it joins, whichever groups or ends of groups it loses, and in whatever order groups come. An entry that it lost is one that it was told to skip | [**Proven**](rattle/moq_json_window/lemmas/Converges.antt), of frames as [blocks](#a-value-is-one-block) |
| If each header has the whole window, the reader has exactly the window, with nothing skipped | **Proven** |
| A reader takes each frame that isn't older than what it has, if its limits hold it | **Proven** |
| **A stream's reader has each entry** of its group once, in order and at the number of its frame, and a frame that it refuses leaves a gap | [**Proven**](rattle/moq_json_window/lemmas/Collected.antt), in the same way |
| Indexes are at most 2^53 - 1. A reader takes no block and no window above the limits that its caller sets. A writer's group has at most 1,024 frames and 32 MiB of text, given how long the caller says that each text is, and its window at most 1 GiB as blocks | **Proven** |
| **Text**: that a frame's JSON reads back as that frame | **Tested** only, by all below |
| It does the same as `moq-json`: the same frames with as many bytes, the same window, and the same changes and refusals for a reader | **Tested** by [`just parity moq_json_window`](parity/json/src/window.rs), on a million random scripts of edits, lost frames, lost groups, and 4 million frames of strangers, but for [what differs](#what-differs-for-windows) |

The Rust is tested as above, on [649 recorded scripts](rattle/moq_json_window/moq.txt).

**What the theorem leaves out:** a path that changes a frame or loses one from the middle of a group, which a QUIC stream doesn't do but a hostile relay can, and a writer that starts its indexes anew under the same name. A reader isn't told that it is behind the writer.

#### What differs for windows

- After a frame that it refuses, our reader refuses the rest of that group, as each frame goes by those before it. The next header puts it right. What it had stays as it was.
- Our reader always has two limits, of a frame as a block and of the window's length. The length counts what was skipped, so a header can't claim 2^53 entries.
- Our writer refuses a push once the window has 1 GiB of blocks.
- A stream's reader numbers its entries.
- [A value whose type writes a key twice](https://github.com/moq-dev/moq/issues/13559) is refused by the writer here too.

Rust and TypeScript read some headers and pops differently, and we do what the Rust does. `just json-js` finds the same frames and changes for all values and indexes that both languages have, and these differences:

| | Rust | TypeScript |
|---|---|---|
| `"start":null` in a header | As if it weren't there | Refused |
| A header as an array, `[offset, start, records]` | Taken | Refused |
| An index or a count as `1.0` or `-0.0` | Refused | Taken |
| When a group is full | At 32 MiB of text | At about half of that, as it counts what a compressed copy may take |

Both ignore other members of a header, and refuse an op that has any.

Instructions, by `just rs-bench moq_json`, for entries of four fields:

| Entries in the window | A push and a pop to send | A header to send | A new reader's header | 500 pushes and pops to read, after a header |
|---|---|---|---|---|
| 1 | 6.0K, 0.68x of `moq-json`'s | 2.1K, 0.93x | 8.2K, 0.91x | 3.2M, 0.78x |
| 100 | 5.5K, 0.61x | 128K, **1.10x** | 423K, 0.83x | 3.6M, 0.79x |
| 10,000 | 5.5K, 0.61x | 13.5M, **1.10x** | 42.2M, 0.81x | 45.5M, 0.81x |

So a push or a pop costs the same however long the window is, and only a header costs what the window is long.

## Straight to WebAssembly

[`rattle/mir2wasm`](rattle/mir2wasm) is a spike: a compiler from MIR to WebAssembly, written in Rattle itself. It takes the text that `snek inspect mir` prints and writes a module, without `mir2rs`, `rustc` or LLVM. **Nothing ships it.**

| | How we know |
|---|---|
| It never panics and always ends, on any text at all | **Proven** by Rattle, about its MIR, for all but the `main` that reads and writes files |
| Whatever it writes is a valid module of WebAssembly 2.0: each number fits its type, each size and section is encoded right, every instruction has operands of its types, and every jump, call and variable exists | **Proven**, by [`wasm`](rattle/wasm), against [our own reading](rattle/wasm/specs/Module.antt) of the standard. V8 also takes every module that came of 2,000 damaged programs |
| The module computes what the MIR says, for the functions that `mir2wasm --covered EXPORT...` calls covered: all of `spike` and [`varint`](rattle/varint), and `comb::fade` | **Proven**, [as below](#what-the-modules-compute), from the parsed program on |
| So does it for what isn't covered: floats, and what calls such a function, so the rest of `comb` | **Tested.** `spike`, `comb` and `varint` give the same as Rattle's interpreter on all 2,716 answers, in wasmtime and in V8, and so do [two small programs](rattle/mir2wasm/tests/small.py) what we worked out by hand |
| It refuses what it can't translate | **Tested**, on [14 constructs](rattle/mir2wasm/tests/refuse.py), each by its name |
| `mirtext`, the engines, and that Rattle compiles the compiler as it proved it | Trusted |

### What the modules compute

[`IsRight`](rattle/mir2wasm/specs/Means.antt) says it of every program and every set of covered functions that call only each other. Say that each run of such a function, in **Rattle's own semantics of MIR**, ends within a number of steps, never has undefined behavior, meets a condition on its result and memory, and aborts only where that is allowed. Then its code, on the same arguments and bytes, meets the same condition. It may trap only where the MIR may abort, or if the stack has no room for that many calls. It says nothing of a function that doesn't end.

The compiler itself decides what is covered, and its answer is **proven** too. [One program](rattle/mir2wasm/proofs/Example.antt), which reads a struct's field and adds one, goes through the whole theorem to 42, so the theorem doesn't ask for what can't be.

**What it rests on**, each only tested:

- **The parser**, which reads the MIR, makes the generic types concrete and lays them out. The theorem assumes that its table has the sizes, offsets, tags and niches that Rattle's types have. Of these, only the rule that places a struct's fields is **proven**, by Rattle's own `place_in_order`.
- **[Our semantics of WebAssembly](rattle/wasm/specs/Run.antt)**, which agreed with wasmtime and V8 on random modules when we wrote it. [What compared them](https://github.com/kixel-ai/rattle2/blob/62ec7cdd/rattle/wasm/tests/random_modules.py) saw each of ten wrong definitions. Nothing runs that anymore, so no test sees a later mistake there.
- **[How a single thread runs](rattle/mir2wasm/specs/Runs.antt)** what Rattle's semantics gives. It isn't tied to Rattle's own proof that its contracts hold of such runs.

**The proof doesn't see a mistake in the parser**, such as `lt` read as `<=`, or an enum's fields over its tag. Only the comparison with Rattle's interpreter does.

`just mir2wasm-bench`, on a busy host, against `mir2rs`, `rustc` and LLVM for wasm32-wasip1, with one codegen unit, fat LTO and no `wasm-opt`:

| | `mir2wasm` | `opt-level = 3` | `opt-level = "z"` |
|---|---|---|---|
| Compiles `comb` | 0.6 ms | 368 ms | 367 ms |
| Compiles `varint` | 1.0 ms | 380 ms | 348 ms |
| Size of `comb` | 7,962 bytes | 34,508 | 34,743 |
| Size of `varint` | 15,074 bytes | 35,086 | 35,101 |
| `comb` filters 960 samples, in V8 | 1,072 ns | 768 ns | 870 ns |
| `varint` reads a number | 14.0 ns | 8.7 ns | 11.4 ns |
| `varint` writes a number, and hashes the bytes | 17.5 ns | 8.7 ns | 10.8 ns |

- The Rust also has the part of `std` that reports a panic, and checks arithmetic for overflow, as there is no whole proof for 32 bits. Its times include Cargo.
- A function of `mir2wasm`'s gives a struct or an enum as several results, which WebAssembly 1.0 doesn't have. JavaScript gets an array of them.
- `mir2wasm` keeps Rattle's 64-bit `usize`, and only the address of a load or a store has 32 bits. So the MIR has the meaning that was proven, but every pointer takes 8 bytes, and JavaScript passes a `BigInt`.
- `mir2rs` refuses `spike` for wasm32, so it has only `mir2wasm`'s 1,203 bytes, in 1.1 ms.

These three recipes need Node on the `PATH`, which the dev shell doesn't have. `just mir2wasm` proves it, compiles the three programs again and compares them. `just ci` does none of that, so a change to a program's MIR needs it by hand.

**Is it viable for all of moq?** It could be, but not yet, and it isn't worth it now:

- **Coverage.** Of the plain functions of nine larger crates, at most 120 each, its first version compiled 110 of 842, and it has learned no construct since. Most of the rest stop at closures and other types that `impl` names. After that come `u128`, shifts, `truncating_cast` and saturating arithmetic. Atomics, function pointers and enums with more than one variant in a niche are also missing. None of it needs another design, but [each](https://github.com/kixel-ai/rattle2/issues/217) needs its part of the theorem.
- **Speed.** It is 1.4 to 2 times slower than LLVM's best, as it optimizes nothing. It doesn't inline either, since that would be a second translation to prove.
- **Trust.** The theorem takes `rustc` and LLVM out of what has to be trusted, and puts in our parser and semantics. They are smaller, but only our tests cover them.
- **Cost.** The specs and proofs are 11,400 lines for 3,900 of code. Loops took about 60 of them, arrays 300, the placement of fields 350, and structs, enums and stores 4,500. Checking them all takes 18 s of CPU time.

So the question of whether a compiler in Rattle can be proven right is answered: it can, also for memory and layouts. We'd go on only once something needs WebAssembly without LLVM in what it trusts, and then with the parser first, as the theorem rests on it.

## Straight to TypeScript

**We had this and deleted it**, for [WebAssembly GC](#straight-to-webassembly-gc). [`mir2js`](https://github.com/kixel-ai/rattle2/tree/264951c51/mir2js) translated a crate's MIR to strict TypeScript, with no WebAssembly, and all of [MoQ's cores](#moqs-cores-in-typescript). Its output was only tested, against Rattle's interpreter and `mir2rs`, and nothing shipped it.

**Why it went:** it was good for small code and bad for MoQ's cores.

- **Small code was small, and fast enough.** `varint` and `comb` took 37% and 18% of the bytes of `mir2rs`'s WebAssembly. Reading a varint was no slower than handwritten JavaScript, though three times slower than WebAssembly.
- **Large crates were neither.** `moq_wire` and `moq_auth` were twice as large as from `mir2wasmgc` or more, and took 17 times as long or more, [as measured](#sizes-and-times). `moq_route` was [14.7 MB of TypeScript](https://github.com/kixel-ai/rattle2/issues/390) before a bundler had it.
- **Loops over samples were far off:** `comb` took 5 times as long as WebAssembly in V8, and [a filterbank of AAC](#on-the-web) 240 times.
- **Its boundary had holes.** An export trusted what it got: [a slice could overlap a `&mut`, and a `&str` could be no UTF-8](https://github.com/kixel-ai/rattle2/issues/370). The proof takes both for granted. The [WasmGC binding](#straight-to-webassembly-gc) checks both.

**What it taught us**, for whoever writes a backend for memory with types:

- **MIR's pointers have no type.** [What finds one](rattle-typed) was made for `mir2js`, and `mir2wasmgc` uses it.
- **A block has slots of one type**, so a map's node needs one for its keys and one for its values. [Twelve functions of MIR](rattle-typed/src/instead.mir) stand in for Rattle's own, and only tests say that they keep the contracts of those.
- **64-bit integers were the cost.** JavaScript has no fast one, so each operator looked at both sides, unless the MIR said that the number stays below 2^53. Those ranges made `comb` 3.5 times as fast and reading a varint twice, and left hashing at 280 ns in place of 12.
- **Functions that give several values** did so in a new array, which is most of what a map's call took.
- **One runtime for all packages** let a `Vec` go from one into another as it was, and five crates on one page took 6% less by it.

### MoQ's cores in TypeScript

Whole packages, minified and gzipped, with their runtime, [as measured then](https://github.com/kixel-ai/rattle2/commit/c16d2c8a99f5f8f8eaea7fcb184a0598331bfb50):

| | Exports | Bytes | without its maps |
|---|---|---|---|
| `slab` | 37 | 29,793 | |
| `moq_mux_core` | 74 | 54,856 | 41,367 |
| `moq_auth` | 47 | 107,807 | 98,666 |
| `moq_track` | 82 | 239,837 | 187,400 |
| `qmux` | 54 | 275,137 | 191,162 |
| `moq_wire` | 44 | 602,271 | 538,507 |
| `moq_route` | 60 | 782,692 | 367,283 |

Rattle's own `BTreeMap` was 3 to 18 times slower there than the B-tree that rust2 has for TypeScript, and `moq_route` had 74 copies of it, one for each layout of a key and a value.

## Straight to WebAssembly GC

[`snek js`](snek/src/js.rs) compiles one or more proven crates into one package. [`mir2wasmgc`](mir2wasmgc/src/lib.rs) joins their MIR and interfaces before inferring pointer types. That gives the app a single standard library, one linear memory and one GC heap. A `Vec<String>` returned by one crate can move into another without copying its contents. Separate instances reject each other's handles.

```sh
just fetch moq_auth moq_route
just js moq_auth moq_route --out .tmp/web
```

Deploy or roll back the whole directory so `index.wasm`, `index.json`, `index.mjs`, `index.d.ts` and `index.d.mts` come from one trusted build. Import `instantiate` from [`index.mjs`](mir2wasmgc/web.mjs) and pass it the bytes of `index.wasm` and the **text** of `index.json`. TypeScript's NodeNext resolver uses `index.d.mts` for that import. The JSON describes each export by full MIR path, its parameters and result by type number, and the fields and variants of each type. The moved `slab_store` functions retain their historical `slab::store` facade paths. The raw Wasm exports include unchecked constructors for its own use.

- `call(path, ...args)` takes numbers, bigints for 64 and 128 bits, booleans, `null` for unit, and handles. `make(type, tag, ...fields)` takes fields in declaration order, with an empty tag for a struct. `split(handle)` consumes a value and gives its tag and fields. Only the crate can construct a type with private fields or an invariant.
- An argument by value consumes the handle. `duplicate` makes another only for a `Copy` type. Conflicting uses of an object or byte range in one call throw before entering the crate. Using the owner again in a way that ends a loan invalidates the borrowed result. A trap retires the instance.
- `region(offset, length)` gives a byte range in host memory. Get its `.bytes` again after growing that memory. Pass the region to lend bytes or text. The binding checks UTF-8 for text. Static data and returned slices stay on the GC heap. `copyIn(type, items)` and `copyOut(handle)` convert lists, including UTF-8 bytes for strings. `copyInto(handle, bytes)` writes a returned mutable byte slice.

The [shared generator](snek-ffi/src/typescript.rs) writes the declarations and the dispatch table in `index.json` from the same tree. Calls such as `api.moq_auth.Claims.validate` share a namespace with helpers such as `Claims.make` and `Claims.split`. Generic types, tuples and lists live under `api.types`. Use the declarations of the selected package for their names, since two layouts can have the same source name. The [compiled consumer](mir2wasmgc/tests/consumer.mts) shows how to construct a list of owned strings, split a tagged result and dispose of a handle. `String.make` encodes text to UTF-8 and `String.split` decodes it. Both copy.

`reserve(length)` gives a persistent region. `copy(bytes)` gives a temporary one that expires at `end()`. Discard any views of temporary bytes before calling `end()`. Accessing the expired region throws, but an earlier `Uint8Array` view can still write to reused storage.

**Why it won:** beside `mir2js`, MoQ's two cores take half of the bytes or less and a tenth of the time or less, also in Bun, whose JavaScriptCore is Safari's. [Through streams and WebCodecs](#through-streams-and-webcodecs) in Chromium it receives frames as fast as `mir2js` to within 3%, and is faster on every other loop, if no payload is copied only to lend it. What `mir2js` was ahead at is a call that does next to nothing: reading one varint out of a `Uint8Array` costs 75 to 112 ns, and took 41 to 51 in TypeScript, as the bytes are copied first.

| | How we know |
|---|---|
| The MIR does what its contracts say | **Proven** by Rattle |
| Each [package](mir2wasmgc/src/package.rs) gives the interpreter's recorded answers after `wasm-opt -O3` (Binaryen 133, pinned by `flake.lock`) | **Tested** in Node, Bun and headless Chromium, [separately and together](mir2wasmgc/tests/web.rs). `moq_wire`, `moq_auth`, `moq_route`, `moq_mux_core`, `slab`, `moq_track` and `qmux` have single calls and scripts. `moq_json` and `moq_msf` additionally pair caller fixtures and replay 96 and 140 application-case exports in the web harness |
| The [binding](mir2wasmgc/web.mjs) checks borrows, moves, and UTF-8 | **Tested** in the same engines, including [refusals and cross-crate calls](mir2wasmgc/tests/web.mjs). Rattle's proof ends at MIR. The translator, glue, optimizer and engines are only tested |
| Hybrid and pure modules with and without redundant destructors agree with the interpreter | **Tested** on the [recordings](mir2wasmgc/tests/crates.rs) of `varint`, `comb`, `collections`, `moq_auth`, `moq_wire` and `moq_mux_core`. Random [operator and memory tests](mir2wasmgc/tests/programs.rs) compare with `mir2rs` |
| It refuses what it can't translate | **Tested**, [each construct by its name](mir2wasmgc/tests/refuse.rs) |
| `mirtext` and the engine | Trusted |

- **`moq_mux_core` showed a mistake** that the other crates didn't: a struct whose one field is an enum without fields always got the first variant. It is fixed, and [a test](mir2wasmgc/tests/run/memory.mir) has it. Signed 128-bit arithmetic now covers all four time and edit exports.
- **Two memories:** all that a program allocates is the garbage collector's, so there is no allocator to ship and nothing to free by hand. Only a slice of numbers that a host lends for a call is in a linear memory, where [`Lender`](mir2wasmgc/glue.mjs) copies it, or where a host has reserved room and wrote it in place. A `pure` module takes an array of the garbage collector's there, and has no linear memory.
- **A slice is on one of the two.** A function that has one from the host and one of its own in the same place, as `moq_wire` does with `ietf`'s, gets a copy of the host's, and copies a `&mut` one back.
- **Lengths:** Rattle proves an index less than a length of 64 bits, and WebAssembly's arrays count in 32. So a longer allocation than 2^31 - 1 fails, as Rattle lets one, and a longer slice from a host traps.
- **A NaN loses the bits that say which it is,** once a program looks at them.
- **It refuses** `HashMap`, whose table has two types in one block, `Wait` and `Wake`, addresses as numbers, comparisons and fills of anything but bytes, `dyn`, pointers to functions, thread locals, some operations on `i128` and `u128`, a float's remainder, `mul_add`, and vectors of any size but 16 to 64 bytes.

### Sizes and times

`just js moq_wire moq_auth moq_route moq_mux_core slab moq_track qmux moq_json moq_msf` builds the [nine-crate test](mir2wasmgc/tests/web.rs) with all exports. The Wasm is 3,278,111 bytes, or 1,311,410 bytes with `gzip -9n`. With `index.json` and `index.mjs`, the three runtime files total 1,347,876 bytes compressed separately. The two identical declaration files add 30,053 bytes each. The table uses the same compression for the Wasm of each crate built separately.

| crate | gzipped Wasm bytes |
|---|---:|
| `moq_wire` | 280,564 |
| `moq_auth` | 54,854 |
| `moq_route` | 631,432 |
| `moq_mux_core` | 31,704 |
| `slab` | 16,736 |
| `moq_track` | 159,869 |
| `qmux` | 166,687 |
| `moq_json` | 15,788 |
| `moq_msf` | 33,041 |

`just gc-bench` checks the recorded cases against Rattle's interpreter before timing every fifth case of each function. Its table uses the fastest of seven samples for each operation. The paired table below reports the median and range of seven samples from the latest x86-64 Linux run. Each cell in the first table sums the function times in milliseconds for one run on ARM64 Linux with Binaryen 133. The order is Node (V8), Bun (JavaScriptCore), Chromium (V8).

| crate | WasmGC V1 `-O3` | `snek rs` wasm32 `-O3` | Ready to replace `moq/js`? |
|---|---:|---:|---|
| `moq_wire` | 3.800 / 3.892 / 3.482 | 0.914 / 0.841 / 0.805 | No. Its codec entry points cover 55 message kinds, while caller-facing read/write vectors cover four Lite kinds. Endpoint-only and wide-number exclusions are recorded. |
| `moq_auth` | 1.327 / 1.470 / 1.168 | 0.694 / 0.638 / 0.628 | No. Grant validation checks expiry, JS checks list limits earlier and accepts legacy patterns. Flat grants cannot express bitrate caps or hidden exclusions. JS also owns the wire schemas and signing. |
| `moq_route` | 80.129 / 80.854 / 68.258 | 11.123 / 10.605 / 10.579 | No. Prefix sets cover changed paths and grants. JS has no equivalent of the whole relay router. |
| `moq_mux_core` | 0.062 / 0.070 / 0.055 | 0.027 / 0.027 / 0.025 | No. Timestamp range, rounding and fragment refusals differ. JS lacks the Annex B and AV1 unit parsers. |
| `slab` | 0.177 / 0.172 / 0.165 | 0.067 / 0.069 / 0.064 | No. There is no comparable public slab operation in `moq/js`; its web exports are covered by the web package tests. |
| `moq_track` | 156.021 / 89.911 / 111.003 | 9.832 / 9.530 / 9.944 | No. Subscription and datagram scripts agree. Late-group delivery differs, and the other five scripts depend on Rust cache and routing rules. |
| `qmux` | 2.371 / 2.818 / 2.005 | 0.622 / 0.851 / 0.588 | No. Varints agree. JS has no matching sans-I/O endpoint oracle. |
| `moq_json` | 0.041 / 0.042 / 0.036 | 0.011 / 0.012 / 0.010 | No. The core uses document blocks. Passing a returned object iterator to `next_member` fails, so the adapter copies the remaining members. |
| `moq_msf` | 0.094 / 0.105 / 0.083 | 0.044 / 0.043 / 0.041 | No. Init resolution and track selection have typed inputs. JS also parses catalog JSON, handles extensions and inspects codec initialization data. |

The [paired harness](parity/js/compare.ts) runs the same bundle in Node, Bun and headless Chromium. `just ffi-js` uses the [auth](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987/js), [network](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e/js) and [application](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/js) pins. Rattle proves the MIR contracts only. These comparisons and measurements test the web backend, runtime, adapters and engines.

- **Auth and mux** cover 6,821 vectors. All 394 combined scope checks agree, including 367 refusals. Another 179 checks compare expiry, not-before and cadence rounding to the JS adapter’s integer arithmetic. Of 74 upstream grants, the JS schema refuses 50, 19 convert through the wrapper and five need richer access fields. Lease scheduling has no JS counterpart.
- **Wire** compares four Lite kinds through `read` and `write`. Of 21,852 reads, 132 exceed JS widths. It compares 427 writes and excludes 133 more for width. [Codec entry points](parity/js/wire.ts) cover 55 Lite and IETF kinds and 15 announcement streams. Of 404 codec cases, 382 are comparable, including 23 decode-only cases and 12 projected encodings. Another 20 are Rust-only and two exceed JS precision. QMux checks 515 integers.
- **Route and track** match the Rust model on 19,097,102 trace bytes across 1,292 scripts. On seven recorded route changes JS prefix operations agree on five results and two refusals. The JS track runner agrees on all 96 subscription and 96 datagram scripts after omitting the Rust cache byte count. Of 96 late scripts in receive mode, 79 match exactly, 12 differ on frames drained from dropped groups and five have [specific differences](parity/js/cores.ts) in delivery, termination or write results. The runner exposes completion and expiry through the [same test hooks](parity/js/track-hooks.ts) as `just track-js`.
- **JSON** compares frame choices, payload values and decoded results on the JS-number half of the generated scripts. It runs 500 snapshot scripts through the first oversized snapshot (139 reach one, after which JS resynchronizes differently), 461 window scripts and 39 stream scripts. The textual parser probes and wider Rust numbers remain in `just json-js`.
- **MSF** compares 448 init reads and writes, 19 typed refusals and 73 track lists. It projects the init fields from the application catalogs and recorded init cases. The list comparison uses unambiguous names and common containers without codec-specific setup or fractional sizes. `just msf-js` reports full-catalog differences. The web harness separately checks 96 JSON and 140 MSF script hashes against the interpreter.

The following x86-64 Linux run reports the median [minimum–maximum] of seven alternating samples in microseconds per operation or whole script. Only matching inputs are timed. Times include conversion through the binding, including copies, and JS task scheduling for track scripts. The Lite and IETF codec rows skip materializing message values in JS on the Wasm side. JSON includes block conversion and copying member bytes. MSF compares structured init operations with JS catalog decoding or encoding, including serialization.

| Operation or script, µs | WasmGC package, Node / Bun / Chromium | `moq/js`, Node / Bun / Chromium |
|---|---:|---:|
| Auth root validation | 4.66 [4.55–6.93] / 2.00 [1.78–2.72] / 6.13 [4.77–9.38] | 0.38 [0.37–0.71] / 0.33 [0.31–0.62] / 1.07 [0.80–3.16] |
| Auth grant conversion and validation | 191.1 [161.5–365.3] / 260.7 [153.8–320.2] / 140.1 [118.2–379.1] | 6.05 [4.65–10.2] / 6.96 [4.44–8.64] / 5.07 [4.83–6.92] |
| Auth scope authorization | 93.2 [86.2–141.5] / 186.3 [182.1–202.6] / 146.3 [136.1–237.8] | 10.1 [9.34–11.9] / 33.3 [28.6–35.4] / 13.3 [12.9–45.1] |
| Mux timestamp conversion | 2.66 [2.04–3.04] / 2.77 [2.33–3.81] / 2.23 [1.99–2.43] | 0.040 [0.036–0.044] / 0.061 [0.058–0.062] / 0.053 [0.047–0.060] |
| Mux fragment decoding | 11.6 [8.12–15.5] / 13.0 [10.5–25.4] / 11.7 [10.2–21.7] | 2.03 [1.85–2.67] / 5.16 [4.80–7.60] / 3.09 [2.82–4.08] |
| Lite07 datagram encoding | 121.5 [97.7–776.9] / 470.2 [238.7–509.2] / 156.5 [123.5–407.7] | 1.00 [0.79–1.05] / 5.13 [2.36–6.64] / 4.11 [2.86–22.8] |
| Lite codec round trip | 10.5 [8.37–12.4] / 13.8 [11.2–15.0] / 12.3 [7.18–12.9] | 19.0 [15.4–47.6] / 52.2 [41.3–58.8] / 53.3 [40.2–127.1] |
| IETF codec round trip | 9.45 [7.71–10.8] / 13.7 [11.1–16.4] / 12.2 [11.1–23.2] | 12.4 [9.81–17.6] / 39.6 [27.2–110.3] / 51.7 [41.4–54.3] |
| QMux varint construction and access | 1.45 [1.38–1.56] / 3.43 [2.92–17.8] / 2.44 [2.06–7.84] | 0.011 [0.009–0.013] / 0.040 [0.039–0.14] / 0.014 [0.013–0.15] |
| Affected paths per route change | 45.6 [31.1–61.3] / 214.9 [68.0–407.8] / 112.9 [59.3–234.6] | 7.92 [7.52–9.90] / 43.3 [35.7–234.7] / 17.1 [9.94–22.3] |
| Track subscription script | 87.9 [74.1–170.5] / 141.3 [126.8–287.7] / 176.0 [130.0–271.9] | 240.0 [167.7–743.7] / 485.1 [340.3–639.5] / 510.3 [274.5–1,391.4] |
| Track datagram script | 175.2 [168.1–210.7] / 431.0 [404.1–553.1] / 368.9 [283.9–428.2] | 162.6 [150.3–177.2] / 264.6 [175.9–401.9] / 520.8 [369.6–998.1] |
| Track late-group script | 274.1 [254.5–297.3] / 587.1 [556.6–711.4] / 479.7 [347.5–1,108.9] | 1,471.4 [1,254.3–1,634.2] / 2,405.4 [1,695.7–3,684.4] / 4,108.5 [2,625.5–4,405.8] |
| JSON snapshot script | 460.3 [398.9–719.4] / 1,012.2 [841.1–1,150.4] / 640.2 [464.8–848.6] | 23.5 [21.3–30.1] / 45.6 [41.8–104.1] / 30.7 [24.8–55.8] |
| JSON window script | 594.2 [452.3–747.3] / 988.2 [852.3–1,307.7] / 890.2 [489.0–1,720.3] | 27.0 [20.8–53.7] / 37.9 [33.2–92.1] / 47.5 [29.1–68.0] |
| JSON stream script | 99.1 [77.3–199.0] / 113.5 [97.5–121.8] / 91.4 [84.2–266.5] | 3.50 [2.42–3.90] / 4.79 [3.53–9.08] / 7.18 [5.13–8.65] |
| MSF init resolution | 28.3 [24.4–61.3] / 71.1 [64.5–97.5] / 62.1 [42.3–104.7] | 5.22 [4.61–9.80] / 15.4 [11.1–25.1] / 10.6 [9.26–16.5] |
| MSF init deduplication | 8.86 [8.47–12.4] / 29.0 [20.1–58.2] / 13.3 [10.3–22.7] | 3.23 [3.11–3.41] / 7.42 [5.82–30.8] / 7.42 [6.62–13.8] |
| MSF track selection | 39.8 [32.0–58.3] / 72.2 [66.5–81.2] / 70.3 [59.6–140.5] | 0.37 [0.30–0.54] / 0.58 [0.50–0.76] / 2.12 [0.42–3.18] |

At `gc V1 -O3`, the recorded `moq_wire` exports take 251,013 gzipped bytes and all exports take 278,342, each including 415 bytes of benchmark glue. The following package sizes count the Wasm alone and the sum of the three separately compressed runtime files, including Wasm, before application bundling.

| `moq_wire` package | gzipped Wasm bytes | gzipped runtime bytes |
|---|---:|---:|
| Read | 53,311 | 62,727 |
| Read and write | 71,464 | 81,055 |
| Seven kinds, read | 32,085 | 41,501 |
| Seven kinds, read and write | 43,876 | 53,467 |

The benchmark restricts message dispatch to Setup, Announce, Subscribe, Group, Datagram, Tracks and Goaway. It exercises all seven kinds and checks that Probe traps. Production exports are unchanged. Even the restricted read/write Wasm exceeds 40 kB, so [#173](https://github.com/kixel-ai/rattle2/issues/173) stays open for [measurement after subtype-enum lowering](quest/m14/wasmgc-subtype-enums.md) before deciding whether to split the entry points.

`just gc-bench` compares it with `mir2rs` and with the handwritten varints of [`moq/js`](https://github.com/moq-dev/moq/tree/main/js/net), and stops if any two answers differ. The tables here are what led to the pick, on an ARM server that others share. [This commit](https://github.com/kixel-ai/rattle2/commit/7fa5952876265cce643dd431fda313fd9f997c3e) measured them, and [this one](https://github.com/kixel-ai/rattle2/commit/86f5a355c811945b57133aef05fe9436be759d47) `moq_auth` and `moq_wire` again, while `mir2js` was still there to compare with. The gzipped bytes are with the JavaScript to load each, of the exports that all kinds have. Those of `mir2rs` have no JavaScript for its objects yet, and those need a `free`.

| | `mir2js` | `mir2rs`, `-Oz` / `-O3` | V0 | V1 | V0, `-Oz` / `-O3` | V1, `-Oz` / `-O3` | pure V1, `-O3` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `varint` | 5,208 | 13,691 / 13,553 | 2,091 | 2,091 | 1,416 / 1,357 | 1,416 / 1,357 | 1,437 |
| `comb` | 2,641 | 14,009 / 13,646 | 1,768 | 1,768 | 1,597 / 1,600 | 1,597 / 1,600 | 1,659 |
| `moq_auth` | 106,740 | 45,710 / 55,762 | 92,802 | 87,717 | 58,437 / 54,531 | 55,364 / 51,658 | 48,715 |
| `moq_wire` | 539,912 | 156,986 / 222,760 | 420,103 | 399,243 | 267,695 / 260,601 | 257,296 / 251,013 | 240,959 |
| `moq_wire`, all exports | 601,687 | | 443,478 | 421,908 | 292,542 / 285,324 | 281,528 / 274,813 | 263,411 |

V0 is as translated. V1 leaves out each destructor that only frees memory, a rule that no proof covers. V2 is either after `wasm-opt`.

| Node / Bun / Chromium | `mir2js` | `mir2rs`, `-O3` | V0 | V1, `-O3` | pure V1, `-O3` |
|---|---:|---:|---:|---:|---:|
| `moq_auth`, its cases, ms | 26 / 37 / 21 | 0.7 / 0.6 / 0.6 | 2.0 / 1.8 / 1.7 | 1.4 / 1.4 / 1.2 | 1.8 / 2.5 / 1.4 |
| `moq_wire`, its cases, ms | 94 / 129 / 81 | 0.9 / 0.9 / 0.8 | 5.9 / 5.9 / 5.0 | 4.0 / 3.9 / 3.5 | 4.5 / 5.6 / 4.0 |
| `comb`, 960 samples, µs | 9.1 / 10.7 / 9.0 | 2.2 / 2.6 / 2.2 | 2.1 / 2.9 / 2.1 | 2.1 / 2.7 / 2.1 | 2.2 / 2.9 / 2.1 |
| `varint::value`, bytes in place, ns | 51 / 51 / 41 | 25 / 64 / 29 | 26 / 65 / 30 | 25 / 64 / 29 | 41 / 85 / 30 |
| and from a `Uint8Array`, ns | 50 / 50 / 41 | 80 / 79 / 76 | 82 / 113 / 78 | 79 / 112 / 75 | 282 / 882 / 111 |
| `BTreeMap<u64, u64>`, ns for a key | 1,376 / 2,126 / 1,383 | | 108 / 106 / 110 | 83 / 72 / 78 | 83 / 71 / 78 |

Bytes from a `Uint8Array` into a module, in ns:

| Node / Bun / Chromium | 10 B | 200 B | 3.8 kB | 64 kB |
|---|---:|---:|---:|---:|
| Hybrid, one `set` | 56 / 45 / 44 | 61 / 51 / 52 | 94 / 84 / 88 | 752 / 705 / 717 |
| Pure, through a linear memory | 70 / 58 / 58 | 192 / 208 / 164 | 2,434 / 2,579 / 2,106 | 41,645 / 45,832 / 35,122 |
| Pure, a call for each byte | 226 / 811 / 84 | 4,759 / 15,994 / 1,892 | 89,891 / 285,912 / 35,122 | 1.5 / 5.3 / 0.6 ms |

- **The linear memory earns its place.** JavaScript has no way to copy a whole array into the garbage collector's, so pure modules pay up to 65 times as much for the copy.
- **JavaScriptCore doesn't fall behind V8** where the garbage collector is used. An `array.copy` of 64 kB takes 0.71 µs there and 1.3 in V8, a read behind a `ref.cast` 1.5 and 1.3 times one without, and maps the same in both.
- **What was planned and isn't built, so these numbers aren't of it:**
  - An enum was to be a WebAssembly struct with a subtype for each variant, and `Option<Box<T>>` a reference that may be null. Here each is a tag and slots that the variants share, in locals wherever MIR has the value in one, and in the slots of whatever struct holds it. That allocates nothing for an enum, but a large one, such as `moq_wire`'s messages, is many slots to copy. We didn't measure the other way.
  - A payload was to stay a `Uint8Array` that the module only refers to, by an `externref`. MIR has no type for one, and none of [the loops below](#through-streams-and-webcodecs) needs one, as no module there holds a payload between two calls. A host that keeps a payload in JavaScript lends just its header. That is [as fast on video](#through-streams-and-webcodecs) as having the payload in the module's memory, and a bit slower on audio.
- **`mir2rs` is still smaller for `moq_wire`, by 38%, and four times as fast.** Its shortcomings on the web are the allocator that each package brings, a `free` for each object, and `rustc` in between, which [this repository's plan](quest/m14/README.md) for the web rejected.

### Through streams and WebCodecs

A web page gets a payload from the browser and gives it back, which JavaScript does without a copy of its own. `just gc-bench web` times that, now beside `moq/js`'s varints. The tables here are beside `mir2js`, as [measured for the pick](https://github.com/kixel-ai/rattle2/commit/df24fcbe240c1cf63e052090c8328353343dd08d), in [handwritten loops](mir2wasmgc/bench/web.mjs) that differ only in who has the bytes:

- **Whole:** lend the module all bytes, which `Lender` copies.
- **Header:** lend it only the header. The payload stays in JavaScript.
- **In place:** the bytes are in room that the host [reserved](mir2wasmgc/glue.mjs) in the module's memory. To publish, `copyTo` writes there, and a `WritableStream` gets a view of it.

To receive frames, each stream's chunk is copied once to a buffer that is used again, and an `EncodedVideoChunk` is made right from there. That buffer was JavaScript's for `mir2js`, as it is for header, and the module's for in place. Whole makes a new buffer for a payload that two chunks have parts of.

**All of this is only tested and measured.** Rattle proves the MIR of the crates, and nothing of the translator, the glue, the engine or the web's APIs. What the loops call are [a few functions](mir2wasmgc/bench/frames.mir) of handwritten MIR around the crates' own, and nothing proves those. The benchmark stops if any variant gives other bytes than it should.

Chromium, µs for a frame, as the median of three runs. The range is beside the quickest way that any loop had with `mir2js` in the same run:

| | No codec | `mir2js` | Whole | Header | In place | In place beside `mir2js`, and its range | p99, `mir2js` / in place | Heap for a frame, kB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Receive audio, 200 B | 0.88 | 0.96 | 0.98 | 1.05 | 0.94 | 0.98 (0.98 to 1.00) | 10.9 / 3.32 | 0.3 / 0.2 |
| Receive a P-frame, 8 kB | 8.07 | 8.11 | 9.30 | 8.40 | 8.11 | 1.03 (1.02 to 1.05) | 58.7 / 45.9 | 0.5 / 0.4 |
| Receive a P-frame, 64 kB | 50.0 | 50.3 | 70.3 | 50.0 | 50.7 | 1.01 (1.01 to 1.01) | 908 / 751 | 1.7 / 1.5 |
| Receive a keyframe, 256 kB | 203 | 201 | 286 | 203 | 206 | 1.02 (1.01 to 1.02) | 1,938 / 2,203 | 5.7 / 5.5 |
| Publish audio, 200 B | 2.32 | 3.13 | 3.50 | 2.56 | 2.46 | 0.78 (0.78 to 0.79) | 35.1 / 4.71 | 4.5 / 0.8 |
| Publish a P-frame, 8 kB | 2.75 | 3.57 | 17.8 | 3.03 | 2.91 | 0.81 (0.81 to 0.82) | 32.8 / 10.5 | 2.0 / 0.8 |
| Publish a P-frame, 64 kB | 6.33 | 7.33 | 113 | 6.67 | 6.67 | 0.91 (0.87 to 0.91) | 63.3 / 29.0 | 2.1 / 0.9 |
| Publish a keyframe, 256 kB | 23.1 | 24.4 | 461 | 23.1 | 23.1 | 0.97 (0.93 to 0.97) | 154 / 95.6 | 2.2 / 1.1 |
| Receive a datagram, 1.2 kB | 3.40 | 4.26 | 3.67 | 3.67 | 3.40 | 0.80 (0.79 to 0.80) | 9.96 / 7.23 | 3.3 / 0.7 |
| Publish a datagram, 1.2 kB | 2.38 | 3.24 | 5.16 | 2.66 | 2.58 | 0.78 (0.76 to 0.80) | 7.34 / 4.57 | 2.8 / 0.9 |
| Control, 16 B, alone | 3.42 | 10.2 | 4.43 |  | 4.38 | 0.43 (0.42 to 0.43) | 37.6 / 18.6 | 33.1 / 3.0 |
| Control, 16 B, 8 in a chunk | 0.57 | 6.41 | 1.29 |  | 1.21 | 0.19 (0.19 to 0.19) | 12.7 / 6.62 | 13.5 / 2.3 |
| Control, 64 B, alone | 3.34 | 7.21 | 3.96 |  | 3.87 | 0.54 (0.53 to 0.55) | 39.3 / 33.7 | 8.2 / 1.7 |
| Control, 64 B, 8 in a chunk | 0.57 | 3.24 | 0.98 |  | 0.88 | 0.27 (0.27 to 0.27) | 14.7 / 7.27 | 4.5 / 1.0 |
| Scan 8 kB |  | 95.0 | 22.5 |  | 22.5 | 0.24 (0.24 to 0.24) | 162 / 27.5 | 433 / 34.1 |
| Scan 64 kB |  | 745 | 183 |  | 183 | 0.24 (0.24 to 0.24) | 808 / 225 | 3,446 / 271 |
| Scan 256 kB |  | 3,025 | 730 |  | 727 | 0.24 (0.24 to 0.24) | 3,067 / 780 | 13,781 / 1,082 |

Node and Bun have no WebCodecs, so a `slice` stands in for making a chunk, and a `set` for `copyTo`. `mir2js` / in place, µs, and one beside the other:

| | Node | | Bun | |
|---|---:|---:|---:|---:|
| Receive audio, 200 B | 0.67 / 0.68 | 1.02 (1.02 to 1.04) | 0.17 / 0.29 | 1.74 (1.72 to 1.75) |
| Receive a P-frame, 8 kB | 2.15 / 2.19 | 1.03 (1.02 to 1.03) | 1.33 / 1.46 | 1.12 (1.10 to 1.12) |
| Receive a P-frame, 64 kB | 10.7 / 10.9 | 1.04 (1.02 to 1.06) | 7.52 / 7.86 | 1.04 (1.03 to 1.08) |
| Receive a keyframe, 256 kB | 40.5 / 41.7 | 1.03 (1.03 to 1.05) | 28.0 / 29.5 | 1.03 (1.02 to 1.05) |
| Publish audio, 200 B | 1.34 / 0.45 | 0.33 (0.33 to 0.34) | 1.67 / 0.47 | 0.28 (0.28 to 0.29) |
| Publish a P-frame, 8 kB | 1.94 / 0.82 | 0.42 (0.42 to 0.42) | 1.92 / 0.78 | 0.40 (0.39 to 0.41) |
| Publish a P-frame, 64 kB | 4.41 / 3.04 | 0.69 (0.69 to 0.69) | 4.81 / 3.24 | 0.67 (0.67 to 0.68) |
| Publish a keyframe, 256 kB | 12.3 / 10.4 | 0.88 (0.85 to 0.88) | 12.7 / 10.1 | 0.82 (0.80 to 0.84) |
| Receive a datagram, 1.2 kB | 1.85 / 1.59 | 0.86 (0.71 to 0.90) | 1.55 / 1.13 | 0.73 (0.72 to 0.73) |
| Publish a datagram, 1.2 kB | 1.31 / 0.51 | 0.39 (0.38 to 0.40) | 1.47 / 0.56 | 0.37 (0.37 to 0.38) |
| Control, 16 B, alone | 10.1 / 1.47 | 0.14 (0.14 to 0.15) | 13.9 / 1.67 | 0.12 (0.12 to 0.12) |
| Control, 16 B, 8 in a chunk | 9.21 / 0.94 | 0.10 (0.10 to 0.10) | 11.7 / 1.04 | 0.09 (0.09 to 0.09) |
| Control, 64 B, alone | 4.41 / 0.94 | 0.21 (0.20 to 0.22) | 5.28 / 1.21 | 0.23 (0.23 to 0.24) |
| Control, 64 B, 8 in a chunk | 3.52 / 0.52 | 0.15 (0.14 to 0.15) | 4.14 / 0.62 | 0.15 (0.15 to 0.15) |
| Scan 8 kB | 114 / 28.1 | 0.25 (0.24 to 0.25) | 75.1 / 30.4 | 0.41 (0.39 to 0.43) |
| Scan 64 kB | 907 / 222 | 0.24 (0.24 to 0.25) | 583 / 244 | 0.41 (0.40 to 0.44) |
| Scan 256 kB | 3,699 / 889 | 0.24 (0.24 to 0.24) | 2,414 / 968 | 0.40 (0.38 to 0.43) |

- **Receiving is a tie, and all else is faster.** In place takes 0.98 to 1.03 of `mir2js`'s time to receive frames, and 0.78 to 0.97 to publish them. The most it loses is 4 µs of the 201 for a keyframe of 256 kB.
- **Beside handwritten JavaScript it is a bit behind.** With the varints of `moq/js` in the quickest of these loops, on a shared desktop at a load of 26 to 48 on 32 threads, in place takes 1.00 to 1.11 of the time in Chromium, 1.05 to 1.42 in Node, and 1.08 to 1.99 in Bun, where audio is worst, at about 0.1 µs a frame.
- **In place and header are about as fast.** On audio and datagrams in place is 4 to 10% quicker, as nothing is lent. On video neither is, so a binding may leave payloads in JavaScript if that is simpler.
- **A new buffer for each payload is what costs,** with either translator and with no codec at all: receiving 64 or 256 kB then takes 37 to 39% longer. Handing that buffer to the browser with `transfer` wins it back, and WebAssembly's memory can't be handed over. Reading into one buffer (BYOB) wins back about half.
- **Bun is where receiving small frames is slower**, by 0.12 µs for audio and 0.13 for 8 kB. At 50 frames of audio a second that is 6 µs of each second. Header is slower yet there.
- **Lending a payload whole is what to avoid.** To publish 256 kB it takes 20 times as long, as the module copies the payload byte by byte into an array of the garbage collector's: it has a slice of its own in the same place, [as above](#straight-to-webassembly-gc).
- **The browser is most of a frame.** An `EncodedVideoChunk` copies its data, which takes 0.5 µs for 16 B, 4 for 8 kB, 20 for 64 kB and 80 for 256 kB, from either memory. A `set` into the module takes 12 ns, 0.1 µs, 0.7 and 3.0.
- **Small messages are where `mir2js` was slow:** 2 to 5 times. Its `messages::read` gave 390 values for one message, in 17 to 33 µs, and `mir2wasmgc`'s 34, in 0.2 to 0.6. A call that gives three numbers was faster in `mir2js`, at 36 to 49 ns in place of 65 to 153.
- **A scan needs every byte**, so no header helps. `moq_mux_core` finds Annex B units four times as fast in WebAssembly as in TypeScript, 2.5 times in Bun.
- **What these numbers aren't of:** the streams are the browser's own but local, with chunks of 37 B to 64 kB, so no QUIC and no WebTransport is in them. The chunks are never decoded. Others used the server, and a p99 has their noise. V8 says its heap's size to 0.1 MB, so small figures are rough. The modules are V1 after `wasm-opt -O3`.

## Straight to LLVM

[`mir2llvm`](mir2llvm) writes LLVM's IR, as text, from the same MIR as `mir2rs`, without `rustc`. **It builds what [`snek ffi`](#other-languages-without-rust2) writes for C, C++ and Go**, with no Rust in between, and Python is to follow. `mir2rs` stays for callers in Rust, which can then move to Rattle crate by crate. **Nothing ships it yet**: [what it lacks](#what-it-lacks-for-a-binding) is below.

**The reasons are build time and correctness, not the speed of the code.**

- **An unoptimized build from nothing takes a 7th to a 15th of the time** of `mir2rs` and `rustc`: 1.2 s of the processor's time for `moq_wire`, in place of 18 to 20 s. After an edit it is 1.7 to 7 times faster.
- **An optimized build takes a third of the time on small crates, and a bit more than half on large ones**: 8 to 10 s for `moq_wire`, in place of 16 to 17 s. LLVM is nearly all of that.
- **Rust is a poor step on the way from Rattle to C.** Its rules for `unsafe` code, such as those for aliasing, come on top of what the MIR says, and `mir2rs` has to keep them all. Without it there is no `rustc` to trust, and whoever builds a binding needs no Rust toolchain.
- **The code is as fast as that of `mir2rs`, and slower than that of Rattle's own compiler**, which [is faster by 8% to 39% of the cycles](#what-it-builds) on five of six crates. What Rattle proved gains about 1%.

`just ci` tests it when it, [`rattle-ir`](rattle-ir), [`rattle-lower`](rattle-lower), `mir2rs` or the MIR of one of these crates changes. That takes 50 to 70 seconds of the processor's time, of which `moq_wire` at `-O3` is 11, `moq_track` 9 and [all calls of C and CPython](#a-library-that-c-calls) 8 on x86-64. On ARM64 Linux and on a Mac it runs the same, and skips nothing. It makes a library for [each other target](#every-platform) too and looks at the file, but only `just platforms` runs those. Each crate runs once at `-O0`, with AddressSanitizer and a test of each fact, and all but `moq_track` once at `-O3`, where LLVM is told the facts. `just llvm` also runs each kind of fact alone and compiles all crates for each target, in 7 minutes of the processor's time. `just llvm-bench run` and `just llvm-bench compile` measure it.

| | How we know |
|---|---|
| The objects of `spike`, `boundary`, `varint`, `h264_transform`, `wire_simd`, `moq_wire` and `moq_track` compute what the MIR says | **Tested.** Every export gives what Rattle's interpreter recorded, at `-O0` and `-O3`, with no facts, with each kind alone and with all, on x86-64 Linux, ARM64 Linux and ARM64 macOS. |
| They stay inside their memory and leak none, and each fact holds | **Tested** on the same calls, with AddressSanitizer, which also looks for leaks, and in a build that checks each fact where it is used. The [runtime](mir2llvm/src/runtime.c), 309 lines of C for allocation, `abort`, a wait on an address, output and [a call by address](#a-library-that-c-calls), also runs with UndefinedBehaviorSanitizer |
| They work on x86-64 macOS under Rosetta, the iOS simulator, Android on both processors and x86-64 Windows | **Tested**, on [fewer calls](#every-platform) |
| They work on an iPhone and on ARM64 Windows | **Not tested.** They are only compiled, and `clang` has the same data layout for each |
| An atomic on a raw pointer changes its address by bytes | **Tested**, on [48 answers](mir2llvm/tests/pointers.txt) of Rattle's interpreter for [MIR that we wrote](mir2llvm/tests/pointers.mir), as no source gives such MIR. `mir2llvm-tv` has no rule for it |
| It refuses what it has no rule for | **Tested**, by [name](mir2llvm/tests/translate.rs). That includes what `boundary` takes from Rust: its stand-ins, and four exports that call a closure |
| `mirtext`, `rattle-ir`, `rattle-lower`, `opt`, `llc` and `clang` | Trusted |

**`noalias` on two equal pointers** goes unseen in every translated crate, as no recorded call passes one address twice. Only [a function that we wrote for it](mir2llvm/tests/small.mir) has two such pointers.

**`snek c --simd-report` lists each vector operation that goes lane by lane**, by its function and statement in the MIR, with the reason, and with the line for a crate that has a `lines.sha256`. For another processor, take `cargo run -p mir2llvm --example emit -- rattle/CRATE --simd-report --cpu haswell`, or `--features +ssse3`.

### Each function against its MIR

[`mir2llvm-tv`](mir2llvm-tv) reads the MIR and the IR that `mir2llvm` wrote for it, with all facts on and before `opt`, and shows for each function that whatever MIR defines, LLVM does the same: for all inputs and any number of rounds of a loop, and not only for the calls that a test makes. `just ci` runs it when `mir2llvm`, `rattle-ir`, `rattle-lower` or the MIR of one of these crates changes, in 5 seconds after its build.

**Of floats it shows only that both sides do the same operators on the same operands.** Integers, memory and control flow are exact, but a float's operator is a function that the solvers know nothing of, so no verdict says what IEEE 754 makes of it.

| | How we know |
|---|---|
| Each function returns the same, writes the same to memory, and calls, waits and does atomics with the same arguments in the same order | **Validated**: Z3 or Bitwuzla decides what isn't the same term already. Floats only as above |
| It reads and writes only memory that MIR does there, divides and shifts by what LLVM defines, and computes with no byte that nobody set | **Validated**, the same way |
| Each `nuw`, `nsw`, `nneg`, `exact`, `!range`, `!nonnull`, `llvm.assume`, `unreachable`, alignment and `noalias` holds | **Validated**, from what MIR's `strict` operators and valid values say. A `noalias` parameter of a function with a loop is refused, and `mir2llvm` writes none |
| Statics have the right bytes, a `dyn` has a case for each type that can be there, and a function that C calls passes on its arguments | **Validated** |
| It sees a mistake | **Tested** on [21 small modules](mir2llvm-tv/tests/controls.rs) with one thing wrong each: `<=` for `<`, an element past the end, another field, a swapped lane, `nsw` where it wraps, `exact` where there is a rest, a `!range` without the last tag, `noalias` on equal pointers, a loop that starts or steps wrong, a lost store, a lost `align 1`, a tag that is aligned to less than its size, a `memcpy` between places that may overlap, a table without its padding, a call of another function for a copy, `noalias` on what a `memcmp` reads, C's `memcmp` of what may be no bytes, a `memcpy` of a place to itself, and a rounding that the thread chooses. The solvers have to give numbers for which it goes wrong |
| Its own terms and layouts are right | **Tested**, on [random terms](mir2llvm-tv/tests/terms.rs) by both solvers, and on [random types](mir2llvm-tv/tests/layouts.rs) beside `rattle-ir`'s layouts, which share no code with these |

**It validates all 19,967 functions, statics and tables that anything reaches** in `spike`, `varint`, `h264_transform`, `wire_simd`, `boundary`, `kuic_wire`, `moq_auth`, `moq_track`, `moq_wire`, `mir2llvm_wide` and three [files of MIR](mir2llvm/tests), with none refused and none that a solver gives up on. [`coverage.toml`](mir2llvm-tv/coverage.toml) lists the rest, and the gate fails on whatever is missing there or no longer true:

- **Nine exports of `boundary` have no LLVM**, as `mir2llvm` refuses them: they take a closure from C or use one of Rust's stand-ins.
- **141 functions and statics are never reached.** Nothing that was validated calls or names them where MIR lets it get to, mostly in a branch that a generic's arguments rule out. So nothing is said of what is in them.

In the dev shell, `nix develop .#tv --command cargo run -p mir2llvm-tv -- --report FILE rattle/spike` writes a line for each function. Without a crate it takes all. What isn't validated has a line for each goal that is refuted or that no solver settles in time, and for what stopped the walk, with MIR's function and the number of its statement, LLVM's block and instruction, and the line of Rattle where the crate has a `lines.sha256` and this host its lines. A mismatch that already stops the walk while it learns which `alloca` is whose stands alone, as no goal is known by then. `--dump-smt FOLDER` writes each of those goals to a file, which `z3 FILE` or `bitwuzla --lang smt2 -m FILE` answers again. These messages are **tested** and prove nothing.

**How it goes through a loop.** `mir2llvm` keeps MIR's blocks and loops, so both sides go through one function at once and stop at the top of each loop. There, every local that a round changes, the `alloca` for it, and all shared memory get new unknowns, after a check that both sides have the same on the way in. One round has to end with the same again. That is an induction over the rounds, for which nobody writes an invariant, and it needs three things to be sound:

- A first pass guesses which `alloca` is for which local and what a round writes. The second pass takes nothing of it on trust: a wrong guess is a goal that fails.
- Shared memory has a version, and both sides have the same one. It changes at each write, call and atomic, which have to match first, so what is read after is the same for both only at the same address.
- It says that whatever comes of a loop is the same, and not that it ends.

**What stays trusted:** [`mirtext`](rattle/mirtext), how `rattle-ir` reads its packages and resolves generics and tables, our reading of Rattle's rules for [layouts](mir2llvm-tv/src/layout.rs) and [MIR](mir2llvm-tv/src/source.rs) and of LLVM's [for its instructions](mir2llvm-tv/src/target.rs), Z3 and Bitwuzla, and the checker itself. It assumes that an `alloca` is apart from all memory that MIR has, that a float's operator gives the same bits on both sides, also for a NaN, and that the runtime allocates, waits and writes as `mir2llvm` declares it. LLVM's own verifier checks types.

**What is still only tested** is everything after that text: `opt`, `llc`, the [runtime](mir2llvm/src/runtime.c), [what C calls](#a-library-that-c-calls) by [`crossing.rs`](mir2llvm/src/crossing.rs), other targets than x86-64 Linux, and the options `--debug`, `--checked` and `--asan`.

### How fast it builds

Billions of instructions, and the processor's time over 3 runs, from MIR to an object, without a link. An edit changes nothing for `mir2llvm` or a release build, which start over each time.

`mir2llvm`, with `opt` and `llc`:

| | `-O3` | `-O0` |
|---|---:|---:|
| `spike` | 0.19, 34–36 ms | 0.10, 16–18 ms |
| `varint` | 0.42, 49–50 ms | 0.13, 16–18 ms |
| `wire_simd` | 0.51, 62–63 ms | 0.19, 23–25 ms |
| `h264_transform` | 0.95, 79–81 ms | 0.21, 22–23 ms |
| `moq_wire` | 63.75, 8,283–9,783 ms | 11.89, 1,164–1,232 ms |
| `moq_track` | 12.91, 1,473–1,654 ms | 3.00, 307–319 ms |

`mir2rs` and `rustc`, whose share of the time is 94% to 98% in a release build:

| | Release | Debug, from nothing | Debug, after an edit |
|---|---:|---:|---:|
| `spike` | 0.64, 103–126 ms | 0.75, 114–118 ms | 0.31, 46–47 ms |
| `varint` | 1.10, 143–145 ms | 1.39, 180–205 ms | 0.90, 112–127 ms |
| `wire_simd` | 1.25, 178–180 ms | 1.76, 235–236 ms | 0.46, 62–64 ms |
| `h264_transform` | 2.52, 254–257 ms | 3.00, 334–352 ms | 0.54, 70–73 ms |
| `moq_wire` | 83.73, 16,237–17,052 ms | 84.21, 17,742–20,432 ms | 14.81, 6,981–7,968 ms |
| `moq_track` | 17.77, 2,564–2,866 ms | 22.09, 3,456–4,000 ms | 3.80, 524–536 ms |

Rattle's own compiler, from the source of the benchmark and all crates below it, without proofs:

| | `-O3` |
|---|---:|
| `spike` | 1.51, 182–185 ms |
| `varint` | 1.75, 209–211 ms |
| `wire_simd` | 1.42, 172–173 ms |
| `h264_transform` | 1.43, 167–170 ms |
| `moq_wire` | 28.20, 2,879–2,920 ms |
| `moq_track` | 6.01, 723–740 ms |

- **Optimized, it takes a third of `rustc`'s time on small crates, and a bit more than half on large ones.** There LLVM is what costs: `opt` and `llc` are 96% of `mir2llvm`'s time on `moq_wire`.
- **Not optimized, it is 7 to 15 times faster from nothing.** After an edit `rustc` builds only what changed, and that is 6 times on `moq_wire` and 1.7 times on `moq_track`. Some of it is debug information, which we write [only with `--debug`](#lines-for-a-debugger): that is 40% of the instructions of `rustc`'s debug build of `moq_wire`.
- The instructions leave out the kernel, where `rustc` spends a third of its time or more on `moq_wire`, on 3 million page faults. So the times differ more than the instructions.
- **Rattle's own compiler takes a third to a half of `mir2llvm`'s time on the large crates**, from source and with better code.

### What it builds

One [program](mir2llvm/bench) for each crate, the same for all compilers. Each cell has the instructions of a round, and the least and most time of 5 runs, 3 on ARM64 Linux. The hosts were busy, so trust the instructions first: a difference of 2% in time says nothing, and macOS was the noisiest. x86-64 is a Core Ultra 7 270K Plus. Code is in bytes, of all exports and what they call.

`mir2llvm`, with all facts, called through C:

| | Code, x86-64 | x86-64 | x86-64-v3 | Code, ARM64 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|---:|---:|
| `spike` | 491 | 199,761, 11.9–12.4 µs | 199,761, 11.8–13.2 µs | 952 | 181,699, 9,216–9,406 ns | 181,386, 10.0–13.7 µs |
| `varint` | 1,998 | 108,752, 4,205–4,381 ns | 108,746, 4,242–4,388 ns | 2,016 | 89,639, 6,150–6,300 ns | 90,058, 5,018–5,411 ns |
| `wire_simd` | 1,486 | 14,063, 343–352 ns | 12,888, 347–357 ns | 1,168 | 10,385, 614–623 ns | 10,387, 418–508 ns |
| `h264_transform` | 3,308 | 6,968, 244–245 ns | 5,624, 361–362 ns | 2,360 | 4,920, 349–358 ns | 5,000, 148–153 ns |
| `moq_wire` | 602,519 | 1,240.2 M, 98.8–99.3 ms | 1,204.7 M, 94.4–94.7 ms | 505,972 | 1,036.1 M, 110.8–110.9 ms | 1,353.6 M, 85.7–96.9 ms |
| `moq_track` | 114,312 | 82.9 M, 6.0–6.0 ms | 81.7 M, 6.0–6.0 ms | 95,932 | 76.7 M, 6.9–6.9 ms | 85.5 M, 4.9–5.0 ms |

`mir2rs` through `rustc`, called through the same C functions:

| | Code, x86-64 | x86-64 | x86-64-v3 | Code, ARM64 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|---:|---:|
| `spike` | 599 | 197,934, 12.3–13.0 µs | 197,934, 12.2–13.0 µs | 964 | 179,669, 9,896–10,159 ns | 179,518, 7,025–8,900 ns |
| `varint` | 2,323 | 109,103, 4,230–4,319 ns | 109,097, 4,280–4,502 ns | 2,280 | 91,802, 6,554–6,713 ns | 94,183, 5,256–5,656 ns |
| `wire_simd` | 2,363 | 13,198, 340–354 ns | 12,448, 333–360 ns | 1,768 | 10,817, 621–629 ns | 10,837, 420–448 ns |
| `h264_transform` | 4,487 | 7,352, 282–283 ns | 6,232, 388–389 ns | 3,848 | 5,576, 550–550 ns | 5,640, 263–272 ns |
| `moq_wire` | 621,305 | 1,202.5 M, 95.8–96.1 ms | 1,197.5 M, 96.0–96.5 ms | 527,584 | 1,052.4 M, 111.7–111.9 ms | 1,357.3 M, 84.8–86.7 ms |
| `moq_track` | 120,745 | 83.2 M, 6.0–6.1 ms | 82.9 M, 6.0–6.0 ms | 103,248 | 78.8 M, 7.0–7.0 ms | 86.5 M, 4.9–5.1 ms |

`mir2rs` through `rustc`, called from Rust, which can inline it:

| | x86-64 | x86-64-v3 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|
| `spike` | 193,468, 11.6–14.1 µs | 193,265, 12.0–12.9 µs | 175,206, 10.2–11.1 µs | 174,544, 6,205–9,475 ns |
| `varint` | 91,833, 3,256–3,377 ns | 91,827, 3,274–3,440 ns | 69,222, 4,532–4,602 ns | 72,672, 4,103–4,442 ns |
| `wire_simd` | 13,155, 333–371 ns | 12,406, 330–351 ns | 10,772, 530–541 ns | 10,790, 373–428 ns |
| `h264_transform` | 5,912, 250–260 ns | 4,808, 319–320 ns | 3,959, 401–406 ns | 3,991, 133–137 ns |
| `moq_wire` | 1,202.2 M, 96.0–96.8 ms | 1,197.1 M, 96.0–96.3 ms | 1,051.2 M, 111.8–112.0 ms | 1,358.6 M, 83.7–91.8 ms |
| `moq_track` | 82.4 M, 6.0–6.1 ms | 82.1 M, 6.0–6.0 ms | 78.3 M, 6.9–6.9 ms | 86.0 M, 4.9–5.1 ms |

Rattle's own compiler at `-O3`, which exists only for x86-64 and always uses AVX2:

| | x86-64-v3 |
|---|---:|
| `spike` | 224,452, 7,338–8,174 ns |
| `varint` | 83,172, 3,452–3,543 ns |
| `wire_simd` | 20,598, 501–526 ns |
| `h264_transform` | 6,134, 237–239 ns |
| `moq_wire` | 857.2 M, 86.8–87.8 ms |
| `moq_track` | 67.7 M, 5.4–5.5 ms |

- **On the two large crates it is a tie with `mir2rs`**, within about 3% on each host. Both are LLVM on the same MIR.
- `h264_transform` takes 7% to 43% fewer cycles than `mir2rs` through C. LLVM's vector types took 290 lines in place of the 1,306 of [`simd.rs`](mir2rs-rt/src/simd.rs). From Rust, `mir2rs` wins that back in two of four columns, by inlining.
- **A call through C costs small functions more than any fact gains**: with `mir2rs` on both sides, `varint` takes 28% to 45% longer through C than from Rust, by the least times above.
- **Rattle's own compiler makes faster code than `mir2llvm` for the same processors on five of six**, by 8% to 39% of the cycles, and slower on `wire_simd`. On `moq_wire` it runs 29% fewer instructions. Its allocator is a part of that: `mimalloc` in place of glibc's took 7% off the instructions of `mir2rs`.

What each kind of fact changes, in instructions and cycles, against no facts. On x86-64:

| | `moq_wire` | `moq_track` | `h264_transform` | `wire_simd` |
|---|---:|---:|---:|---:|
| `nuw`, `nsw` | -0.2%, +0.0% | -0.1%, -0.3% | +0.0%, +0.0% | +3.7%, +16.1% |
| the same on casts, and `nneg` | +0.0%, +0.1% | +0.0%, -0.0% | -0.2%, +0.2% | +0.0%, +0.4% |
| `!range`, `!nonnull`, `llvm.assume` | -0.3%, -0.1% | -1.2%, -0.8% | +0.0%, +0.1% | -8.8%, +9.2% |
| All three | -0.4%, -1.0% | -1.4%, -1.3% | -0.2%, +0.3% | -4.8%, +10.0% |
| All, and an untrue `noalias` | – | -1.5%, -1.9% | – | -4.8%, +10.0% |

On ARM64 Linux:

| | `moq_wire` | `moq_track` | `h264_transform` | `wire_simd` |
|---|---:|---:|---:|---:|
| `nuw`, `nsw` | -0.1%, -0.4% | -0.1%, +0.4% | +0.0%, +0.1% | -2.6%, -6.7% |
| the same on casts, and `nneg` | +0.0%, +0.1% | +0.0%, +0.1% | +0.0%, +0.1% | +0.0%, +0.5% |
| `!range`, `!nonnull`, `llvm.assume` | -0.6%, -0.3% | -0.2%, -0.1% | +0.0%, +0.1% | -6.8%, -4.0% |
| All three | -0.7%, -0.6% | -0.3%, -0.2% | +0.0%, +0.0% | -9.3%, -1.4% |
| All, and an untrue `noalias` | – | -0.2%, +0.4% | – | -9.3%, -1.5% |

- **All facts together gain about 1%** on the large crates, and 1% to 4% of the size. `mir2rs` already tells `rustc` what can't overflow.
- On `wire_simd` they help ARM64 and hurt x86-64: fewer instructions, but 10% more cycles.
- The `noalias` is untrue, and only shows what there would be to gain. It covers public functions, as only [the signatures in the package](#the-package-of-a-crate) name a `&mut`: 47 of 2,098 functions of `moq_track`, 4 of 82 of `wire_simd`, and none of the other two. [Every pointer of `mir2rs`](#what-each-lever-is-worth) with it, as untrue, gained at most 4%, on tracks.

### What LLVM is told

Each kind is a switch, and all are off by default. The reasons are beside the rules.

- `strict` addition, subtraction and multiplication get `nuw` or `nsw`. A `strict` division only has a divisor that fits, and a `strict` shift only an amount that does, so they get neither these nor `exact`.
- What is loaded gets the `!range` of its tag or `bool`, and `!nonnull`. Divisors that aren't 0 get an `llvm.assume`.
- **`noalias` is left out, as it doesn't follow.** LLVM's rule holds until the function returns. Rattle's borrow can end earlier: a function may give its `&mut` up, and then the same call may use that memory through another pointer. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md) says that its MIR has no aliasing rules. `mirtext` would have to print which borrows last for the whole call, and Rattle would have to prove it. Only what the allocator gives has it, as `malloc`'s result does in C. It lacks `malloc`'s `allockind`, with which LLVM drops an allocation that nothing needs and takes it as one that worked, also where no system has that much.
- Address arithmetic isn't `inbounds` either. In MIR a pointer may hold any address, and only an access has to be in its block.

### A library that C calls

`just c c_abi_models` makes `libc_abi_models.so` or `.dylib`, and `.a`, of proven MIR, the runtime and what C they need. There is no Rust in it, and no C between a caller and the Rattle.

```toml
# rattle/c_abi_models/snek.toml
[c]
calls = "c_abi_models::recorded"
sources = ["imports.c"]

[c.exports]
"c_abi::nth" = "c_abi_nth"

[c.imports]
"c_abi_raw::first" = "c_abi_first"
```

```rust
// rattle/c_abi/src/lib.rt
pub unsafe fn nth(values: &[u32], index: usize, mut visit: Visit<'_>) -> u32
    requires { index < length values.now }
```

```c
uint32_t c_abi_nth(const uint32_t *values, uintptr_t count, uintptr_t index, Visit visit);
```

- **An export is an ordinary function**, whose `requires` is what C has to keep. Beside that, a value has to be one of its type: a `bool` is 0 or 1, and a reference or a slice leads to memory with its elements. A float may be a NaN, unless the `requires` says otherwise. The thread has to round as C starts, to the nearest and a half to even, without FTZ or DAZ. An enum has one of its numbers, or the process ends: that is looked at in what C passes, what a reference of its leads to, and what it wrote there, but not in the elements of a slice. A slice may be null if it is empty, and with a length the process ends.
- **What it calls in C is only declared**, in an `unsafe extern "Rattle"` block of [a library crate](rattle/c_abi_raw/src/lib.rt). [A thin program](rattle/c_abi_models/src/main.rt) defines each function with a small body, a model, and calls each export. Rattle proves that program without any axiom, so the contracts can be kept, and its interpreter runs it. Then `mir2llvm` calls C where a model was.
- **What is trusted of C is in a file.** [`imports.axioms`](rattle/c_abi_models/imports.axioms) has the contract of each function, with a reason why C keeps it. `just mir`, `just c` and `just ci` compare it with the declarations, and fail if one differs or lacks a reason. `just prove` doesn't, as the program with its models needs no axiom. The libraries below it are [`conditional`](#the-standing-in-rattle) by themselves.
- **A callback is one value**, [`Visit<'a>`](rattle/c_abi_raw/src/lib.rt): the function and its `Context`, a type of its own. C owns that and lends it for `'a`, so nothing here can keep it for longer, free it, look into it, or give it to another function. The fields are private, and `mir2llvm_call` in the runtime takes the address of the pair. Its contract says only that it returns: what the function does is nobody's promise, and C has to pass a pair that belongs together.
- **Or a callback is two addresses**, as `snek ffi` has it: an import with the name `"*"` calls the function that its first argument leads to, with the others. That is a `&` of a type that `opaque` lists. So a callback may take and give what any import may, and each has [its contract](rattle/lent_raw/src/calls.rt) and its line in `imports.axioms`.
- **`borrows` and `values`** are for what C only copies. A type on the first list is a struct of an address, a length, the address of what lent it and an epoch, as [`T_ref`](#other-languages-without-rust2) is. With a length, but null for both addresses, the process ends where one is a parameter, as ours would take it as none. A borrow in a field isn't looked at. `[c.values]` says for each type how many numbers it has, as `"[u32; 2]"`, and C doesn't look into them. `mir2llvm` refuses a type of another size or alignment.
- **The types** are numbers of up to 64 bits, `bool`, `f32`, `f64`, addresses, references, slices, structs with just `repr(C)` or `repr(transparent)`, and enums with the `repr` of a number. Those with data are a `union` in C. A reference or a slice leads to one of these too, and a `Vec` or a struct in Rattle's own layout crosses only by a raw pointer. In a field, a reference leads to numbers. A slice is only a parameter, as an address and a length, and `mir2llvm` refuses one in a field. What C has room for goes to a `&mut MaybeUninit<T>` or a `&mut Slot<T>`. A type of ours crosses as its address, if [`handles` or `pointers`](#who-may-use-a-handle) lists it. Any other type is refused by name, and so is a declared function without a name in C.
- **One kind of enum is refused for `clang`'s sake**: by value, with a number of 64 bits, where only some variants have an `f64` or two `f32` after it. On x86-64, `clang` 23 passes four of those eight bytes, also between two functions in C. GCC passes all.

| | How we know |
|---|---|
| `c_abi` keeps its contracts, whatever C is behind the declarations, as long as that keeps its own | **Proven** by Rattle, about its MIR |
| The contracts can be kept | **Proven**, by the models |
| [The C of `c_abi`](rattle/c_abi_models/imports.c) keeps them, ends and unwinds nothing | Assumed, and **tested** by the calls below |
| A struct, a slice or a number is passed and returned as `clang` does it | **Tested** on 400 random signatures, each for an export and for an import, with opaque types and values without bytes too, on x86-64 Linux, macOS and Windows, ARM64 Linux, macOS and Windows, iOS, and both of Android: LLVM's text has the same parameters as `clang`'s for the same C declaration, and `clang` agrees on where each field is. On [all of them that run](#every-platform), each function also gets random values from C, sends them into C twice, which overwrites its own copies, and returns what C gives |
| Both libraries answer as Rattle's interpreter does | **Tested** on [the same platforms](#every-platform): a C program makes the calls that it recorded, at `-O0` and `-O3`, and on x86-64 Linux, ARM64 Linux and ARM64 macOS with AddressSanitizer too |
| A library shows the names on the list and no other, and lacks none | Checked each time that one is made |

`just ci` also checks that a wrong list of imports is refused: a function that C doesn't have, and three more [in CPython](#cpythons-rules-as-types).

**Three limits:**

- A crate can't both call a declared function and have a type that is in its signature, so types and declarations go into a crate below, as `c_abi_raw`.
- A contract that no body in Rattle can keep has no model, and so no library. That goes for clauses about IO, which Rattle refuses for [foreign code](#foreign-calls) too.
- `just c` takes several programs for one library, and each brings its own copy of what they share, statics included.

### Every platform

**`just c c_abi_models --target all` makes the library for all ten targets, on any host**, and `--target windows-x64` for one. It needs no SDK and accepts no licence: LLVM's own linkers link against [short lists](mir2llvm/src/system.rs) of what each system's libraries have, in place of these. A name that is on no list is refused. So a library has nothing of the host in it, not even its version of glibc.

| Target | Shared | Static | Build | What ran it |
|---|---:|---:|---:|---|
| `linux-x64` | 3,152 | 1,900 | 264–277 ms | x86-64 Linux |
| `linux-arm64` | 3,184 | 1,940 | 267–270 ms | ARM64 Linux |
| `mac-arm64` | 17,312 | 1,688 | 204–209 ms | macOS |
| `mac-x64` | 4,712 | 1,760 | 206–208 ms | macOS on ARM64, under Rosetta 2 |
| `ios-simulator-arm64` | 17,312 | 1,688 | 209–220 ms | Xcode's simulator |
| `ios-arm64` | 33,392 | 1,688 | 208–212 ms | **nothing** |
| `android-x64` | 3,152 | 1,900 | 264–271 ms | Android's loader and C library, on x86-64 Linux |
| `android-arm64` | 3,184 | 1,940 | 264–271 ms | those on ARM64 Linux, and Android 16 in its emulator |
| `windows-x64` | 3,072 | 2,302 | 276–281 ms | Windows |
| `windows-arm64` | 3,072 | 2,108 | 276–282 ms | **nothing** |

Bytes of `c_abi`'s libraries at `-O3`, and the processor's time over 5 runs on ARM64 macOS. On Windows a program also needs the import library beside the DLL, of 2,806 bytes. Apple's shared ones are mostly padding, as each part starts on a page of 16 KiB.

**What a packager gets:** parts that keep to pages of 16 KiB on Android, as Google Play wants them, `@rpath/libNAME.dylib` as the install name on Apple with room for a longer one, a `soname` on Linux and Android, and a DLL that needs no C runtime of Visual Studio's. `just ci` reads all of that from the file for each target, with what the library needs and exports.

**`just platforms` makes C programs for each target, and runs those that this host can**, by the same lists. `just platforms windows-x64@HOST:/d/src` sends them to another host. `just android` starts an Android with pages of 16 KiB in the SDK's emulator, and is the one recipe that needs something of that SDK, 5.6 GB. Its shell in the flake accepts the licence. All of them pass wherever the table says that something ran:

- **The runtime:** threads that sleep and are woken, one or all, a timeout, an aligned block that grows and shrinks, a function with a large stack, and output. Every block is counted.
- **The random functions** that go to C and back, 800 of them, and the recorded calls of `c_abi` through the shared and the static library.
- **What the interpreter recorded** for `spike`, `varint`, `boundary`, `moq_wire` and `moq_track`, by those of their functions that take bytes and give a number. The replays of [the other three hosts](#straight-to-llvm) call every export, and `h264_transform` and `wire_simd` run only there.
- **Numbers of 128 bits.** The 64-bit Rattle MIR of [rattle/mir2llvm_wide](rattle/mir2llvm_wide) proves panic freedom, totality and, for nonzero divisors, Euclidean division of unsigned integers and signed division truncated toward zero with the remainder signed like the dividend. The signed quotient wraps for the minimum value divided by −1. LLVM emission, ABI wrappers, integer-to-float conversions and rounding are tested. The platform programs check the division identities on 20 million random pairs and compare floating-point bits with reference values. A float to such a number is refused by name.
- **Lines:** each system's own backtrace through a library, and a session of GDB, [as below](#lines-for-a-debugger).

**Limits:**

- **The Apple targets start at macOS 12.3 and iOS 16**. Before macOS 14.4 and iOS 17.4, [the runtime](mir2llvm/src/runtime.c) waits on a dispatch semaphore per sleeper. The runtime tests exercise both paths on a recent Mac.
- **Android on Linux** has Android's own loader and C library, from AOSP, but Linux's kernel. The emulator has all of Android on ARM64.
- **A crate with a thread-local** gets a library for Linux and Apple only. On Windows and Android it is refused by the name that LLVM calls.
- **A library for Windows can't take a name from its process**, as `host` says it for CPython. A DLL has to name the file that has it.

### Lines for a debugger

**`just c c_abi_models --debug` also writes what a debugger and a crash report need**, for any target on any host. Without it, a library is the same as before, byte for byte. This is GDB in the callback of a C program, at `-O0`:

```
#1  mir2llvm_call (it=0x7fffffffe808) at ./mir2llvm/src/runtime.c:237
#2  c_abi_raw::extern-call () from libc_abi_models.so
#3  c_abi::nth (values=..., index=1, visit=...) at rattle/c_abi/src/lib.rt:40
#4  c_abi_nth () from libc_abi_models.so
```

At `-O3` LLVM puts the last three into one, and `llvm-symbolizer` shows each with an `(inlined by)`.

**A line is right or isn't there.** What nobody wrote, such as `c_abi_nth`, says that it has none. That goes for 19% to 28% of the instructions of `c_abi`'s library with its runtime.

**Where lines come from.** MIR has none, so `just lines CRATE` finds them by [the marks](#how-fast-a-crate-is) of `just rs-inspect`. That runs Rattle's compiler, so only x86-64 Linux can. Git has their hash in [`lines.sha256`](rattle/spike/lines.sha256), below those of the MIR and of the sources that they are of, and other hosts [get them as they do the MIR](#mir-for-hosts-without-rattle). `--debug` refuses those of another MIR or other sources, also if only a comment changed. For a crate that has them, `just mir` finds them again, and so does `just ci` on x86-64 Linux, which fails if they differ. `spike` and `c_abi_models` have them.

| Target | What users get | What stays with you | How the two belong together |
|---|---|---|---|
| Linux, Android | `libNAME.so` | `libNAME.so.debug`, DWARF 5 | a build ID, and `.gnu_debuglink` |
| Apple | `libNAME.dylib` | `libNAME.dylib.dSYM`, DWARF 5 | the UUID |
| Windows | `NAME.dll` | `NAME.pdb`, CodeView | the PDB's GUID and name |

The static library keeps its own debug information, as a program that takes it in gets that. `strip` removes it there.

**The same input gives the same files on each host**, also these. We compared all ten targets, at `-O0` and `-O3`, between ARM64 macOS, x86-64 Linux and ARM64 Linux. No format makes that impossible. Paths start at this repository, or with `library/` in Rattle's own folder, and `just ci` refuses a library that names the folder it was made in. So a debugger needs to know where both are, as by GDB's `set substitute-path rattle /…/rattle`.

**What it costs**, only with `--debug`:

| To build, on ARM64 macOS | `-O0` | with `--debug` | `-O3` | with `--debug` |
|---|---:|---:|---:|---:|
| `moq_track` | 8.31, 422–432 ms | 13.56, 719–720 ms | 39.84, 2.6–2.7 s | 50.53, 3.3 s |
| `moq_wire` | 14.16, 700–701 ms | 21.67, 1,131–1,134 ms | 76.08, 5.0 s | 95.07, 6.1 s |

Billions of instructions, and the processor's time over 1 to 3 runs, of `mir2llvm`, `opt` and `llc`. So it is 53% to 63% more at `-O0` and 25% to 27% at `-O3`. Lines alone were 32% and 9%, and the names and types of parameters are the rest. The object of `moq_wire` grows from 0.6 to 3.7 MB at `-O3`, nearly all of which stays with you.

| What users get is larger by | `moq_track` | `moq_wire` |
|---|---:|---:|
| x86-64 Linux | 9.6% | 7.5% |
| ARM64 Android | 9.5% | 8.3% |
| ARM64 macOS | 10.3% | 8.5% |
| x86-64 macOS | 0.0% | 0.0% |
| x86-64 Windows | 3.9% | 3.0% |

That is a library at `-O3` after stripping, and **all of it is tables for a way up the stack**, which each function gets as `clang` has them. On Windows and macOS the system's own backtrace loses its way without them, or leaves our function out. On Apple's systems each function also sets its frame pointer, as Apple's rules want. The code is otherwise the same, but for 8 and 100 bytes in two of ten builds.

| | How we know |
|---|---|
| The line of each call to C is one that has that call in the source, also where LLVM put the function into another | **Tested** for all ten targets at `-O0` and `-O3`, by `llvm-symbolizer` in `just ci`. It gets only the library, and has to find the rest |
| Every other instruction has a line of its own function, or none | **Tested** there too. In `spike` each statement also has its line at `-O0` |
| A system's own `backtrace`, called from C below ours, goes through the library to `main`, and its addresses have the right lines | **Tested** by `just platforms` on x86-64 and ARM64 Linux, both of Android, x86-64 Windows, ARM64 macOS and the iOS simulator |
| Parameters have the names of the source | **Tested** for all ten targets, from the file |
| A debugger goes from line to line, and shows the right values | **Tested** with GDB on x86-64 Linux alone. LLDB reads the macOS library, but can't run it where macOS's Developer Mode is off, and no debugger of Windows' has seen a `.pdb` |

**Limits:**

- **A value that no register has any more is `<optimized out>`**, also at `-O0`, as nothing is written to memory for a debugger.
- **A `mut` parameter that something points to has a name and no value**, as `visit` above. MIR doesn't tell it from a `let mut` that it was copied to.
- **Types are as poor as in MIR.** Fields are `_0` and `_1`, a pointer leads nowhere, and an enum is only as large as it is. Local variables aren't there.
- **GDB shows the line before it for an instruction without one** in the middle of a function, as it does with `clang`'s. LLVM's tools and LLDB say that there is none.

### CPython's rules as types

**An import never takes or gives a bare address where the other side has a rule about it.** [`cpython_raw`](rattle/cpython_raw/src/lib.rt) has 41 functions of CPython's stable ABI so, for [each extension](#python). `mir2llvm` calls CPython's own, with no C of ours in between. This section is about [`cpython_bytes`](rattle/cpython_bytes/src/lib.rt), a small one by hand, which needs seven of them.

```rust
/// `PyObject *PyBytes_FromStringAndSize(const char *, Py_ssize_t)`: a new object with a copy of these bytes. Null is the `Err`.
pub safe fn PyBytes_FromStringAndSize(python: Python<'_>, bytes: &[u8]) -> Result<Owned, Raised>
    ensures { elim result [ Ok object ↦ object ≡ Some bytes.now | Err _ ↦ ⊤ ] };
```

| CPython's rule | In Rattle | In C | What refuses a mistake |
|---|---|---|---|
| A strong reference is given back once, and not used after | `Owned`, which is linear | its address | the compiler |
| A borrowed one ends with its owner | `&Object` | its address | the compiler |
| Only a thread that holds the GIL calls | `Python<'_>`, which can't go to another thread | nothing | the compiler |
| Null, or a length of -1, says that an exception is set | a `Result`, or a `Length` that has to become one, with a linear `Raised` | null, or -1 | the compiler |
| A new `bytes` object has the bytes that it was made of | the `ensures` | nothing | the proof |

**Only the last is the proof's.** Rattle's compiler checks the others by types, moves and lifetimes, which no theorem states, so it is trusted there as `rustc` would be. None of it costs an instruction: [`length_or`](rattle/cpython_bytes/src/lib.rt) is a call, a test of the sign and `PyErr_Clear`.

```toml
# rattle/cpython_models/snek.toml
[c]
opaque = ["cpython_raw::ModuleDef", "cpython_raw::Object", "cpython_raw::ThreadState"]
host = ["PyBytes_FromStringAndSize", "PyBytes_Size", "PyErr_Clear", "PyEval_RestoreThread", "PyEval_SaveThread", "PyModuleDef_Init", "Py_DecRef"]
```

`host` has the names that only the process has which loads the library. Any other that is missing is an error, and so is one on the list that nothing calls. For an extension (`snek c --python`), `host` has to have just the names in `[c.imports]`, and a test sees that each is called.

| | How we know |
|---|---|
| `cpython_bytes` keeps its contracts, such as that a new object has the right length and `is_kept` is true, as long as CPython keeps its own | **Proven** by Rattle, about its MIR |
| CPython keeps [those seven](rattle/cpython_models/imports.axioms) | Assumed, from its documentation |
| `mir2llvm` calls each as CPython's `Python.h` declares it | **Tested**, by what `clang` makes of that header |
| The library works in CPython 3.14 | **Tested** on x86-64 Linux, ARM64 Linux and ARM64 macOS, at `-O0` with AddressSanitizer and at `-O3`: it answers as Rattle's interpreter does, raises CPython's own `TypeError`, and after 1,000 calls no reference and no object is left or lost. The test sees `Py_IncRef` in the place of `Py_DecRef` |

**What isn't possible, and what is there instead:**

- **No proof is about CPython's object.** To Rattle, an `Object` is a list of bytes or none, which the models make on Rattle's heap. The contracts speak of that, and the real one is assumed to act alike. `opaque` makes this safe: `mir2llvm` has no layout for the type, so it refuses code that reads, copies, measures or drops one, and only its address goes through.
- **The GIL is no ghost.** A ghost parameter in Rattle has no lifetime, and may be used again on another thread. So the token is a value without bytes, for which C passes nothing. Whoever calls an export promises to hold the GIL, as `ctypes.PyDLL` does.
- **The token is a copy.** [`detached`](rattle/cpython/src/lib.rt) saves the thread state, runs a `Send` closure, then restores it. The compiler refuses a closure that captures the token. The wrapper is trusted to call the unsafe `PyEval_SaveThread` only while attached.
- **The models have helpers that could forge a token, an exception or a reference.** `mir2llvm` refuses them because they need an opaque layout or call `only_in_models`, which has no C import. `just ci` also checks that `cpython_bytes` has no `unsafe` of its own.
- **Nothing says that no exception is set** when a function is called. A `Raised` has to be used up at some point, and another call may come first.
- **Contents hold only where nobody can change them**, as in `bytes`. A callee may let go of the GIL or run Python code, so a clause about a list would be false. A borrowed reference out of a list has no owner that keeps it, so take a function that gives a strong one, as `PyList_GetItemRef`.
- **Nothing says that a call ends**, as the last `Py_DecRef` of an object may run Python code.

### Who may use a handle

[`ffi_runtime`](rattle/ffi_runtime) is the runtime of what [`snek ffi`](#other-languages-without-rust2) writes: who may use a value that C or Python has a handle of, how long a borrow of it stands, and when it is dropped. [`ffi_cases`](rattle/ffi_cases) is a small library over it by hand, which [a C program](rattle/ffi_cases/test.c) uses, with the claims about it. Python's functions are over the same runtime.

```toml
# rattle/ffi_cases/snek.toml
[c]
# C has the address of one of these, or room for it on its stack.
handles = ["ffi_cases::bytes::BytesMut", "ffi_cases::bytes::BytesRef", "ffi_cases::bytes::Hold"]
# Each of these is one address in Rattle too, and that is what C has.
pointers = ["ffi_cases::journal::Journal", "ffi_cases::journal::Reader", "ffi_cases::tally::Tally"]
```

- **`handles`** lets a `Box`, a `&`, a `&mut` and a `&mut MaybeUninit` of a type cross, each as an address.
- **`pointers`** lets the type itself cross as the address in it. C passes the same for a `&` of it, which the callee writes to its own stack. An `Option` of it is null for C if there is none, and so is a `Result` whose error has no bytes. Both need an address inside that Rattle knows is never null, so not a raw pointer. `mir2llvm` refuses a type that isn't a struct with one address in it, and any slice or array of a type of either list, as C couldn't index it.
- **A handle is one allocation**: a value and all that says who may use it are in [one block](rattle/ffi_runtime/src/block.rt), which never moves. Whatever keeps the value after C freed the handle, such as a reader, is one more owner of the block. Owners are counted under the lock of the node, up to 2⁶⁴ − 1, after which the block is never freed.
- **C may free a handle during a use**, such as a hold. The node counts the uses already, so a hold isn't an owner. [`ffi_free`](rattle/ffi_free) leaves the handle with the node, as a [`dyn`](rattle/ffi_parked/src/lib.rt) that hides its type, and whatever ends the last use frees it. Only that allocates, one small block. The value's drop must never panic, which each binding proves of its own types. If one may, the binding has no proof.

- **All values share one kind of node**, which knows no type: an epoch, and who uses the value, under one lock. A node is never freed but lends the next value. So a borrow that C kept for too long still has a node to ask, which answers `Outlived`.
- **A call that only reads a handle's own value takes no lock**, but one step on an atomic to begin and one to end, in [the lane](rattle/ffi_runtime/src/lane.rt) of the handle. One use at the node stands for all of these. The first call takes the lock for it, and leaves it there when it ends. A call that needs the value alone, or a free, first ends the one that stands, unless a call goes on, and then it is refused as before. A value of no bytes has no lane.
- **Each answer is that of [a small machine](rattle/ffi_runtime/specs/Gate.antt)**, after all that happened to the node before. That is a log, which exists only in the proof. A call takes the `Seen` of an earlier one, and its answer comes after that.
- **[Laws](rattle/ffi_runtime/src/laws.rt), [claims](rattle/ffi_cases/src/claims.rt) and [walks](rattle/ffi_cases/src/walks.rt) say it as a caller would**: what no two uses can have at once, what a borrow reads and when it is over, and what each call of three walks answers.
- **A call with a `&mut` may lend** a `&mut` or a `&` of a part of the value, until the next use of the value itself. Then the value is back as C left it. Until that, the block has [a loan](rattle/ffi_runtime/src/loan.rt) in the value's place, so no code of ours can touch the value.
- **A value that isn't `Sync`** has one use at a time, in an [`Exclusive`](rattle/ffi_runtime/src/exclusive.rt), and Rattle's compiler refuses code that shares it. It can lend a part that is `Sync` to any thread. A call that only needs a `&` of it has it alone all the same, so that ends what the value lent.

| | How we know |
|---|---|
| A value has one exclusive user or any number that share it, and none once it moved out, for any number of threads | **Proven** by Rattle, about its MIR |
| A borrow reads what was lent. Once the value changed, moved or was freed, each use of the borrow is told `Outlived` | **Proven** |
| A call that needs two values takes both, or gives back the one that it got | **Proven** |
| A use that nothing stands in the way of isn't refused, and any other is told why. If one of the walks' calls answers something else, something else happened to the value too | **Proven**, but for a call that may take the lane, whose answer is only **tested**. That nothing else did is only **tested** too |
| Who may use a `&mut` that C keeps, and until when | **Proven** |
| Its address leads to memory of the value, which nobody else reads, writes, moves or frees until C gives the hold back | **Proven**, up to the slice whose address [`hold_bytes`](rattle/ffi_cases/src/bytes.rt) gives. That C stays within it, and writes only then, is its promise |
| What the value is after C wrote there | **Not proven**: a contract only says that it is a value of its type |
| A call in the lane reads the value while nobody changes, moves or frees it, and whoever ends the use that stands is the only one to | **Proven**, from the lane's atomic up |
| The block of a handle, which has the lane, outlives each call in it | Only **tested**, with AddressSanitizer, where a call and a free end at once. No contract speaks of the block then: the count of uses keeps it, and C's promise to free a handle once |
| A handle is one allocation | **Tested** by counting them, with AddressSanitizer |
| A value is dropped once, and a refused call keeps what it was to take | Checked by the linear types of Rattle's compiler, and **tested** |
| Nothing is parked at a node whose value nobody uses, so no freed handle is left behind there | **Proven**: [`IsLocked`](rattle/ffi_runtime/specs/Nodes.antt), an invariant of the node |
| A free during a use parks the handle, the last use to end drops its value, and `free` drops the value unless a reader or a hold still has it | Only **tested**, with LeakSanitizer, also where a `free` and a release race. The contract says nothing if `free` gives nothing back |
| C gets the right status and value from moves, closes, borrows, holds, loans, views and 4 threads | **Tested** at `-O0` with AddressSanitizer, and at `-O3` |
| A call ends, and a node of the pool is empty | **Not proven**. The second is looked at when it runs |

**The claims and walks are what sees a mistake that the code and its specification share.** We planted 20 of those by hand, and 29 in one of the two, before a handle was one block. The proofs refused all but two, and 9 of them only by the claims and walks. No proof sees a `free` that leaks, which AddressSanitizer does, or a shared use that ends borrows for no reason, which the C program does. Nothing was planted in what is new since.

- **The epoch has 64 bits and stops at the last one.** What is lent then is over from the start, so none ever stands again by chance.
- **Orders of atomics:** the lane's are the only ones that a proof here names. Only the thread with the lock touches all other state, and the lock is Rattle's `KeyedMutex`.

**`loom` tried each of these with two or three threads**, on small models before the Python runtime moved to `ffi_runtime`. The following claims now cover any number of threads.

| Model | In its place |
|---|---|
| `biased_readers_and_writer`, `refused_writer_keeps_bias` | [`Exclusive::beside_shared`](rattle/ffi_runtime/src/laws.rt), and [`reads_what_was_lent`](rattle/ffi_cases/src/claims.rt) |
| `bias_taken_mid_run`, and the bias in the others | Nothing: there is one count under a lock, and no bias |
| `shared_column_and_close` | `is_closed`: a second close finds the value gone |
| `stale_use_against_reuse` | `a_free_ends_borrows`, and `outlasts`: an epoch names one lifetime, also after the node lends another value |
| `bumped_lender` | `a_change_ends_borrows` |
| `loan_use_against_direct_use`, `loan_use_against_another` | `Exclusive::twice` and `Exclusive::beside_shared`, and [`a_loan`](rattle/ffi_cases/src/walks.rt) for who is refused, and why |
| `direct_uses_end_a_loan_once` | `a_loan` and `a_view` for a first use that shares the value, `a_change_ends_borrows` for one that has it alone, and the machine's `after_shared`, by which the next one ends none |
| `one_invalidation_per_published_epoch` | `a_borrow`: a use that shares or gives back ends no borrow |

Instructions of the same call from C, as callgrind counts them on x86-64:

| | Earlier Rust runtime | `ffi_runtime` |
|---|---|---|
| Lend the bytes of a handle | **132** | 190 |
| Hold borrowed bytes, and release them | 130 | **105** |
| Lend them as a `&mut` | **103** | 148 |
| Add a byte | **99** | 164 |
| Make an empty value and free it | **333** | 463 |
| Make one, add a byte and free it | **579** | 753 |
| Make a reader and free it | **536** | 673 |

With one block, a handle is made and freed for 128 instructions less than with a `Box` in it, but lending costs 33 more and a reader 138 more.

And the CPU time of one when threads do nothing else to one handle, as the median of three runs on a shared Xeon with 32 cores. These are from before a handle was one block, and its lock is still one:

| Threads | Lend: `snek-std`, `ffi_runtime` | Hold: `snek-std`, `ffi_runtime` |
|---|---|---|
| 1 | 34, 43 ns | 17, 31 ns |
| 8 | **48**, 946 ns | **20**, 587 ns |
| 32 | **56**, 3,039 ns | **25**, 3,776 ns |

The earlier Rust runtime kept readers apart in a table. Lending still takes the lock. A C call that only reads a handle’s own value can now use the fast path above.

### What it lacks for a binding

- **A rule for closures**, and for what a module of Rust stands in for. It refuses both.
- **[Debug information](#lines-for-a-debugger) of local variables**, of enums and of what a pointer leads to.
- **Runs on an iPhone and on ARM64 Windows.** It is [only compiled](#every-platform) for them.
- **Less C.** Only tests cover the runtime and the helpers for 128-bit numbers and `roundeven`. The goal is Rattle there too.

## Archive core

[`moq_archive`](rattle/moq_archive) is what [`moq-archive`](https://github.com/moq-dev/moq/tree/08e77e1a5f8dee13f6a28269257566b5fcecfb88/rs/moq-archive) decides without touching a store. Each part has one owner, and nothing in it reads, writes or waits, so a caller in Rust does that. It and [`moq_archive_objects`](#what-a-recorder-and-a-reader-decide) are one crate in Rust, [`moq_archive`](generated/moq_archive), so that they share their types.

| Claim | How we know |
|---|---|
| No function panics, overflows or reads out of bounds, and each ends, whatever the keys and objects | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| **A key means one thing.** [`parse`](rattle/moq_archive/src/key.rt) takes just the bytes that `write` gives for a valid key, and gives that key back, so two keys never share their bytes, and no track's folder is `.skips` | **Proven** |
| Names for a store that takes `A` and `a` for one come back as they were, and no two differ only in case | **Proven** ([`folded_apart`](rattle/moq_archive/lemmas/Keys.antt)) |
| **An object's table is in proportion to its bytes.** Entries, frames and skipped runs together are fewer than the bytes, groups rise, runs don't touch and are none of the object's own groups, and the payloads fill the rest exactly | **Proven** ([`table.rt`](rattle/moq_archive/src/table.rt)). It can still take many times as much memory, 32 bytes for each empty frame of one or two, which no `budget` counts. |
| **Each cap holds.** The [loader](rattle/moq_archive/src/loader.rt) runs at most `turns` reads and one more, and keeps and reads at most `budget` bytes. It, the [index](rattle/moq_archive/src/index.rt) and the skipped runs have a most of entries. A [recorder](rattle/moq_archive/src/cut.rt) holds the frames of at most two objects, each of at most `ceiling` bytes, where a frame counts for 41 more than its payload, so that empty ones fill it too | **Proven**. The caller picks the caps, has to do as the loader says, has to stop a read at the size that it asked for, and has to bound an object's header and skipped runs, which `ceiling` doesn't count |
| **Writes come in order**, a listing never goes back, an end is never before media that is stored, and a reader is told of an end only after the broadcast's | **Proven** of [a model](rattle/moq_archive/src/writes.rt) with one recorder at a time, atomic writes, and listings that show what was written up to some point |
| **The index has what the listings say.** What was dropped doesn't come back, and a failed read drops an object only if a whole listing lacks it | **Proven** |
| **A hole reads as skipped only where the source said so,** as lost elsewhere, and as neither if an object beside it can't say | **Proven** |
| Keys, tables, the index, holes and the model do the same as moq's own | **Tested** by [`just parity moq_archive_objects`](parity/archive), which has both crates: 500,000 random inputs of each kind, in a copy of moq-archive that has our tests in it |
| The Rust does the same as Rattle's interpreter | **Tested**, both crates on [recorded inputs](rattle/moq_archive_objects/mir/cases.txt), most with moq's own answers, in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs) |

**Nothing compares the loader or the cuts with moq,** which has no loader with a budget and no cuts by size yet. Rattle's interpreter and the Rust agree on them. What happens at a cap is our choice too:

- The loader forgets what has gone unasked for longest. That order is only **tested**.
- The index refuses a listing that is past its cap or out of order, and stays as it was. It doesn't drop the oldest, since they would read as deleted.
- Skipped runs past their cap are all dropped, and every hole then reads as unknown. A new `Skips` starts over from the next whole listing.

No proof says that sorted keys are in the order of their content, so the index checks the order itself.

### What a recorder and a reader decide

[`moq_archive_objects`](rattle/moq_archive_objects/src) has the rest of moq-archive's logic: what an object's bytes are, what is too old, which objects hold a group, and what became of a group that none has. Its types are plain in Rust where they have no invariant.

| Claim | How we know |
|---|---|
| No function panics, overflows or reads out of bounds, and each ends, whatever the objects and listings | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| **What was written is read back.** If [`Object::encode`](rattle/moq_archive_objects/src/write.rt) gives bytes, then [`decode`](rattle/moq_archive/src/table.rt) takes them with any payloads of the sizes that the object names after them, and gives its groups, ends, times, sizes and skipped runs | **Proven**, by two theorems about [the same bytes](rattle/moq_archive/specs/Written.antt): `encode` writes them, and `decode` reads that table from them |
| The same for a record of skipped runs | **Proven** |
| **A recorder deletes just what is too old.** [`prune`](rattle/moq_archive_objects/src/retain.rt) gives every object and skip record that something newer replaced at least `keep` ago, keeps all others, and never gives the last record, from which a restarted recorder counts on. `due` is when it next has something to give | **Proven** |
| **A reader gives up just what is too old.** [`expire`](rattle/moq_archive_objects/src/shelf.rt) drops every object that was written at least `age` ago, except those that the newest group needs, and keeps all others | **Proven** |
| `holding` gives all objects with a part of a group from some frame on, and `deadline` when the first of them is too old. `around` gives those that may hold the newest group by some time | **Proven**, against [definitions](rattle/moq_archive_objects/specs/Shelves.antt) that walk the whole list |
| **A listing changes what it says.** An object that it lacks goes, a new one comes, and the time of one that was written again moves on. One before a deleted object that went on with a group says that this group is torn | **Proven** |
| **A late record turns lost groups into skipped ones.** [`record`](rattle/moq_archive_objects/src/ledger.rt) gives the groups in it that were called lost, and no others | **Proven.** That they are no longer called lost is too. Which groups `judge` calls lost at first is only **tested** |
| All of it does the same as moq's own | **Tested** by [`just parity moq_archive_objects --count 1000000`](parity/archive): a million random inputs each of what is written, what is retained, and a reader's calls |

What differs from moq-archive:

- `encode` writes what goes before the payloads, and the caller appends those. So no payload is copied.
- It gives up every object that is too old. moq [forgets some](https://github.com/moq-dev/moq/issues/13551) once a store has deleted a split group's first object, so the comparison sets moq's deadlines again after each step.
- If objects of more than one group go at once, and their times aren't in the order of their keys, moq's marks of torn groups depend on which went first. The port's don't, and the comparison leaves those out.
- A track has a most of objects and of skipped runs, as in `moq_archive`.

Not ported: the JSON of `.info` and `end`.

## kodecs' parsers

Two parsers of [kodecs](https://github.com/moq-dev/kodecs) at [`d640172`](https://github.com/moq-dev/kodecs/tree/d640172b92d25071eb54654c1d228330b40d1583) that read what a stranger sends: [`kodecs_h265`](rattle/kodecs_h265/src), for NAL units, parameter sets and slice headers, and [`kodecs_rtmp_wire`](rattle/kodecs_rtmp_wire/src), for RTMP's handshake, chunks and AMF0, without its sessions.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| AMF0 containers nest at most 64 deep, and so does our recursion | **Proven.** How much stack that takes isn't |
| A peer's unfinished RTMP messages promise at most 64 MiB, on at most 256 chunk streams | **Proven**, as invariants of [`Decoder`](rattle/kodecs_rtmp_wire/src/chunk.rt) |
| Both read the same as kodecs' own, errors included | **Tested** by [`just parity kodecs_h265 kodecs_rtmp_wire`](parity/kodecs/src): once 63 million RTMP inputs and a million H.265 streams, and 100,000 of each in every run, both mutated from kodecs' own fixtures and made up |
| AMF0 that was decoded once reads again without an error, and the distances between pictures fit in 32 bits | **Tested.** If not, it is an error and no panic |

**The Rust is tested** on [its](rattle/kodecs_h265/mir/cases.txt) [recorded inputs](rattle/kodecs_rtmp_wire/mir/cases.txt), with kodecs' H.265 fixtures and RTMP captures among them: it, Rattle's interpreter and kodecs' own crates give the same answers in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs).

A few things differ from kodecs:

- An H.264 or H.265 payload of over 256 MiB is refused, so that a bit's position fits in 32 bits. Only an H.265 slice may be longer.
- An H.265 slice has its first 256 bytes unescaped, and twice as many each time that its header goes on. So a header's length, and not its slice's, bounds what is allocated. Finding slice data after the header reads on in place, up to the first byte that isn't zero.
- An SPS that comes again always has its PPSs read again, where kodecs compares it first. The result is the same.
- RTMP's decoder waits for a whole chunk header, so an unfinished one counts towards the 64 MiB that can wait to be read.
- A caller passes in the handshake's random numbers, and a message copies its data.
- AMF0 is written to the caller's buffer, so an error leaves what came before it there. kodecs then returns nothing.
- In Rust, the H.265 structs are plain and have kodecs' own fields, but a `Pps` comes without its SPS, which kodecs shares by `Arc`. `Parser::vps`, `sps` and `pps` give copies. `Sps::visible_rectangle` and `max_dpb_size` take the SPS by value, as `mir2rs` doesn't lend MIR a struct with a `Vec` of structs.

### H.264 and Opus

What both decoders read first of a stranger's bits, from kodecs at [`17f1035`](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7). [`kodecs_h264`](rattle/kodecs_h264/src) is all that `kodecs-h264` parses before a slice's macroblocks: NAL units, parameter sets and slice headers. [`opus_range`](rattle/opus_range/src/decoder.rt) is the decoder of `kodecs-opus`'s range coder. The rest of both decoders stays in Rust, and is not proven. H.264 and H.265 share [one reader of bits](rattle/rbsp/src).

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes and the calls | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Every SPS, PPS and slice header that [`Parser`](rattle/kodecs_h264/src/parser.rt) gives has its sizes within [what a decoder relies on](rattle/kodecs_h264/specs/Lib.antt): a picture and its decoded picture buffer fit the level (or level 6.2, if the standard has no such level), a crop leaves something, a slice starts in the picture of the SPS that the parser has for it, each of its lists has up to 32 references, and it has as many weights as references | **Proven** |
| Opus's range is above 2^23 after every call, so it is never 0, and a table's symbol is an index of the table | **Proven**, for any table and any calls |
| A read past either end of an Opus frame gives zeros, as [RFC 6716](https://www.rfc-editor.org/rfc/rfc6716#section-4.1) says | **Proven** of [the two functions](rattle/opus_range/src/decoder.rt) that take a byte from it. That a symbol is then what it would be with zeros there is **tested** |
| Both answer as kodecs' own do, errors included | **Tested** by [`just parity kodecs_h264 opus_range`](parity/kodecs_syntax/src): once 430,000 H.264 streams, mutated from kodecs' fixtures or made up, and 18 million scripts of calls to the range decoder, and 100,000 of each in every run. `just kodecs-syntax-streams` compares all units of kodecs' 99 conformance streams from ITU-T H.264.1, with 16,645 slices |
| kodecs-opus decodes the same with our range decoder in it | **Tested** by [`just opus-range`](generated/opus_range/kodecs.sh): all of its tests pass in debug, release and AddressSanitizer |

**No contract says that a value is the one that was sent**, for H.264 or Opus. Only the comparisons do. **The Rust is tested** on [their](rattle/kodecs_h264/mir/cases.txt) [recorded inputs](rattle/opus_range/mir/cases.txt): it, Rattle's interpreter and kodecs agree in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs).

By `swole`, in instructions:

| | kodecs | Port |
|---|---|---|
| H.264, all units of a [progressive stream](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7/kodecs-h264/tests/data), 40 frames | 542,875 | 189,849 |
| An interlaced one with 4:2:2, 6 frames | 128,043 | 38,324 |
| A 1080i broadcast's headers | 947,023 | 610,828 |
| Small slices, 5 frames | 41,259 | 17,944 |
| All of kodecs-opus, SILK in wide band | 37,978,397 | 37,284,795 (-1.8%) |
| Hybrid in full band | 66,070,410 | 65,357,715 (-1.1%) |
| CELT in full band, stereo | 74,187,286 | 74,353,683 (+0.2%) |
| The same with losses | 74,427,162 | 74,579,966 (+0.2%) |

Most of what kodecs takes longer for in H.264 is finding start codes, unescaping and Exp-Golomb codes.

The structs are plain in Rust, with public fields. What differs from kodecs:

- **A slice comes without its parameter sets**, which kodecs shares by `Arc`. A caller asks `Parser::sps` and `Parser::pps`, which copy them.
- `Parser::next` and `Nalu::next` give back the rest of the stream, instead of moving the caller's slice. `unescape_prefix` says with a `bool` whether it got to the end.
- `Error` has only what these functions give, and `Debug` prints some fields in another order.
- The range decoder's `decode`, `icdf`, `uint` and `bits` give `None` where kodecs panics on a wrong table or total. How many bits were read counts modulo 2^32.
- Not ported: the writers, the range encoder, and the bit reader's public functions. So CAVLC and CABAC still read with kodecs' own.

### An H.264 decoder's kernels

A spike of whether Rattle can hold the decoder of [`kodecs-h264`](https://github.com/moq-dev/kodecs/tree/e42b779facce8d9442ea578d11028d198cffe6a3/kodecs-h264/src/decode), by its two hardest loops. [`h264_mc_spike`](rattle/h264_mc_spike/src/main.rt) predicts blocks of luma and chroma with `Simd`, and [`h264_cabac_spike`](rattle/h264_cabac_spike/src/engine.rt) is the arithmetic decoder. Neither has `unsafe`. There is no slice, macroblock or deblocking around them.

| Claim | How we know |
|---|---|
| Every function of both ends, and none panics, overflows or reads or writes out of bounds, whatever the arguments and bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Luma and chroma give exactly [the standard's equations](rattle/h264_mc_spike/specs/Lib.antt) (8.4.2.2, for all sizes and fractions, put or averaged), and write nothing else. The kernels with vectors and those of one sample at a time have the same contract, so they are equal, and take the same blocks. `chroma_pair` gives for Cb and Cr what `chroma` gives for each | **Proven** |
| A CABAC decision gives the bin, the next context and the range of [tables 9-44 and 9-45](rattle/h264_cabac_spike/specs/Lib.antt) | **Proven.** Which `codIOffset` comes next, and the values of `bypass` and `exp_golomb`, are **tested** |
| `codIRange` is 256 to 511 and above `codIOffset` between any two bins. A decision takes at most 7 bits to renormalize, and a bypass bin 1 | **Proven** |
| After `terminate` gives 1 there is no engine to decode with, until a new one starts, as after an `I_PCM` | Checked by the types of Rattle's compiler: it takes the engine, which has no copies, and gives one back only for a 0 |
| Both answer as kodecs' own do | **Tested** by `just parity h264_mc_spike h264_cabac_spike`, on 100,000 random blocks with each of kodecs' sets of kernels, its scalar one included, and on 100,000 random scripts of bins |
| kodecs-h264 decodes the same with our engine in it | **Tested** by [`just h264-cabac release`](generated/h264_cabac_spike/kodecs.sh): its unit tests, and all 99 conformance streams of ITU-T H.264.1. The modes `debug` and `asan` test it so, too. For that, kodecs borrows the engine where it copied its own |

**The Rust is tested**, not proven: it gives what Rattle's interpreter and kodecs recorded in debug, release, AddressSanitizer, wasm32 and armv7, and the kernels also with SSE2, AVX2, NEON, `simd128` and no vectors. Miri takes some of the inputs. Once, those tests saw each of six mistakes planted in the translator.

Port over kodecs' `unsafe` intrinsics or assembly, so below 1 is faster. Each is a geometric mean over fractions:

| | SSE2, instructions | SSE2, time | AVX2, instructions | AVX2, time | NEON, time |
|---|---|---|---|---|---|
| Luma, 16 wide | 0.73 | 0.89 | 0.96 | 0.89 | 1.04 |
| Luma, 8 wide | 0.75 | 0.88 | 0.71 | 0.91 | 1.09 |
| Luma, 4 wide | 0.80 | 0.93 | 0.87 | 1.03 | 1.10 |
| Chroma, both planes, 8 / 4 / 2 wide | 0.66 / 0.66 / 0.70 | 0.81 / 0.76 / 0.76 | 1.11 / 1.26 / 1.33 | 1.28 / 1.38 / 1.21 | 1.54 / 1.12 / 1.33 |
| CABAC: decisions | 1.00 | 1.01 | | | 1.00 |
| CABAC: bypass bins | 0.87 | 0.98 | | | 0.98 |
| CABAC: both, with `terminate` | 0.87 | 0.87 | | | 0.61 |

`just rs-bench h264_mc_spike h264_cabac_spike` repeats them, and `--wall` takes the time: here on a shared x86-64 desktop, the least of two runs, and on a shared Neoverse V3, where two runs differed by under 2% for most. AVX2 is beside what kodecs picks there, its assembly for 16-wide luma. For chroma, kodecs' SSE2 column is safe Rust that LLVM vectorizes, as it has no SSE2 kernel. CABAC has no vectors, so its first two columns are plain x86-64. On wasm32 with `simd128`, in wasmtime, kodecs has no kernels by hand. Beside its safe Rust, motion takes 0.84 of the time, from 0.49 for luma down to 2.4 for a copy, and CABAC 1.07. None of this is a threshold.

- **A clamp to bytes and a mean of bytes are an instruction each.** The kernels write `cast` of `simd_max(0).simd_min(255)` and `(a + b + 1) >> 1` of widened bytes. [`mir2rs`](mir2rs/src/fuse.rs) finds these by what the functions that they call do, not by their names, and writes `packuswb`, `sqxtun` (`sqshrun` after a shift) or `i8x16.narrow_i16x8_u`, and `pavgb`, `urhadd` or `i8x16.avgr_u`. Any other bounds, constants or order, or a local that changes in between, stays as it is. That it is the same is **tested**, not proven.
- **What that and `chroma_pair` changed**, as the geometric mean of the time of all 27 cases over kodecs', before and after: 1.14 and 0.98 on AVX2, 1.00 and 0.88 on SSE2, 1.29 and 1.10 on NEON, and 0.90 and 0.84 on `simd128`.
- **`chroma_pair` filters both planes in one vector**, as kodecs does, and takes 0.41 to 0.61 times as long as two calls of `chroma` on AVX2. At 8 wide on NEON it has nothing to win, since a plane fills a register, and it takes 1.05 times as long. kodecs is still ahead there, as it keeps the row above in bytes and ours in 16 bits, and on AVX2, where it has `maddubs`.
- **NEON's helpers are written in halves**, since LLVM merges `vmovn_u16` with a shift before it, which it doesn't do with `vuzp1q_u8`, and drops a half that nothing uses, which `vrhaddq_u8` had it clear first. It still makes one `uzp1` or `urhadd` of two halves.
- **The order in which chroma sums its four products matters by up to 10% on NEON**, not the 60% that kodecs saw with intrinsics. Of seven orders, the three that add up a row and then add a product at a time to that sum, as ours does, took 4.18 to 4.31 µs for 256 blocks of 8 by 8, and the others 4.55 to 4.61. One of those is one of the three with the operands of each `+` swapped. At widths 4 and 2 they are within 5%.
- **A multiplication by 4 stands for `<< 2`**: `mir2rs` checks the shift of each lane, and on AVX2 that wasn't inlined.

### An AAC decoder's kernels

A spike of whether Rattle can hold the decoder that [`kodecs-aac`](https://github.com/moq-dev/kodecs/issues/556) would be, by its riskiest parts. [`aac_bits_spike`](rattle/aac_bits_spike/src/main.rt) reads an `AudioSpecificConfig`, an ADTS header and Huffman-coded spectral lines. [`aac_dsp_spike`](rattle/aac_dsp_spike/src/main.rt) has the filterbanks in `f32`: 1024 lines or eight times 128 to samples and back, with both windows, and the two banks around spectral band replication (SBR). Neither has `unsafe`, or allocates. There is no decoder around them.

They were written from ISO/IEC 14496-3 and `oxideav-aac` (MIT), which the tables of codes and of the filter came by way of. Nobody read the source of FFmpeg, FAAD2 or Symphonia for them. FFmpeg only ran beside them.

| Claim | How we know |
|---|---|
| Every function of both ends, and none panics, overflows or reads or writes out of bounds, whatever the arguments and bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| A config that is accepted has [1 to 8 channels, a core of at most 96 kHz, and an output at that rate or twice it](rattle/aac_bits_spike/specs/Lib.antt). A header is inside its frame and the bytes given, and spectral lines end inside the bits | **Proven** |
| That a config, a header or a line is read as the standard says, and that any sample is right | **Tested** only. No contract speaks of it |
| The parsers read what oxideav-aac 0.2.0 does | **Tested** by `just parity aac_bits_spike`, on 100,000 random inputs of each kind once, and 20,000 by itself. It has a model of what ours refuses on purpose, as below |
| The filterbanks give the standard's sums | **Tested**, beside [those sums in `f64`](generated/aac_dsp_spike/tests/reference.rs) and `just parity aac_dsp_spike`, as [below](#how-exact-the-samples-are) |
| All targets give the same bits | **Tested**: what Rattle's interpreter answered comes out in debug, release, AddressSanitizer, wasm32 and armv7, with SSE2, AVX2, NEON, `simd128` and no vectors, and on a real Neoverse V3. `mir2wasmgc` gives the bits of `mir2rs`'s WebAssembly on the parsers' calls. To that end nothing fuses a multiplication and an addition |

Miri takes some of the inputs. Rattle refused each of nine mistakes that we planted in bounds and checks. Of a wrong sample it would say nothing: a wrong phase in the first draft was proven too, and only the sums in `f64` found it.

**The output is fixed by the config**, before the first frame, and `Config::accepts` refuses another that would change it. That takes two choices. A core of at most 24 kHz whose config doesn't speak of SBR comes out at twice its rate, as SBR may still be in its frames. A mono core that may have parametric stereo comes out as two channels. A config that MP4Box cut short by one bit counts as one with parametric stereo. Refused are frames of 960 samples, coupling channels, more than 8 channels, and object types but LC below SBR.

#### How exact the samples are

The root of the mean square of all errors, and the largest one, both beside the root of the mean square of the exact numbers, on random frames:

| | Rms | Largest |
|---|---|---|
| 1024 or 8 × 128 lines to samples | 1.2e-7 | 4.3e-6 |
| SBR's 32-band analysis | 1.1e-7 | 2.7e-6 |
| SBR's 64-band synthesis | 1.2e-7 | 3.1e-6 |
| FFmpeg 9.0's long transform, windowed in `f64` | 1.1e-7 | 4.6e-6 |

[`just aac-vectors`](parity/aac/vectors.sh) puts all four kernels into oxideav-aac's decoder, whose own are in `f64`, and decodes nine conformance streams of ISO/IEC 14496-26 with both. That is 19 million samples of AAC-LC, SBR and parametric stereo. The largest rms error is 1.7e-8 of full scale and the largest single one 2.9e-7, where that standard allows 8.8e-6 and 6.1e-5. Beside the same `f64` decoder and not the standard's own reference samples, this says what our kernels add and not that a whole decoder conforms. On six of the nine, FFmpeg's decoder is as near, with an rms of at most 1.6e-8. On the other three it and oxideav-aac differ by far more than rounding, and we didn't look into why.

#### How fast they are

Nanoseconds a call, which for the filterbanks is a frame of a channel:

| | x86-64: AVX2 | SSE2 | oxideav-aac | Neoverse V3: NEON | oxideav-aac | wasmtime: `simd128` | Scalar | oxideav-aac |
|---|---|---|---|---|---|---|---|---|
| 1024 lines to samples | 607 | 770 | 19,077 | 2,267 | 40,395 | 2,169 | 5,353 | 21,625 |
| 8 × 128 lines to samples | 659 | 737 | 17,669 | 2,073 | 37,320 | 2,080 | 4,800 | 21,528 |
| Samples to 1024 lines | 557 | 719 | 12,040 | 2,103 | 26,495 | 2,054 | 5,340 | 16,136 |
| SBR's analysis | 1,811 | 1,935 | 18,307 | 4,486 | 36,237 | 4,729 | 12,352 | 20,960 |
| SBR's synthesis | 2,850 | 3,116 | 44,086 | 8,716 | 111,110 | 9,660 | 24,145 | 54,715 |
| 1024 lines of book 3 (fours) | | 1,112 | 1,494 | 1,343 | 2,089 | | 1,265 | 2,925 |
| 1024 lines of book 7 (pairs) | | 2,073 | 2,515 | 2,891 | 3,937 | | 2,348 | 5,036 |
| 1024 lines of book 11 (escapes) | | 2,289 | 3,661 | 3,212 | 5,835 | | 2,567 | 7,162 |

`just rs-bench aac_dsp_spike aac_bits_spike --wall` repeats the first five columns: here on a shared desktop, and on a shared server by `just on azure-arm`. Those of wasmtime are the least of 200 samples. The parsers have no vectors.

- **oxideav-aac isn't a hard target.** It works in `f64`, allocates in each call and works its windows out again for each frame. Its last column is of the build with `simd128` for the filterbanks.
- **FFmpeg is.** Its long inverse transform alone, called through `libavutil`'s public interface, takes 414 ns on that desktop and 2,304 ns on that server. With a window and overlap in plain Rust, since FFmpeg's own aren't public, it takes 790 and 3,168 ns, beside our 607 and 2,267 with both. So we are about even on ARM, and FFmpeg may be ahead on AVX2. We didn't time its SBR banks or Huffman decoder, or `@moq/libav` in a browser.

#### On the web

[`just aac-web`](parity/aac/web.py) weighs and times what each backend makes. Bytes are after gzip, and nanoseconds in Node, [as the spike measured them](https://github.com/kixel-ai/rattle2/commit/bbcd7c6a12b7c1066acd64890be48066fbf4cc34) while [`mir2js`](#straight-to-typescript) was still there:

| | [`mir2rs`](mir2rs), `simd128` | Scalar | `mir2js` | [`mir2wasmgc`](mir2wasmgc) |
|---|---|---|---|---|
| Both crates | 38,177 | 43,306 | 64,759 | Refused |
| The parsers | 13,259 | 13,005 | 13,638 | 7,991 |
| 1024 lines to samples | 2,034 | 4,564 | 1,109,915 | Refused |
| SBR's analysis | 3,962 | 8,739 | 2,161,132 | Refused |
| SBR's synthesis | 6,850 | 16,540 | 4,357,916 | Refused |
| 1024 lines of book 7 | 3,271 | 3,264 | 112,612 | 7,191 |

Both crates are 75,942 bytes of WebAssembly before gzip, or 69,853 at `-Oz`. `@moq/libav`, FFmpeg for the web, is 2,084,709, but that is with Opus, containers and filters, and ours lacks most of a decoder. So this says that the kernels are no obstacle, and not how large `kodecs-aac` would be.

#### What the backends refuse or do badly

- **`mir2js` took 540 to 640 times as long as `simd128` for a filterbank**, and 240 to 260 times as long as scalar WebAssembly. A vector was a JavaScript array of lanes, and each operation made another. The three filterbanks of a stereo HE-AAC stream would take about 35% of a core in Node, by these numbers. It was no way to ship them, and for the parsers it took 30 times as long.
- **`mir2js` had no translation for a shuffle or `swizzle`.** We write an array of the lanes instead, of which LLVM makes the same shuffles: the instructions on x86-64 stayed within 1.5%.
- **`mir2wasmgc` refuses a vector of an array of `f32`.** WebAssembly has no load of a vector from an array of the garbage collector's, so it could only go lane by lane. With linear memory, it also refuses a store of `[i16; 4]` into a slice that the host lends, so the parsers have to be `pure`, and the host copies the bytes.
- **`mir2rs` refused no operation on `f32` or `Simd`, and no table of `f32`.** It refuses to export a function that takes `&[f32; 1024]`. So ours take slices, and compare their lengths once a call. It also refused a type that a private module has and another one exports.
- **A caller owns all memory**: the overlap, the output, planar or interleaved, and one scratch that all channels share. `swole` counts no allocation in a call. That was as easy as in Rust: `&mut` of several slices and a struct needs nothing in the proof but that lengths stay.

#### What the proofs cost

Without tables and cases, the parsers have 600 lines, [31 of proof](rattle/aac_bits_spike/proofs) and 17 of specs. The filterbanks have 886, and [134 of proof](rattle/aac_dsp_spike/proofs). All of that is a bound for each loop: Rattle's `auto` did the rest. Floats cost nothing there, as nothing is claimed of their values. A trial of a crate takes 2 to 4 seconds, its proof 5 to 9, and `just mir` with the interpreter and all else 23, on that shared desktop. To claim how exact a transform is would take a theory of `f32` rounding errors, which we didn't try.

#### Whether to go on

**We recommend a go for `kodecs-aac` in Rattle, through `mir2rs` in browsers too.** The maintainer decides, in [kodecs#556](https://github.com/moq-dev/kodecs/issues/556). The proof is cheap where a decoder is most exposed, in the parser. The filterbanks are exact enough and fast enough: stereo HE-AAC needs about 26 µs of them for 43 ms of sound with `simd128`. Under these conditions:

- WebAssembly from `mir2rs` ships, and that of `mir2wasmgc` doesn't.
- What makes the sound right is tested against `f64` and the vectors of ISO/IEC 14496-26, as no proof covers it. The README of that crate has to say so.
- What the spike left out is measured as it is written, first SBR's envelopes and high bands and parametric stereo's filters: they are the largest part, and nothing here says what they cost.

## Media parsers

What [`moq-mux`](https://github.com/moq-dev/moq/tree/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux) does to media without any IO, in [`moq_mux_core`](rattle/moq_mux_core): H.264 and H.265 units, AV1 units, fragmented MP4, edit lists, and the arithmetic of timestamps. [`rattle-mux`](mux) is that in safe Rust. It borrows what it reads:

```rust
for unit in rattle_mux::annexb::units(&stream) { /* &[u8], or why it can't be read */ }
for frame in rattle_mux::fmp4::frames(&fragment, None, track)? { /* its payload, time and duration */ }
```

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes. Each unit and each box moves on, whatever size it claims | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| The samples of a fragment are inside it, none is empty, and no two share a byte | **Proven** |
| A time in another scale is the nearest tick, or `None` if 64 bits don't hold it. A `trun` duration is exact, or an error | **Proven** |
| A shift between clocks rounds down, so all tracks of one scale move alike. An edit list moves each sample by the same | **Proven** |
| The first start code is the first `0 0 1` | **Proven** |
| The offsets that [`whole.rt`](rattle/moq_mux_core/src/whole.rt) gives [other languages](#other-languages) are inside the buffer. Units are in order, and no two units or samples share a byte | **Proven** |
| What the units, boxes and samples say, such as which one is a keyframe | **Tested**. No contract speaks of it |
| All of it does the same as moq-mux | **Tested** by [`just parity moq_mux_core`](parity/mux/src): 4 million random inputs of each of four kinds, 780,000 of them fragments that are good. Private parts too, in a copy of moq-mux that has our tests in it |
| `rattle-mux`, and the translation to Rust | **Tested** only |

**The Rust is tested** on [its recorded inputs](rattle/moq_mux_core/mir/cases.txt): it, `rattle-mux`, Rattle's interpreter and moq-mux give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [some](#which-cases-miri-runs). TypeScript and Python [give the same too](#other-languages).

A few things differ from moq-mux:

- **Other boxes are opaque.** moq-mux also reads boxes that a fragment doesn't need, such as a `moov`, and fails if one is malformed. The port only checks their size.
- A `moof` inside a `traf` is an error.
- The AV1 splitter has no clock, so its caller always passes in the time.
- Not ported: the parameter sets that a track keeps and puts back into its keyframes, and the catalog.

### AV1's sequence header

[`av1_sequence`](rattle/av1_sequence/src) reads an `OBU_SEQUENCE_HEADER` into a plain struct with all of its fields, as moq-mux does with `scuffle-av1`. It shares [its reader of bits](rattle/rbsp/src) with H.264 and H.265.

| Claim | How we know |
|---|---|
| It ends, and never panics, overflows or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Each field is within [what its bits and the standard allow](rattle/av1_sequence/specs/Lib.antt): there are 1 to 32 operating points, a delay fits the length that the decoder model gives it, and only profile 2 has 12 bits | **Proven** |
| Each field is what moq-mux reads | **Tested** by [`just parity av1_sequence --count 4000000`](parity/av1/src): real headers and 4 million random ones. No contract says it |
| The Rust does the same as Rattle's interpreter and moq-mux | **Tested** on [its recorded inputs](rattle/av1_sequence/mir/cases.txt), in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs) |

It differs from moq-mux in this: it refuses a unit of over 256 MiB, names what is wrong with a header, and also says how many bits a frame's width and height have. [`frame`](rattle/av1_sequence/src/frame.rt) reads the size in a frame's own header, for the [fragment writer](#fragment-writer).

## Fragment writer

What moq-mux's [`container/fmp4`](https://github.com/moq-dev/moq/tree/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux/src/container/fmp4) does to write a stream of CMAF. [`moq_mux_fmp4`](rattle/moq_mux_fmp4) is the program that we translate:

- **Fragments:** [`mux_write`](rattle/mux_write) writes one, [`mux_timing`](rattle/mux_timing) finds the durations that nobody gave, and [`mux_cut`](rattle/mux_cut) cuts a segment into fragments or parts.
- **Init segment:** [`mux_init`](rattle/mux_init) declares tracks from their catalog, [`mux_carry`](rattle/mux_carry) takes over the segment that a catalog's entry has, whoever wrote it, and [`mux_scale`](rattle/mux_scale) finds a track's scale and cadence.
- **Streams:** [`mux_order`](rattle/mux_order) decides which track's fragment is next, in steps without IO.
- **Broadcasts:** [`mux_catalog`](rattle/mux_catalog) follows a catalog that changes: which tracks to subscribe to or leave, which one goes on as another, and when to give up. The subscriptions themselves are the caller's, who holds a linear handle for each.
- **What a video's frames say of it,** where its catalog leaves out its record or its size:
  - [`mux_sets`](rattle/mux_sets) makes a sample of an H.264 or H.265 frame with start codes. It moves the parameter sets into an `avcC` or `hvcC` record, or to the front of each keyframe. It also makes a record of a codec's string.
  - [`mux_size`](rattle/mux_size) finds a picture's size: in the SPS of a record or a keyframe, in AV1's sequence and frame headers, or in a keyframe's header of VP8 or VP9, of which it reads nothing else.

| Claim | How we know |
|---|---|
| No frame, record or init segment makes it panic, overflow or run forever | **Proven** by Rattle |
| A fragment is exactly [the boxes that we specify](rattle/mux_write/specs/Lib.antt), and as long as was computed before it was written. The data offset fits in 31 bits and points at the first byte of the payload, and the samples' sizes add up to it | **Proven** |
| **Our [own reader](#media-parsers) reads it**, and gives back the same payload, times, durations and keyframes, if each frame has a duration and its time is in the track's scale ([`reread`](rattle/mux_write/src/reread.rt)) | **Proven**, by a function that calls both crates |
| A segment that is cut into parts loses nothing: each frame and each byte is in one part, in order, and a part decodes from where the one before it ended ([`Parts`](rattle/mux_cut/src/parts.rt)) | **Proven** |
| **An init segment is exactly [the boxes that we specify](rattle/mux_init/specs/Lib.antt)**, each as long as it says. Each track has its own number and scale, the movie has the first one's scale, and the next free number is past all | **Proven**, down to the box that a sample entry has for its codec's record. What is in that record, and how large the picture is, is **tested** |
| Of a segment that is taken over, the brands, the `hdlr` and the sample entry's fields and boxes are its own, byte for byte ([`Carries`](rattle/mux_carry/specs/Lib.antt)), and [the track is declared with them](rattle/mux_carry/src/lib.rt) | **Proven**, but for what is in an `esds`, whose sizes are written anew. Which boxes are kept, left out or refused, and what the tables and the headers say, is **tested** |
| With the shape of a sample that [`spacing`](rattle/mux_init/src/entry.rt) gives for `pasp`, the picture has exactly the aspect that the catalog says | **Proven**. That it is in lowest terms, and where the box goes, is **tested** |
| If a video's scale follows from its framerate, a frame lasts a whole number of ticks to within a nanosecond, which 32 bits hold | **Proven**. A source's own scale, and audio's, are taken as they are |
| **A stream loses no frame and writes none twice.** Each frame that a track takes is in one fragment of that track, in order and with its bytes, or is still held, and nothing is held once a stream whose init segment was written says that it's done ([`Order`](rattle/mux_order/src/order.rt)) | **Proven**, for each step. That the steps get to an end, and that the caller stops on an error, are **tested** |
| **So it is while the catalog changes** and tracks fail, leave, return and move, once the init segment is written. Before that, the frames of a track that leaves, moves or fails undescribed are forgotten with it, as in moq-mux ([`Goes`](rattle/mux_catalog/specs/Lib.antt)) | **Proven**, for each step |
| **No two tracks share a number, and none changes hands without reason.** A track goes on by another name only if it failed or left, and always with its number and its kind. After the init segment, no number is new, unless the caller takes late tracks. Each fragment has the number of a track that is there, and the init segment has exactly those that are there when it's written ([`Follows`](rattle/mux_catalog/specs/Lib.antt)) | **Proven**, for each step. That a track is marked as failed or left only when it did, and which of several goes on, is **tested** |
| **A sample has each unit of its frame, but for the parameter sets that we move.** They are there in order, byte for byte, each with its length. A keyframe with its sets in the samples has its delimiters first, then the sets, then the others. The units are the whole frame, with no start code inside of one, and only a frame without a picture makes no sample ([`Splits`, `Kept`](rattle/mux_sets/specs/Lib.antt)) | **Proven** |
| **With sets in the samples, a keyframe has at least one of each kind that its codec needs**, or is an error | **Proven**. That they are the newest of each number is **tested** |
| **A publisher can't make a track keep any number of sets.** With 4 bytes for the length of each, they take at most the `max_bytes` that the caller gives, and a record takes 32 more | **Proven** |
| A picture's size is never 0 in either direction | **Proven**. That it's the right size, by the right SPS, is **tested** |
| A track is only put aside once it holds no frame that isn't in a fragment | **Proven** |
| The time limit for the init segment is set once, and never moves | **Proven**. When it's set, and that it's 30 seconds, is **tested** |
| Which durations it finds, where it cuts, which track is next, and that a track keeps the sample entry that was declared | **Tested** only |
| It writes the same bytes as moq-mux, and refuses the same | **Tested** by `just parity moq_mux_fmp4`: 24 million random scripts for fragments, a million each for scales and streams of up to three tracks, 200,000 each for init segments and segments taken over, 300,000 broadcasts of up to six renditions whose catalog changes, with the state of each track after each step, 300,000 each for a video's samples and records, its size, and a `Muxer` that waits for a keyframe, the same on [18 streams of real encoders](parity/mux/streams), cut and joined where their size changes, 7,400 variants of [38 init segments that other packagers wrote](parity/mux/inits), and each fragment in moq-mux's own `.mp4` files, written again in 4,096 ways |

We planted a box that is a byte too short, a scale from the wrong track and a frame that is skipped, each once where a proof covers it and once where none does. The proofs failed, and `just parity` saw the others. It also saw a `pasp` that isn't in lowest terms, and a `trex` of another packager that is ignored.

For a changing catalog, we planted a returning track with another sample entry, a number that is given twice, a replacement of the other kind, one while the old track still reads, a time limit that moves, and a track that is put aside with frames left. The comparison saw all six. The proofs saw the last three and the number, but not the sample entry, nor the replacement, which the port then refuses.

For what frames say, we planted an SPS without its cropping, a size from the first of two SPS, the first of two sets with one number, and a keyframe that loses its sets. The comparison and the recorded inputs saw all four. Only the last one breaks a proof.

**What a hostile frame costs**, for one of 1 MiB with the sets in a record, in instructions of x86-64: 0.9 million if it's a picture, 25 million if it's all empty units, and 82 million if it's all tiny parameter sets, which are also sorted. A tiny frame that changes one set makes the whole record anew, which is a million instructions if 1 MiB of sets is held.

A few things differ from moq-mux:

- **A track's parameter sets take at most 1 MiB**, or the frame is an error and its sets are forgotten. moq-mux has no limit.
- Of a parameter set, only the first 256 bytes are searched for its number, and of an AV1 unit only the first 1,024 for a header. One that goes on past that can't be read.
- A fragment whose data offset needs 32 bits is an error. moq-mux writes it as a negative number.
- A payload that isn't as long as its frames say is an error. In moq-mux each frame has its own.
- moq-mux decodes a segment that it takes over and encodes it again, with 10,000 lines of mp4-atom that know `moov`. We copy the boxes that say what a sample is, and leave out what moq-mux drops, such as `free`, `pssh` and `udta`. What it would change is `Unsupported` here:
  - boxes in an unusual place or with unusual fields, and padding of under 8 bytes inside of a box
  - `cslg`, `subs`, `saiz`, `saio`, `senc`, and a `meta` in the `trak`
  - a codec other than H.264, H.265, AV1, VP8, VP9, Opus, AAC, FLAC, AC-3 and E-AC-3, and the extension of E-AC-3's record that says how many objects it has
  - boxes in `sv3d` and `vexu` that mp4-atom doesn't know, or in another order than its own
  - more than one `trex` for a track
- A segment without `mvex` gets the usual `trex`, as from moq-mux's `Export`. Its `Muxer` leaves `mvex` out.
- A segment with no track or with several is an error, as in `Export`. `Muxer::init` [takes it](https://github.com/moq-dev/moq/issues/13570).
- As in moq-mux, a frame that comes before anything described its track isn't taken. If every track ends and one was never described, there is no init segment, and what the others still hold is dropped. That is an error only if a fragment was waiting, so [a stream can end without one although frames are missing](https://github.com/moq-dev/moq/issues/13569).
- **What bounds a fragment** is its group, a video's next keyframe, or the duration that the caller sets. Until the init segment is written, each track also holds only so many bytes, which the caller sets too. After that, a group without keyframes and without a duration makes one fragment as long as the group, as in moq-mux.
- `stop` drops a rendition that waits for a place, so that what was read is written. moq-mux only stops an export that takes late tracks, where none waits.
- If several tracks fail in one pass, moq-mux reports whichever it polled first. We only compare that both give up.
- Not ported, so left in Rust: the subscriptions and other IO of `Export` and `Muxer`, such as where a new subscription starts in its track.

## Jitter buffer

moq-mux's [`jitter`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux/src/jitter.rs) puts a broadcast's frames on one clock that follows the source's, and lets each go a delay after it was due to arrive. [`jitter_clock`](rattle/jitter_clock) has the clock, [`jitter_steer`](rattle/jitter_steer) moves it, [`jitter_store`](rattle/jitter_store) keeps the frames, [`jitter_engine`](rattle/jitter_engine) is the buffer of one publisher, and [`moq_jitter`](rattle/moq_jitter) hands over from one publisher to the next. Time is an argument, and a wait is a number that the caller gets back:

```rust
let mut buffer = moq_jitter::Jitter::new(delay, tracks, max_bytes, false);
buffer.push(frame, now)?; // Kept, Late or Waiting
match buffer.poll(now) { /* Ready(frame), Wait(until) or Failed(why) */ }
```

| Claim | How we know |
|---|---|
| No frame, and no order of calls, makes it panic, overflow or run forever | **Proven** by Rattle |
| **Each frame is released or dropped once.** After every call, what is queued, held, handed out and dropped is what it was before, and the frame that came | **Proven**, for each function that moves a frame, a handover included |
| **A track's frames leave in the order that they came**, which is the order that they decode if the caller pushes them so | **Proven** |
| A frame leaves only once it is due, unless the delay is 0. Of the tracks' first frames it is the first by generation, decode time and track, unless a track is held back on purpose | **Proven** |
| **None is forgotten.** While `poll` has nothing due, the time that it names is no later than the next frame's deadline. Frames that wait for a clock get one after at most twice the delay, or the time that a caller asked to wait for a track | **Proven** for the publisher that plays, while no track is held back on purpose. That a replacement's previews name the right time is **tested** |
| **Memory has a bound.** A track that isn't `full` holds less than `max_bytes`, and a push adds at most the frame's own cost | **Proven** for each publisher's own buffer. A caller that pushes to a full track goes past it, as in moq-mux |
| How the clock follows the source, when a source fails, that all of a timeline goes out before the next one, and all that is counted | **Tested** only. No contract speaks of it |
| It does the same as moq-mux | **Tested**: `just parity moq_jitter` compares the logs of random scripts, 300,000 so far, some of them 20 minutes of frames. `just mux-tests` runs moq-mux's own 126 tests with the port beside the real buffer, and both agree on 9.9 million calls |

moq-mux doesn't promise that a frame is on time, that its deadline is at most the delay after it came, or that frames decode in order if they weren't pushed so. Neither do we.

A few things differ from moq-mux:

- Tracks are numbers below a count, which `add` raises, and another is refused.
- `commit` saturates where moq-mux says that a time is out of range.
- Calls that moq-mux takes for a bug, such as a `commit` without a replacement, drop the frame instead of panicking. `forget` drops what its track has queued.
- The clock keeps at most 4,096 samples of each track. moq-mux has no such cap, and none of our scripts gets there.
- Not ported: `resized`, `starved` and `poll_starved`, which [moq#13364](https://github.com/moq-dev/moq/pull/13364) added.

**The Rust of both is tested** on what `just record` recorded [of one](rattle/moq_mux_fmp4/mir/cases.txt) and [of the other](rattle/moq_jitter/mir/cases.txt): it, Rattle's interpreter and moq-mux give the same answers in debug, release and AddressSanitizer, and `moq_mux_fmp4` also on wasm32 and armv7, for which `moq_jitter` is [only built](#which-tests-run-on-32-bits). Miri takes [some of them](#which-cases-miri-runs), and the interpreter leaves out those named `jitter_long`, which are minutes long.

## WebRTC gateway

What [`moq-webrtc`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-webrtc) itself does with a stranger's packets and SDP, beside `str0m`, which does SDP, ICE, DTLS and RTP and stays in Rust. One UDP port serves all sessions, so the gateway decides whose a packet is before anyone has authenticated.

- [`webrtc_mux`](rattle/webrtc_mux/src): which session gets a datagram, and who holds or claims an address
- [`webrtc_ice`](rattle/webrtc_ice/src): what an agent does next, which checks it sent, and STUN answers that `str0m` refuses for lack of an address
- [`webrtc_rate`](rattle/webrtc_rate/src): the credit for payload, which repairs are free, and what a subscriber's packets wait for
- [`webrtc_sdp`](rattle/webrtc_sdp/src): which sections of an offer are refused, and what a browser needs in the answer
- [`moq_webrtc`](rattle/moq_webrtc/src): the prefix of a keyframe, and [what safe Rust calls](rattle/moq_webrtc/src/edge.rt) of all five

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes, the text and the calls | **Proven** by Rattle, for 64 bits. The standard library below it is only proven for x86-64 Linux |
| A binding request goes to the session that it names and no other, and media to the one that holds its address | **Proven**, of [`route`](rattle/webrtc_mux/src/registry.rt) |
| A STUN answer and DTLS go to the holder of the address, and to the one session that claims it with a signed request, if there is one | **Proven.** So these can reach two sessions, as in moq: either may have sent the check, and only their keys tell |
| A request without the right signature moves no address. A signed one takes an address that no live session holds, or else only claims it | **Proven**, given that the caller's check of MESSAGE-INTEGRITY is right |
| A claimant takes an address from a live holder only by `confirm`, which gives it no address that it didn't claim | **Proven** |
| The addresses that ICE gives for `confirm` each answered a check, with its ID, that the socket took for that address | **Proven**, of [`Driver`](rattle/webrtc_ice/src/driver.rt). The caller has to pass on these alone, as moq does |
| Strangers add no entry to a table. A session has one name and lists at most 16 addresses, each of which it holds or claims while it lives. One that ends leaves nothing in any table | **Proven.** How many sessions there are is up to who registers them |
| An agent does what moq's rules say in each step: events first, then what waits for the socket, and only then its failure or its end | **Proven**, of [`next`](rattle/webrtc_ice/src/driver.rt). That it therefore connects, fails or closes in the end isn't stated |
| An agent keeps at most 256 datagrams for a full socket, 64 checks and 64 answered addresses | **Proven** |
| What a session sends is paid from its credit, which starts at one burst and grows at its rate. Changing the limit gives no new burst | **Proven**, of [`Egress`](rattle/webrtc_rate/src/egress.rt) and [`Meter`](rattle/webrtc_rate/src/meter.rt) |
| A publisher's packet is paid for, or repeats one that was, by a 64-bit tag under the session's own key | **Proven.** That no two packets share a tag isn't |
| Cutting a description into sections loses no byte. An offer has 1 to 256 sections left, and a viewer's at most 2 | **Proven.** What the rewritten texts say is only **tested** |
| A keyframe's prefix is each parameter set behind a start code | **Proven** |
| All of it does the same as moq-webrtc | **Tested** by [`just parity moq_webrtc`](parity/webrtc/src): a million random scripts of each kind, and up to 8 million of the shortest, some from moq-webrtc's fuzz corpus |
| So it does in real handshakes | **Tested** by [`just webrtc-lockstep`](parity/webrtc/lockstep): 194 of moq-webrtc's own 196 tests pass while the port runs beside the real code and is compared at each step. Peers there are `str0m` and FFmpeg, over WHIP and WHEP. The other two fill the routing table by hand |

**The Rust is tested** on [its recorded scripts](rattle/moq_webrtc/mir/cases.txt): it, Rattle's interpreter and moq-webrtc give the same answers in debug, release and AddressSanitizer. Miri takes [some](#which-cases-miri-runs). The proofs are for 64 bits alone, so there is no wasm32 or armv7.

**What isn't bounded here:** `str0m`'s own memory, the packets of the one video frame that was admitted, the inboxes, which are Rust's, and how often a publisher repeats a packet for free.

**What nothing compares with moq-webrtc:** `last_segment`, `fail_output`, `Groups`, `opus_end`, `is_opus_silence`, and how long `ready` says to wait. There they are part of `async` code. The lockstep leaves out credit and codecs.

What differs from moq-webrtc:

- **The caller does the cryptography.** It takes a session's password from `Mux::password`, checks the request with `str0m`, and passes the result as a `Signature`, which only counts for that password. For a STUN answer, it computes HMAC-SHA1 over `Unmapped::message`.
- The caller also passes in the time and random keys, and calls `close` when an inbox is gone, where moq looks at the channel.
- `register` refuses a name that a session has. moq replaces that session. Names are random there, so neither should happen.
- `offer_audio` refuses a second frame, where moq has an assertion.
- A new limit counts from when `set_cap` is called.
- The rate that a publisher is steered to is 9/10 of its limit in integers, and not in floats. They differ only above 2^49 bits per second.
- Not ported: the sockets, HTTP, and the wait for a late parameter set. The [media parsers](#media-parsers) turn length prefixes into start codes.

## HLS playlists

What [`moq-hls`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-hls/src/export) decides as it serves a broadcast: which segment each group is in, which segments and parts a playlist has, what it says, how it goes on when the publisher replaces the track or restarts, what a recording of it reads, what a request asks for and when it waits, and which renditions of other broadcasts belong to it. HTTP, storage and tasks stay in Rust, and so does cutting media into parts: the port is told of each part, and only its length.

- [`hls_grid`](rattle/hls_grid/src): the grid that all renditions of a broadcast cut at, and the segment that a group's timestamps give it
- [`hls_window`](rattle/hls_window/src): the segments that a playlist has, and those that a recording may still read
- [`hls_escape`](rattle/hls_escape/src), [`hls_playlist`](rattle/hls_playlist/src) and [`hls_mpd`](rattle/hls_mpd/src): text in URLs, quotes and XML, both HLS playlists, and the DASH manifest
- [`hls_rendition`](rattle/hls_rendition/src): the tracks that one playlist goes through. A linear `Claim` hands the numbers, the groups and the count of discontinuities from each to the next. A [`Recording`](rattle/hls_rendition/src/recording.rt) is a place in all of them
- [`hls_parts`](rattle/hls_parts/src): the parts of low-latency HLS, those of the segment that isn't complete too, and what a blocking reload gets. Only the last three target durations have parts
- [`sha256`](rattle/sha256/src): the hash that names a segment which a replacement cut short, **proven** to be [what FIPS 180-4 says](rattle/sha256/specs/Lib.antt). [`snek_key`](rattle/snek_key/src) uses it too
- [`hls_include`](rattle/hls_include/src/lib.rt): the broadcasts that a catalog includes, as they come, leave and change
- [`hls_export`](rattle/hls_export/src): all of them as one `Rendition`, and the `Counts` of discontinuities by name. This is the program that we translate. It also has what is between the renditions and a server, each in a file of its own:
  - what a request says: the [path](rattle/hls_export/src/route.rt), the [query](rattle/hls_export/src/query.rt) and the [range of bytes](rattle/hls_export/src/range.rt)
  - [`Offers`](rattle/hls_export/src/offer.rt): which renditions the multivariant playlist and the manifest have, and when a request for either waits

```rust
let mut it = hls_export::Rendition::new(source, depth, counts.join(name)); // `source` has the track, its config and its tag
it.group(start, pts, media, reach, size);  // or reach, end, stop, break_continuity, finish and fail
it.set_init(id, init);                     // of the source with this `id`, also once another replaced it
it.replace(next);                          // another track under the same playlist, or restart, retire and cut
let text = it.media_playlist(clock, query, None); // None until there is a segment, and the init segment of each
let (id, starts) = hls_export::groups(&it, tag, 7)?; // the source and its groups to fetch for the URL of segment 7

// The parts, once someone reads them. Tell it after each change of the above.
it.follow_parts(is_caught_up);             // has the parts follow the segments
for (id, _) in it.cutting() {              // those to cut, the one that isn't complete too, by a name that stays
    let (source, starts, is_whole) = hls_export::cut_groups(&it, id)?; // the groups to cut, and whether these are all
    it.part(id, duration, length, is_independent); // for each new part, and then finish_parts, or lose_parts
}
let (id, starts, served) = hls_export::part_groups(&it, tag, 7)?; // what to fetch for the URL of a part: Whole, SoFar or ButLast
let answer = it.reload(Some(hls_export::request(7, Some(2), epoch))); // Wait, Ready or TooFar, for `_HLS_msn=7&_HLS_part=2`
let text = it.media_playlist(clock, query, Some(LowLatency { hold_back, is_delta }));

// A recording, from the oldest segment that there is. It goes on through each track that comes.
let mut recording = it.record();
while let Found::Ready = it.next(&mut recording) { // else Pending, Lost if it was too slow, or how the last track ended: Done or Failed
    let row = hls_export::recorded(&it, &recording, clock)?; // its source, groups and times
    hls_export::emit(&mut recording);      // or skip, if the track no longer serves these groups
}
// It is complete at Done or Failed, but only once the catalog has dropped the rendition or ended. Until then it may name another track.
let ids = it.sources();                    // the sources that something may still be fetched from. Drop any other

// A request. `route` says the broadcast and the file: Master, Manifest, Media, Init or Segment.
let route = hls_export::route(path)?;
let wanted = hls_export::reload(query);    // Now, Invalid, or For the segment and part that `reload` above takes
let query = hls_export::child_query(query); // what the URLs in the answer get, without `_HLS_msn` and the like
let (id, starts, served) = it.fetch(run, tag, by)?; // for a segment's URL, and `awaits` says whether it may still come
let (first, last) = Range::parse(header)?.within(total)?; // or so_far, of a segment that still grows

// All renditions of a broadcast. The request for `master.m3u8` waits until `has_all`, that for `manifest.mpd` until `is_ready` and more.
let mut offers = Offers::new(catalog);
offers.add(Offer { kind, is_enabled, binding, standing: it.standing() }); // each, and `is_listed` says whether the playlist has it
let is_complete = offers.has_all(includes.counts());

// The broadcasts that the catalog includes.
let mut includes = Includes::new(is_named);
let names = includes.sync(listing);        // those to follow, for each catalog
includes.on(name, Event::Online { token, is_minted }); // or Offline, Refused and so on, or Offers a rendition with its `share`
let found = includes.look_up(name, token, key); // Wait, Refused, Ended, Unknown or Found
```

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the timestamps, the text and the order of calls | **Proven** by Rattle, for 64 bits. The standard library below it is only proven for x86-64 Linux |
| **A segment's number follows from timestamps alone.** The grid is [a function](rattle/hls_grid/specs/Lib.antt) of what it was told, and [`number`](rattle/hls_grid/specs/Lib.antt) of a group's start and end. A frame past the next line settles it as the group's end does | **Proven** |
| **Numbers rise without a hole**, with a gap for each segment that has no group. Only a skip of more than 256 leaves some out, and the 256 gaps that then follow fill a playlist ([`Numbers`](rattle/hls_grid/lemmas/Numbers.antt)). They start anew only if the timeline goes back, and never while no group starts before the frames of the last one ([`Streams`](rattle/hls_grid/lemmas/Streams.antt)) | **Proven**, for streams of any length, the second for a timeline's first 72 years |
| **A group is in at most one segment**, and they stay in the order that they came ([`Groups`](rattle/hls_grid/lemmas/Groups.antt)) | **Proven**, whatever the timestamps. That none is left out at the end of a track is **tested** |
| **Two edges agree.** One that came later lists, from the first segment on of which it has every group, what one that heard the whole stream lists at its end: the same numbers, groups and times ([`Edges`](rattle/hls_grid/lemmas/Edges.antt)) | **Proven** for streams of any length in those 72 years, if each group starts after the last one and its frames, and both edges hear the same from there on |
| No segment or gap is longer than two segment lengths, but for the last one of a track that ended ([`Durations`](rattle/hls_grid/lemmas/Durations.antt)) | **Proven** |
| **The window only moves forward.** It adds rows at the back and drops them at the front, or all of them if the timeline goes back, and has at most 256 ([`Pushes`](rattle/hls_window/specs/Lib.antt)) | **Proven**. How long it keeps a segment is **tested** |
| **Each URL in a playlist finds its segment.** A media playlist says the number of the window's first segment, its URLs are those of the numbers from there on, and `segment` gives the row of each. It leaves out no segment with media, only gaps at the end ([`ReadsRendition`](rattle/hls_export/specs/Lib.antt), [`Serves`](rattle/hls_export/specs/Lib.antt)) | **Proven**, by a [reader of playlists](rattle/hls_playlist/specs/Lib.antt) that the spec defines. A gap has a URL too. That it is marked `EXT-X-GAP`, and what the other tags say, is **tested** |
| **A viewer sees one stream when a track is replaced.** Over all tracks of a playlist, numbers rise, and a segment is marked as a discontinuity exactly where the count rises. If a track goes on after another config of itself, no group is in the rows of both ([`Precedes`](rattle/hls_rendition/specs/Lib.antt)) | **Proven**, for any number of replaced tracks. That the playlist says so with `EXT-X-DISCONTINUITY` and `EXT-X-MAP`, and that the old track still lists the segment that was open, is **tested** |
| No call changes the number, groups, times or URL of a segment. A URL finds at most one ([`KeepRows`](rattle/hls_rendition/specs/Lib.antt), [`Finds`](rattle/hls_rendition/specs/Lib.antt)) | **Proven**, of the segments that there are. As in moq-hls, numbers may start anew once the publisher restarted, and then each URL names the new run |
| [`groups`](rattle/hls_export/src/export.rt) names the source that the groups of a URL are to be fetched from, which may be one that was replaced since ([`Fetches`](rattle/hls_export/specs/Lib.antt)) | **Proven** |
| [`part_groups`](rattle/hls_export/src/export.rt) names the same for the URL of a part. That URL has all parts of a segment, or those so far while it isn't complete. If another track then cut the segment short, that is listed under another URL, and the old one still has all parts but the last ([`FetchesPart`](rattle/hls_export/specs/Lib.antt)) | **Proven**, and that it misses no listed segment, by its URL or by the one before a cut. That it finds the one that isn't complete is **tested** |
| **A count of discontinuities never goes down.** Over any number of calls, a later segment never has fewer than an earlier one, and has more if the publisher restarted in between ([`Counts`](rattle/hls_rendition/lemmas/Counts.antt)). A rendition that comes back under its old name goes on from that name's count, which stays while [a rendition has the name](rattle/hls_export/src/counts.rt) | **Proven**, up to 2^64 − 1. That the caller tells `Counts` of each rendition is up to it |
| Each segment in the DASH manifest starts where one of the newest track does. [`groups_at`](rattle/hls_export/src/export.rt) misses no segment with that start and tag, also once another track replaced its own ([`FetchesAt`](rattle/hls_export/specs/Lib.antt)) | **Proven** |
| A playlist that has `EXT-X-ENDLIST` gets no more segments, unless the catalog names another track for it | **Tested** only |
| **Each part belongs to one segment.** Its parts are kept under the segment's URL and first group, at most once for a number, and by a name that no other segment ever gets. The groups to cut are those of that segment ([`FetchesCut`](rattle/hls_export/specs/Lib.antt)), and a playlist has all of its parts or none, or those so far while it isn't complete ([`Lists`](rattle/hls_export/specs/Lib.antt), [`Shows`](rattle/hls_parts/specs/Lib.antt)) | **Proven**, of what is handed to the writer. That its lines say so is **tested**, and that the caller cuts those groups is up to it |
| **Parts only come at the end.** Over any number of calls, a segment keeps the parts that it had, and gets none once it has them all. Only one whose media is lost, or that has too many, loses them ([`Names`](rattle/hls_parts/lemmas/Names.antt)) | **Proven**, for as long as it has its name. That a listed segment keeps its name is **tested** |
| **A segment that isn't complete stays what it is.** Whatever the grid hears next, it keeps its number and its groups and may get more. What is listed next is its own: media with all of those groups, a gap if some went missing, or a reset ([`Opens`](rattle/hls_grid/lemmas/Opens.antt)). A playlist has its parts only if no group is missing at its start | **Proven**, for streams of any length. That is about the grid. That the row in the playlist then has those groups, or the first of them under a URL of its own if another track took over, is **tested** |
| A playlist with parts leaves out only gaps, and segments that still wait for theirs. One that isn't complete comes right after the last one listed ([`Shows`](rattle/hls_parts/specs/Lib.antt)) | **Proven** |
| **A reload gets what it asked for.** While more is to come, `Ready` says that the segment or part, or a later one, is there. `TooFar` says that it is after the next two segments, or after the next part. `Wait` says that it isn't there, that its init segment isn't, or that the parts have yet to catch up ([`Answers`](rattle/hls_parts/specs/Lib.antt)) | **Proven**, of the segments and parts as they last followed. When a request that names no segment waits, and that each wait ends, is **tested** |
| At most 257 segments have parts, each at most 65,536 ([`AreCuts`](rattle/hls_parts/specs/Lib.antt)) | **Proven** |
| **A recording gets each segment once and in order, over all tracks.** Whatever happens in between, it misses none with media without hearing `Lost`. Once the last track is over, it hears so after at most as many segments as there still are ([`Recorded`](rattle/hls_rendition/lemmas/Recorded.antt)) | **Proven**, until all segments were dropped 2^64 − 1 times. That it only hears `Lost` if media is gone is **tested** |
| **A slow recording holds nothing back.** Nothing but itself knows its place. At most 256 tracks that left the playlist stay, and none goes before the media after it would have pushed its last segment out of a single track's window ([`Forgets`](rattle/hls_rendition/specs/Lib.antt)) | **Proven**. That it then goes, and what `sources` says, is **tested** |
| **No text of a catalog gets out of its place**, whatever its bytes. A name in a URL is only unreserved characters and `%`. One in quotes has no quote and no control character. A playlist has no URL but those of its renditions, and a line that isn't one starts with `#`. In the manifest, each name stays in its attribute, and each `&` there starts one of XML's five references | **Proven**, for [every string](rattle/hls_escape/src/text.rt) and for the whole [multivariant playlist](rattle/hls_playlist/src/master.rt), [media playlist](rattle/hls_playlist/src/media.rt) and [manifest](rattle/hls_mpd/src/mpd.rt) |
| Names in one group of audio differ | **Tested** only |
| **A URL gets what it names.** [`fetch`](rattle/hls_export/src/rendition.rt) gives the source and the groups of the segment with that number or time, but only for the run that is under way. `None` says that there is no such segment, or that the URL is of another run ([`FetchesNamed`](rattle/hls_export/specs/Lib.antt)). Only one that isn't there, of this run, while more is to come, is waited for ([`Awaits`](rattle/hls_export/specs/Lib.antt)) | **Proven**. That each such request waits is **tested** |
| **What a request says** is what the spec reads in it. A path that `route` takes has the parts of [what it returns](rattle/hls_export/specs/Request.antt), each without its escapes. `reload` and `takes_delta` are functions of the first field of each name, and `child_query` keeps all other fields, in order | **Proven**. That `route` takes every path that it should is **tested** |
| **A range gives the bytes that it asks for** and no other, all of them, and for a segment that still grows none that depends on how much comes ([`Gives`](rattle/hls_export/specs/Request.antt)) | **Proven**. How the header is read is **tested** |
| **Which renditions a playlist has, and when a request for one waits**, are [equations](rattle/hls_export/specs/Offers.antt) over what is known of each. The manifest says that it is finished exactly if none of its renditions gets more | **Proven**. That moq-hls has the same equations is **tested** |
| **A request looks at no rendition of an include.** Whatever happened before, four [counts](rattle/hls_include/specs/Lib.antt) are those of a full look at all includes and their renditions, and `has_all` is given only these | **Proven** |
| What happens to an include changes no other. A new catalog keeps each that still refers to the same, starts the others anew, and drops the rest | **Proven**. What each event does to its own include is **tested** |
| All of it does the same as moq-hls | **Tested** by [`just parity hls_export`](parity/hls/src): 200,000 random scripts of each of eight kinds give the same bytes, with parts, reloads, recordings and requests among them. Of 14 mistakes that we planted, the rarest shows in one of 4,000 |
| So it does on live broadcasts | **Tested** by [`just hls-export-tests`](parity/hls/lockstep). It runs moq-hls's own 403 tests of all but its import, and 1,000 random broadcasts whose tracks are sparse, stall, go back, fail, are replaced, dropped and brought back, or change their picture's size, while the publisher restarts. The port follows each playlist through all of that. It gets each part that moq-hls cuts, and answers each reload. Playlists, manifests, URLs, the groups of each segment and the timeline were the same in all of 1,182,991 comparisons. Recordings aren't in these |
| It gives the same answers as moq-hls's server | **Tested** by the same command. Beside each of those broadcasts, moq-hls's own HTTP server gets random requests, with URLs from its playlists, some of them altered, and with queries and ranges. Of 47,299 answers, the port said each playlist, manifest, init segment, range and refusal, but for 941 of playlists that it had left, 219 where the track was replaced while the request waited, and 9 that only a timer ended. A segment's media isn't compared, only its groups |
| Its includes do the same | **Tested** by the same command, in moq-hls's own tests and on 1,000 more random broadcasts, whose includes come, leave, are taken over, refused, not announced or not routed, while their catalogs change. Of 39 mistakes that we planted, 13 of them in the port where its proof doesn't look, 4,000 broadcasts show all but one. That one takes a broadcast that fails before `moq-net` said that it may come, which it always says first |

**The Rust is tested** on [its recorded scripts](rattle/hls_export/mir/cases.txt), which Rattle's interpreter answers too: all give the same in debug, release and AddressSanitizer ([only built](#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](#which-cases-miri-runs). The interpreter also answers [a script](rattle/hls_export/src/listing.rt) of the includes, the offers and the names, which moq-hls has no such calls for. Of 239 mistakes in their translation, one for each boolean and constant, the answers or AddressSanitizer show all but 31, which only change when memory is freed. On those scripts it runs 0.50 times the instructions of moq-hls, by `just rs-bench hls_export`: from 0.16 times for those with parts to 0.96 for the grid alone. That is measured, scripts included, and not proven.

**What isn't here yet:** what moq-hls's driver decides: the order that its tasks run in, and when it is done. In the live broadcasts, the port left 151 of 4,110 playlists before their end: 42 because a replaced track of moq-hls set the part target, 31 because the publisher started another run after the catalog had failed, 33 because moq-hls may not read the track, 21 because it stopped before the track ended, 14 because of another rendition of the same name, and 10 because a test ended or emptied it by hand, nothing read it for a while, or the broadcast that its track is in closed first.

**What a server asks for.** With these crates it can say what each request that moq-hls answers gets. This is still up to the caller:

- HTTP: status codes, headers, and which failure of moq a refusal is
- storage: the media of the groups that `fetch` names, init segments, and cutting parts
- tasks and timers: following catalogs and tracks, telling the port of each change, waking the requests that wait, and how long one waits at most
- what `moq-net` knows: which broadcast a reference names, whether anything serves it, and whether this server may read it. The port is told so by `Binding` and `Event`
- how long segments are. Until the catalog says so or ends, each track in it is one of the `Offers`: enabled, open and live, with no segments
- what the catalog's reader checks. A label or a language that is only whitespace is none. hang refuses a catalog of over 1 MiB, or with over 256 renditions or 256 includes, and nothing follows the includes of an include. The port has no such limit of its own, so give it only catalogs that were read so
- two maximums. The `hold_back` of a playlist is the longest `part_target_so_far` of its rendition and those listed, and without a bitrate in the catalog, `bandwidth` is at least the highest `bit_rate` of a segment that was served

**What includes cost.** A broadcast decides what it includes, and each included one what renditions it has, so there may be 256 includes with 256 renditions each. moq-hls looks at an include's renditions again whenever one of them changes. The port only looks at the one that changed, and at each include once for a new catalog of the broadcast that includes them. In both, a multivariant playlist waits by the counts alone, and is then written from all that are listed. This is by reading, and not proven.

A few things differ from moq-hls:

- Times on the grid are nanoseconds in 128 bits, so none is out of range.
- A segment that starts more than 2^64 milliseconds after zero isn't in the DASH manifest. moq-hls cuts that number off. The same goes for a duration of more than 584 years.
- All of a playlist ends after 2^64 tracks.
- A playlist doesn't have `EXT-X-ENDLIST` while its last segment is still to come. If the catalog drops a rendition just after it replaced the track, moq-hls ends the playlist first and lists that segment after it, which no player sees. So our copy of it [waits for the older track](parity/hls/patch.sh).
- A recording has one place in all tracks, by segment number. moq-hls gives a cursor for each track, and its caller goes from one to the next, as moq-cli does. The two differ as follows:
  - Ours starts with the oldest segment that there is, also of a replaced track, and moq-hls's with the newest track's.
  - Ours goes on after a track that failed if another replaced it, as the playlist does. In moq-cli the whole recording fails.
  - If a track starts at a lower number than the last one ended at, ours hears `Lost`. That takes a failed track, a restart and a change of the picture's size at once. moq-cli goes on.
- A playlist counts its own discontinuities. In moq-hls, renditions of one name share a count, so a new one also counts what an old one that a recording still reads ran into.
- A segment has parts if none of its media was in the segment before it. moq-hls compares the two in different units and [skips that check](parity/hls/patch.sh) for most tracks, so our copy of it has that line changed.
- The index of parts follows only when it is told to, as moq-hls's task does. A replaced track of moq-hls goes on for a moment, and may still set the part target that its successor shares.
- A request that waits while the catalog replaces its track is answered for the newest one. In moq-hls it keeps the track that it found.
- Once the catalog failed, the port takes no other run of the publisher, so the segments that it still has keep their URLs. In moq-hls these get the name of the next run.
- If a track is in another broadcast and that one closes, moq-hls ends the playlist when something next asks for it. The port does so when it is told.
- A replaced track that listed nothing is let go at once. moq-hls does so when something reads the playlist, so whether its next track starts with a discontinuity can depend on that.

## Was it painful?

Less than we expected. Proving `sum` and compiling our Rattle tools both worked on the first try, and MIR maps to Rust almost line by line. What it cost:

- **The toolchain.** Anthropic publishes no compiler, and building it took 2 hours and 10 minutes on 24 cores. [Others got the same file](https://github.com/anthropics/rattle/issues/13), byte for byte. Each user then has to prove the standard library too. We did both once, and `just toolchain` downloads the result.
- **The sandbox.** This took the most fixing. Rattle's build expects an ordinary Linux, and Ubuntu's AppArmor lets only its own `bwrap` make a sandbox.
- **Generics.** Even `bytes.len()` is a call to a generic function, so the translator has to make an instance for each type, and work out which `impl` it uses.
- **The boundary.** Most of what a proof takes for granted isn't in the MIR, so `mirtext` takes it from what the compiler resolved, and only what that leaves out, such as a parameter's name, from the source.

## Proving a crate

[`snek`](snek) checks and proves crates. Each command has a short answer that starts with what failed, and `--json`:

```bash
just check moq_ietf --only object,hop # try the functions whose names start with `object` or `hop`, in seconds, which proves nothing
just lookup length append          # lemmas, specs and contracts of Rattle's libraries with these words in their names, and how to import each
just prove moq_wire                # prove a crate and all below it, by its name or its folder in rattle/
just prove --write moq_wire        # and keep its MIR, and rewrite the MIR's hash and the answers, as `just mir` does
just prove path/to/lib path/to/bin # other folders, first to last. src/, specs/ and proofs/, with no Bazel and no sudo
just prove --tests path/to/lib     # prove its #[test] functions with it, and run them
just prove --o3 path/to/bin        # prove it, and compile it as fast as Rattle can, to .tmp/proofs/NAME
just prove --unproved path/to/bin  # only compile it, to .tmp/proofs/NAME-unproved
just bench moq_wire --base main     # count its instructions in Rattle's own binary, beside another commit's
just bench --compare-rs            # count all of them beside the same programs from `snek rs` and rustc
just rs-bench                      # count each port's Rust through LLVM, beside what it was ported from
just rs-bench moq_wire --base main # beside another commit's port, and --wall takes CPU time
just rs-inspect slab --bench 160   # where that Rust spends its instructions, by the line of Rattle
just status                        # what is proven, tested, only tried or stale, without running anything
just explain moq_wire              # why each step ran the last time, and which input had changed
just prune --dry-run               # say what is old in the cache of proofs, or delete it without --dry-run
just migrate path/to/rust path/to/new --off feature=lab --dep path/to/lib # each --dep is a crate of native Rattle that it uses
just migrate path/to/rust path/to/new --rust # keep it in Rattle's dialect of Rust, and prove only that it is memory-safe
```

A failed `just check` prints each open goal. The first few have what is known there and the lines that would answer them, cut short for a whole crate and in full with `--only`, and the log that it names has the rest. A prefix that no function has gets those that someone may have meant, from the crate's compiled bodies.

`just lookup` reads the libraries that proofs get, without AnTT. It prints an import only for what a proof can name, so through modules that are all `pub`, and names the sections whose parameters a lemma takes first. `just test-prove` has AnTT take each import that it can print.

A program's proven MIR goes to `.tmp/proofs/NAME.mir`. `proven` is only ever Rattle's verdict on its own MIR: a trial says `trial`, Rattle's own binary passing its tests says `tested`, and what an edit made old says `stale`. What rests on contracts of [foreign code](#foreign-calls), or of functions that [a library only declares](#the-standing-in-rattle), says `conditional`, with the names of a program's axioms or of the crates that declare a library's, and never `proven`.

**A step runs once for all checkouts.** `~/.cache/snek` has what each step wrote, by the hash of all that it could read: the compiler, the standard library, the tools in the sandbox, the command and each input. So a comment proves only its own crate again, and a second checkout proves nothing. Only `snek` writes there, never a sandbox, and each run that proves, tries or compiles checks each file against its hash, once, before its first use. Steps start once the contracts below them are there, without waiting for proofs, but nothing is proven until all below it is.

**Runs share what they unpack.** The first run that needs a compressed file unpacks it to `~/.cache/snek/unpacked`, read-only, and each run links that copy into a folder of its own and then checks the linked file's hash. MIR that a run would write again byte for byte to `.tmp/proofs` stays the same file. Medians of three runs on a busy host, of `snek` as it was and as it is:

| | Bytes written | CPU time |
|---|---|---|
| `snek prove --check` of 52 programs, nothing changed | 1,265 MB to 25 MB | 12.5 s to 11.6 s |
| The same in two checkouts at once, together | 2,531 MB to 51 MB | 19.2 s to 17.5 s |
| `just prove slab` after an edit of it | 39 MB to 14 MB | no gain: 30 s, nearly all of it Rattle's |

What is left are the sources that a run reads, and its notes for `just status`. The very first run also writes the copies.

- **Ruled out, and tested**: a copy with another byte, or one that was cut off, by a crash for example, is never used. It is made again, or its step runs again if the compressed file is damaged too. A copy that someone deletes or replaces after a run's check changes nothing for that run, whose link is to the file that it checked.
- **Trusted**: that nobody writes into that file itself after the check. It is read-only, and no sandbox can write to it, but you can, and so can all that runs as you. That was so before too, but now all runs that go on share the file.

**`snek prove --check` of everything takes the last pass of the same files.** It keeps what a run said that passed in `~/.cache/snek/checked`, for a day, by the hash of all that decides it: the running `snek`, the toolchain and the sandbox, each file in `rattle/`, and what foreign code is built from. It reads all of those again each time, and never takes another host's pass. `--recheck` or `RATTLE2_NO_CACHE=1` checks each file in the cache again, as any edit does. A pass that is taken leaves `.tmp/proofs` as it was. When `SNEK_RUNNER` is set, `--check` runs the native decider every time instead of taking this Rust-only pass. Wall time, as the median of three runs in turn on a busy host with 32 threads, before and after:


| | Before | After |
|---|---|---|
| `snek prove --check`, nothing changed | 6.5 s | 0.31 s |
| The same with `--recheck` | 6.5 s | 2.4 s |
| `snek prove --check` after an edit of `thiserror`, whose proof takes 0.9 s of it | 7.2 s | 2.1 s |
| `snek fetch` with nothing to get | 0.45 s | 0.08 s |

**`just status` believes the times of a file.** It runs nothing, so it doesn't read again what a run wrote or read whole, if the file's device, inode, size, `mtime`, `ctime` and mode are as they were then. `~/.cache/snek/seen` has those of the objects in the cache, and `.tmp/snek/seen` those of the compiler and of a checkout's files. `just fetch` does the same with the MIR in `~/.cache/snek/mir`, whose bytes each use of it still checks.

- **Ruled out, and tested**: any write to a file, a chmod, or another file in its place has it read again, also if its size and `mtime` stay the same.
- **Trusted, by `status` alone**: that a file whose times didn't change has the bytes that it had. A disk that loses a bit shows only when a run reads that file, or in `rattle/snek.sh cache verify`, which reads all that the cache has. No proof goes by times: `just prove` and all that writes MIR check the hash.

| `snek status`, nothing changed, medians on a 32-core desktop, busy with other work | Before | Now |
|---|---|---|
| This repository, 215 crates | 52.2 s | 0.16 s |
| [500 crates](snek/scale.py) that a script makes up, 8,430 steps | 359 s, one run | 0.33 s |

**Light steps don't wait for heavy ones.** As many steps run at once as fit into the memory and the cores of five of the largest theorems, by [weights](snek/src/drive.rs) that we measured. With nothing proven yet, `moq_session` and `moq_mux_core` took 75 s before and 58 s with that, in two runs of each.

**The cache stays small.** A run that added to it deletes, at its end, what no run used for 30 days, and then, while more than 20 GB are left, first unpacked copies and then steps, from what was used longest ago. `SNEK_CACHE_DAYS` and `SNEK_CACHE_GB` change that, or `--cache-days` and `--cache-gb`. A day of heavy work adds about 1 GB, and copies of what later runs use of that, which are about 5 times as large. All that our tree needs today is 0.6 GB of copies, beside 3.7 GB of compressed files from some days of work. A run pins what it looks up or makes until it ends, however it does, so another run never deletes that, and the cache can be larger until then. What was deleted is only a miss: its step runs again. We **tested** this with runs and deletions side by side, and with a run that is killed.

| `moq_wire` and the 6 crates below it, on NixOS with 64 cores, busy with other work | |
|---|---|
| Our first driver, with nothing proven yet | 67 s |
| `snek`, with nothing proven yet | 28 s |
| Nothing changed, here or in a second checkout | 0.5 to 0.8 s |
| A trial of `moq_ietf`, the first and the second time | 17 s, 5 s |

These are single runs. The MIR had the same bytes each time.

`just toolchain` takes about 26 seconds, and then 4 GB of disk.

**What you trust.** Besides what Rattle trusts, a verdict from `just prove` trusts our scripts, in place of Bazel, and the machine that proved the standard library. That is [pinned by its hash](snek.toml), and `just stdlib` builds it again from source: Ubuntu and NixOS gave the same bytes. AnTT has accepted false statements from a stale cache, so every step of a proof starts without one. Only a trial keeps it, where no proof looks. You also trust whoever can write to your `~/.cache/snek`: a hash finds damage, not a lie. What `snek` decides, such as when to say `proven`, is [code without any I/O](snek/src/lib.rs), which we **tested** and didn't prove, though [a copy of its ledger in Rattle](#the-ledger-in-rattle) is, with [a check of its plans](#the-plan-in-rattle), [what it says of a crate](#the-standing-in-rattle) and [its schedule](#the-schedule-in-rattle): its [tests](snek/src/session/test.rs) let steps finish in any order, fail or lose their entry, and compare it with the plain rule. [Others](rattle/test.sh) run Rattle, and check that a false contract, a failed theorem below a finished crate and a damaged cache each leave nothing proven.

### The ledger in Rattle

[`snek_ledger`](rattle/snek_ledger) is the part of `snek` that says `proven`, in Rattle, and [`snek_key`](rattle/snek_key) makes the keys under which results are kept. **The Rust `snek` decides by default,** and [`snek_runner`](#the-runner-in-rattle), a program with all six, where `SNEK_RUNNER` names it.

**Six crates are all of that kernel:** `snek_key`, `snek_ledger`, [`snek_plan`](#the-plan-in-rattle), [`snek_schedule`](#the-schedule-in-rattle), [`snek_builds`](rattle/snek_builds), which has the commands of the steps that prove nothing, and [`snek_standing`](#the-standing-in-rattle), which uses the other five. What reads each `snek.toml`, makes the plan and shows open goals stays in Rust, and needn't be trusted for `proven` or `conditional`: a wrong plan shows nothing. So a new key in `snek.toml` changes no proof.

**What is proven** is [`a_verdict_finished`](rattle/snek_ledger/lemmas/Verdicts.antt). If the ledger answers `proven`, then for each step that the crate needs, some process finished with status 0 that had this step's compiler, standard library, sandbox, command and files. Its command was one of Rattle's that prove, without `--trial`. What it read was ours, or written by another such process, [and so on](rattle/snek_ledger/specs/Runs.antt) down to our own files. If a run had other inputs, then its text and the step's have the same SHA-256, and the theorem names both.

| It trusts | For |
|---|---|
| Whoever reports a run, and the cache | That a process with these inputs did finish with status 0, and wrote these files |
| Whoever hashes the files | The theorem is about their hashes |
| [The plan](snek/src/plan.rs) | Which steps a crate needs, and which files each reads. [`snek_plan`](#the-plan-in-rattle) checks that |
| Rattle | What its own verdict is worth |

**What is only tested** is that it says `proven` when it should: one that always said `unknown` would pass the proof. [One test](parity/tests/ledger/main.rs) gives the same random histories to the Rust and to [what `snek rs` makes of the Rattle](generated/snek_ledger), with steps that fail, finish out of turn, or were spoiled, such as by `--trial`. Every answer has to be the same. This found that the Rust said `conditional` of a foreign step that starts from a folder in no key, which it now refuses.

### The plan in Rattle

[`snek_plan`](rattle/snek_plan) checks a plan, and makes none. Given the crates of a claim, it builds [the steps of their proof](rattle/snek_plan/src/steps.rt) again, and says `proven` only if the ledger does and the plan has just those: the same commands, inputs, producers and outputs, with no checkout of Rattle's to see and no path twice. A library's claim also takes no crate that declares functions without a body, whose contracts nothing proves. A program's can, since its verdict refuses every axiom that it isn't told to take. Whoever made the plan needn't be trusted, so a mistake in what makes plans can't make it say `proven`. **The Rust still decides, and doesn't check this.**

**What is proven** is [`nothing_is_stale`](rattle/snek_plan/lemmas/Current.antt). If it says `proven`, then for each file under `src/`, `specs/`, `lemmas/` and `proofs/` of the crates, but for those that only a library's own program has, some process finished with status 0 that had that file with this hash, but for the ledger's one exception, two texts with the same SHA-256. Its command was that of the theorem or of the contracts, so an edited file, one that is missing from a step, or a trial never counts. A second theorem there, `nothing_else_is_read`, says that these steps read no other file of ours. Both rest on [what the steps of a proof are](rattle/snek_plan/specs/Plans.antt), which is a definition to read, and no theorem about Rattle.

| It trusts | For |
|---|---|
| Whoever reads the crates | Their files and hashes, what each uses, which files only its program has, and whether it declares a function without a body. [`snek_standing`](#the-standing-in-rattle) finds the last two in the files |
| Whoever names the logic | The names of the libraries that a proof may import, in their order |
| All that the ledger trusts, but for the plan | The same |

**What is only tested** is that those steps are the ones that `snek` runs. [Another test](parity/tests/plan/main.rs) spoils plans, crates and claims, and has `snek` make the plan again for the crates as they are then. The Rattle has to say what `snek` says, but `proven` only if the two plans are the same. An answer that isn't `proven` rests on the ledger alone, but for `conditional`, whose plan [`snek_standing`](#the-standing-in-rattle) checks. This found that the Rust called `specs/specs/It.antt` just `It.antt`, which no crate here has.

### The standing in Rattle

[`snek_standing`](rattle/snek_standing) says what is known of a crate: what a run shows, what of it may be `conditional` and on which axioms, and what the record of an earlier run adds. **The Rust [`ledger`](snek/src/ledger.rs) and [`explain`](snek/src/explain.rs) decide by default.**

**`conditional`** needs a plan that is a whole proof, as [`proven` does](#the-plan-in-rattle), of the crates and in the role that were asked for: a library, a program with foreign code of its own, or one that is added to an image. A plan that isn't is `Wrong`, which is never `unknown` or `stale`. For any plan and any history of runs:

| Theorem | If it says `conditional`, then |
|---|---|
| [`nothing_is_stale`](rattle/snek_standing/lemmas/Current.antt) | A process that finished read each file of the crates' proofs as it is now, and its command was that of a step of the proof |
| `the_list_is_its` | The list of axioms that the claim names was written by the verdict of this program, which may take those of its foreign crates, or those that were asked for, and no others |
| `the_image_is_current` | The program's own image was linked by the script that was asked for, from each source as it is now |

Each has the ledger's one exception, two texts with the same SHA-256.

**Names of axioms** come from that list, once its hash is the one that the verdict wrote. [`every_axiom`](rattle/snek_standing/lemmas/Axioms.antt) says that the name on each line of the form that Rattle prints is among them. That Rattle prints this form is what we read in its lists, and nothing proves it.

**What a crate is** comes from the bytes of its files, and never from who planned it:

| Theorem | It says |
|---|---|
| [`none_declared`](rattle/snek_standing/lemmas/Foreign.antt) | A source declares no function without a body exactly if each `extern` in it, also one in a comment, only starts a longer word |
| [`root_kept`, `named_kept`](rattle/snek_standing/lemmas/Named.antt) | In a crate that is a library too, neither the library's root nor a source that a file of the library names, by `mod` or by the file's name, is ever marked as only the program's |
| `outside_kept` | Nor is a file outside of `src/` |
| `string_hides_nothing`, `line_is_cut` | A string without a `\` in it, such as `"https://.."`, starts no comment, and a `//` hides just the rest of its line |

**An `extern "Rattle"` counts too.** A library's proof takes the contract of each such function as given, and no body may be able to keep it. So `c_abi_raw`, which only declares some, is `conditional`, and so is each library above it. A program that has a body for each is `proven`: its verdict takes no axiom, and fails if a body is missing.

**With `[c.imports]`, such a program is `conditional` too**, as `c_abi_models` is: [the library that C gets](#a-library-that-c-calls) calls C in the place of those bodies. Rattle's verdict on the MIR with them takes no axiom, and neither `snek_ledger` nor `snek_standing` knows of `[c]`. The Rust `snek` adds the condition, with the names of the functions, and `just mir` compares `imports.axioms` with their contracts.

A source is named if [the text says so outside of comments](rattle/snek_standing/lemmas/Named.antt), where [what a comment is](rattle/snek_standing/specs/Comments.antt) follows Rattle's own lexer: strings, raw strings and characters hide a `//`, and `/* */` nest. Both are definitions to read, and no theorem about that lexer or how Rattle finds modules. They take a clause for code too, so an odd `"` in an AnTT comment there can hide where a string starts. Too few marks are safe, as a file without one has to be in the proof, and with one too many the library doesn't compile.

**A record of an earlier run** is only words:

| Theorem | It says |
|---|---|
| [`never_makes_proven`, `never_makes_conditional`](rattle/snek_standing/lemmas/Records.antt) | If a crate is shown as either, then the plan of this run says so by itself, whatever the record has |
| `nothing_changed` | If no change is named, then the compiler, the command and every file are those of then, and none is gone |
| `none_is_left_out`, `each_is_one` | A new record has each step that the claim needs and whose inputs were there, and no other |

| It trusts | For |
|---|---|
| Whoever asks | The crates, their role and their foreign code, which it takes from what was asked for and never from the plan. That it hands over each file with its text, and passes on what `snek_standing` says of them |
| Whoever hashes the list of axioms | That the hash is that of this text |
| All that the plan's check trusts | The same |

**What is only tested** is that it says `conditional`, `stale` and each reason when it should. [A test](parity/tests/standing/main.rs) gives the same to both: every crate here in every mode that proves, random crates with foreign code whose plans, roles, claims and files are spoiled, several runs after another with damaged records, and damaged lists of axioms. It also compares what both say of the sources of every crate here, of 10,000 made-up crates, of `extern` before each byte, and of each start of up to five of the bytes that quotes and comments are made of. [Another](parity/tests/standing/liars.rs) has a planner that lies: it omits a file, says that only the program has it, swaps a hash, hides an `extern` from a library's claim, or puts a trial in place of a proof. Every step then passes, and the Rattle refuses each such plan. The first found that the Rust ended a line of such a list at `\r\n` too, which it no longer does. We planted 20 mistakes: 11 in the Rattle, 5 in it and its specification alike, and 4 in the Rust. The proof refused 12 of them, and the comparison saw the other 8. How a record is written to a file, and what `snek` prints of one, is still only in Rust.

### The runner in Rattle

[`snek_runner`](rattle/snek_runner) is an x86-64 program of [the six crates](#the-ledger-in-rattle), which decides in the place of the Rust. It is off by default. To use it:

```sh
just prove snek_runner
cp .tmp/proofs/snek_runner ~/snek_runner
SNEK_RUNNER=~/snek_runner just prove snek_plan
```

The Rust `snek` still reads each `snek.toml`, plans the steps, keeps the files of the cache and prints. It gives its plan to the runner, which believes none of it. The runner reads and hashes the crates, finds in their bytes which declare foreign code, checks each input of a step before the step reads it, starts each sandbox, hashes what comes out, writes and reads the receipts, and settles each claim. If the plan claims what its steps can't show, both exit with 2. The Rust still makes up its own mind, and `snek` stops if the two differ.

**What is proven** is all that [the plan's check](#the-plan-in-rattle), [the schedule](#the-schedule-in-rattle) and [the standing](#the-standing-in-rattle) say of their arguments, and that the runner's own code has no undefined behavior. Its verdict is `conditional` on [two axioms](rattle/snek_runner/snek_runner.verdict.axioms) about [its C](rattle/snek_runner/process.c), which starts a process and waits for it.

**What is only tested** is all that lies between those crates and the machine: that the runner hands them the files as they are and says what they answer, its sandbox, its receipts and that C.

| [`test_runner.sh`](rattle/test_runner.sh) | Has |
|---|---|
| [A planner that lies](snek/src/runner/test.rs) about crates that Rattle proves | It omits a file, says that only the program has it, swaps a hash, hides an `extern`, passes a trial off as a proof, or plans before an edit. The runner says `Wrong` each time, or that the step failed. A script to run outside of the sandbox that nobody asked for ends it before any step |
| `snek status --json` of every crate here | The same bytes from both |
| [The C](rattle/snek_runner/process_test.c) | Each part of both axioms that one process can try, with AddressSanitizer |

`just test-runner` also runs all of [`test.sh`](rattle/test.sh) and [`test_external.sh`](rattle/test_external.sh) with it.

| It trusts | For |
|---|---|
| Whoever asks | Which crates a claim is about, where they are, what each uses, and the `[foreign]` of a program. It takes these from the Rust, which reads them in each `snek.toml` |
| The Rust `snek` | That it prints what the runner said, and [adds the condition of `[c.imports]`](#the-standing-in-rattle) |
| The host | `bwrap`, `git`, what is in `/nix/store`, and the unpacked standard library, whose folder has its hash as its name. It does hash the compiler |
| The cache | That a receipt there is of a step that ran. A hash finds damage, not a lie |

**It is off by default because small runs are slower,** all with nothing to prove again. The native runner also reruns unchanged `--check` commands so it can verify the compiler and settle the plan:

| | Rust | `snek_runner` |
|---|---|---|
| `prove`, 1,863 steps | 2.0 to 2.2 s | 2.1 s |
| `prove snek_plan`, 19 steps | 0.13 s | 0.27 s |
| `status` | 0.21 s | 0.36 s |

Most of that is the SHA-256 of Rattle's compiler, 112 MB, which takes 0.2 s in Rattle. The Rust uses the CPU's instructions for it, which Rattle's library doesn't offer. [What is left](quest/m12/snek-native-rattle.md) is to make it the default.

### The schedule in Rattle

[`snek_schedule`](rattle/snek_schedule) says which step to look up in the cache or to run next, takes what came of it, and tells the ledger. It starts nothing itself. **The Rust [`Session`](snek/src/session.rs) decides by default.**

**What is proven** is about any plan that it takes, and any order in which steps end. [Its theorems](rattle/snek_schedule/lemmas/Runs.antt) are about [a run](rattle/snek_schedule/specs/Story.antt): the orders that it gave and the answers that it took. A crate has several steps, and all of this holds of each.

| Theorem | It says |
|---|---|
| `starts_once` | No step is started twice |
| `starts_after_all_below` | Before a step is started, each one below it, however far, passed or was found whole in the cache |
| `never_starts` | A step above one that failed is never started or even looked up |
| `is_reported` | Once the plan is over, such a step is `Blocked` |
| `none_is_forgotten` | Once the plan is over, a step whose files all came was found or ran to its end, unless nothing may run |
| `always_ends` | A run has at most four orders and answers for each step. And if `next` gives nothing while nothing is on its way, then the plan is over |

It says `Passed` only of a step that was told as passed, and `Reused` only of one that was told as whole, and the ledger then has it as done. It takes each answer that it waits for. Each step has a weight, and what runs at once never weighs more than the budget, where a step that weighs more than all of it runs alone. What the ledger proves of its history holds after each call too. An answer that it didn't ask for changes nothing, and it takes no plan in which a step reads from one that isn't before it, or whose budget is 0. The Rust believes such an answer, and would wait forever for such a plan. `snek` makes neither.

| It trusts | For |
|---|---|
| Whoever drives it | That each order is carried out and answered once. If a step never ends, then neither does the plan |
| Whoever ranks and weighs the steps | Only the order in which they start, and how many run at once |

**It looks at a step again only when something came of the last one that it waits for,** or when one of them never will. [What its counts and queues say](rattle/snek_schedule/specs/Marks.antt) of each step is part of what is proven, as `IsQueued`: none that could run is forgotten, and none that couldn't is among those to start.

**What is only tested** is which step goes first, that as many run at once as can, what may be reused, that a step which lacks an output isn't done, and that the ledger hears of one that is missing. [A test](parity/tests/schedule/main.rs) drives the Rust with random answers, tells the Rattle the same, and compares every order, how far each answer brings a step, and what the ledger has. It also gives the Rattle answers that nobody waits for. Steps weigh the same, or as much as chance says, and [a plain schedule](parity/tests/schedule/scan.rs) that looks at every step each time has to agree with both too. Five mistakes planted by hand in the translated Rust, such as a step that weighs nothing, each failed that test.

**How long all of this takes.** For 500 made-up crates, which need 6,532 steps with 162,364 inputs, and 1,000 claims that a crate is proven, `just snek-bench` gives these times, without what it takes to read the plan and the claims. The host was a Core Ultra 7 270K Plus, and each is the least of 15 runs, one with all of it less one with just the reading:

| What is decided | Rust of `mir2rs`, `opt-level = 1` | Rattle's own executable |
|---|---|---|
| [Ledger](#the-ledger-in-rattle) and [plan](#the-plan-in-rattle): every step is told, and every claim checked against its crates | 69 ms | 23 ms |
| Schedule: every step is ordered and told, none from the cache | 5 ms | 4 ms |
| **Both** | **74 ms** | **27 ms** |

Most of the first is the SHA-256 of each key and the comparison of each step with what its crate needs. A library that many crates use is compared once, as [what was seen of it is kept](rattle/snek_plan/src/memo.rt), and the proofs cover that too.

### How fast a crate is

`just bench` runs each function that a crate's `snek.toml` has as `interpreted`, over the inputs that Git has for the interpreter, in Rattle's own x86-64 binary at `-O3`. It fails unless each gives the interpreter's answers. The cost is what the whole process runs for one pass over them, without what it runs for none. `--json` has the same numbers.

- **It counts instructions**, in Valgrind's Callgrind, as `swole sim` does. So a busy host gives the same numbers, and only what changed is counted again. `--wall` takes the CPU time of all threads on this host instead, for user and system together, the least of ten. The time by the clock is only beside it, since more threads shorten that and save nothing.
- **`--base COMMIT`** builds that commit's sources the same way, with the Rattle that it pins, and shows each change.
- **`--compare-rs`** also builds the same programs with `snek rs` and rustc, at `-O3` with fat LTO. It prints a table for each compiler, and one line with the geometric mean of what native costs over what LLVM costs. Without it, no Rust is made or compiled.

With `--compare-rs`, Rattle's compiler runs 0.77 times the instructions of LLVM, over 131 functions of 33 crates. **That isn't 0.77 times the CPU time.** By `--wall`, the six of `varint` and `slab` take the same CPU time, where they run 0.81 times the instructions. All of this was counted before [`mir2rs` told LLVM](https://github.com/kixel-ai/rattle2/pull/192) that a pointer in a field isn't null, and not again since. The functions are those that test a port, so some of their work is to read a script and hash what came of it, and no user waits for that. A speed is measured, and never proven.

Rattle's binary finds the end of its stack with a system call that Valgrind doesn't know how to answer. So what is counted is a copy that first [writes to its stack](snek/src/bench.rs), which the run with no pass also does.

**`just rs-bench`** asks something else: what a port's Rust costs through LLVM, beside what it was ported from. `swole` counts both on the same recorded scripts, and `[[rs.benches]]` in the crate's `snek.toml` names the benchmarks. With `--base COMMIT`, the other side is the port of that commit, by its own benchmarks. What it counted of a commit, it never builds again. `--wall` takes CPU time, also of those that run threads. `RUSTFLAGS` reaches both sides, so `RUSTFLAGS=--cfg=mir2rs_scalar` leaves out the vectors. What is fast here needn't be in Rattle's own binary, nor the other way round.

**`just rs-inspect`** says where those instructions go. It is `swole inspect`, with the line of Rattle beside each line of generated Rust, as in `slab/mir.rs:2940 ← rattle/slab_store/src/store.rt:285`. With `--base COMMIT` it shows what changed since then. That works for benchmarks of ours alone, since `swole` can't build an original into its own checkout of the base. Nothing is guessed. `mir2rs` writes `mir.map` beside `mir.rs`, which says which statement of MIR each line is from. Rattle keeps no lines in its MIR, so [`rattle/lines`](rattle/lines/make.py) compiles the program again, with a compiler that writes a mark before each statement. A function has lines only if its MIR without the marks is exactly what was proven. That was so for all functions of all 32 programs. The rest says `no line of Rattle`, and names its function: the head and the end of a function, or what was made for a `#[derive]`. The marked program is only ever read, and nothing here is proven.

### What a count of instructions misses

Valgrind counts one instruction for each byte that `rep stosb` or `rep movsb` writes, where a processor counts one for all. glibc clears more than about 2 KiB that way, but copies up to about 8 KiB with plain vectors. So clearing 4 KiB counts as about 4,100 instructions, and copying it as about 400. When [`slab`](#slabs) stopped filling its new slabs by copies and took zeroed memory from the allocator, `datagrams` of [`moq_track`](#tracks) counted 15% more, and took 3% to 8% less CPU time in two runs. `write_send_ack` of [`kuic_buffer`](#quic-buffers) counted 37% to 51% more, and took 6% to 7% less in one. Measured alone on one core of a Core Ultra 7 270K Plus, once, by its own counters:

| A reused slab of | Filled by copies | Zeroed by the allocator |
|---|---:|---:|
| 256 B | 239 instructions, 8 ns | 142, 6 ns |
| 4 KiB | 939, 37 ns | 321, 38 ns |
| 64 KiB | 1,433, 880 ns | 391, 765 ns |
| 256 KiB | 2,795, 4.6 µs | 480, 3.5 µs |

If a count rises and `memset` or `memcpy` is why, look at `--wall` too.

### A crate's `snek.toml`

List the crates a library uses in `deps`. A crate with `src/main.rt` can also set `program-deps = ["record"]` for dependencies used only by its program. The program sees both lists. Its library tests and other crates using the library follow only `deps` at every level. Each dependency belongs in just one list.

`snek` finds the crates by these files, so a new one edits no shared list. A port also pins its commit in the [root's](snek.toml), unless it is there already. The file has what the crate uses, and `[rs]` if Rust is made of its MIR: [what Rust can call, what Rattle's interpreter runs, and where that Rust is tested](rattle/worker/snek.toml), and whether it [picks AVX2 as it runs](#avx2-and-fma-in-a-build-for-any-x86-64). An unknown key is an error, and so are proofs without the file. Keep to [the TOML that the reader in Rattle takes](#the-manifest-in-rattle), or `just ci` fails. The root's pins Rattle, its standard library and each commit that we ported from. A crate sees only what it names and what those use in turn, so an edit to any other makes no proof of it stale. Of one that is a program too, it sees only the library: a file that `lib.rt` doesn't reach is that program's own. `snek` doesn't complain if a crate uses one that it only has through another.

**`[c]` is for a program of which `just c` makes [a library that C calls](#a-library-that-c-calls)**, [such as `c_abi_models`](rattle/c_abi_models/snek.toml). It has the functions that C can call, what a crate below declares, each with its name in C, the C files that are part of the library, the names that [only its host has](#cpythons-rules-as-types), and the types that only C knows what is in. A program has only one of `[c]`, `[rs]` and `[foreign]`. Its MIR is kept, uploaded and fetched like that of `[rs]`.

**`[js]` is for a crate that is only a test of [`mir2wasmgc`](#straight-to-webassembly-gc)**, and [`collections`](rattle/collections/snek.toml) is the one there is. It has no `[rs]`, `[c]` or `[foreign]` beside it. Its `exports` have a function each, with its name in JavaScript, and `calls` names the function that prints a line for each call in `mir/calls.txt`. The exports of any other crate are those of its `[rs]`.

**`[foreign]` is for a program that calls [foreign code](#foreign-calls)**, [such as `native_ffi`](rattle/native_ffi/snek.toml). It names the script that links that code with what Rattle writes, all files that this comes from, the committed list of axioms, and the stack that the code gets. `just prove` then links the image, proves the program with it, and fails if the verdict took other axioms than the list has. Both are steps like any other, so they run only after an edit, and one of the code, the script, the list or a declaration makes the proof `stale`. That script runs outside of `snek`'s sandbox, so it could read a file that `[foreign]` doesn't name, and nobody would notice an edit of that one. For a program without a `snek.toml`, there are `--foreign`, `--image` and `--axiom`.

**`[oracle]` says what a crate is a port of.** `files` has each file of the original that we ported, with the hash of its contents, under the commit that it is from. `just drift` asks GitHub for `main`, and fails if one of them changed or is gone, or if GitHub doesn't answer. [`harness`](rattle/moq_wire/snek.toml) is the folder in `parity/` that calls both. `checkout` names the commit that it builds, and `ported` instead gets only the files that crates of ours port from those commits. `just parity` gets them into `.tmp`, checks the hash of each ported file, and runs the harness's `patch.sh`, for what no manifest can say, such as a module that makes something private public. Then both sides take `count` random inputs of each kind. `just record` has the original answer random inputs and those that we keep, and [picks the cases](#recorded-cases) from them. `answers` says which file has them, and stays as it was until all are there. What agrees is **tested**, and never proven.

**`[external.NAME]` in the root's `snek.toml` is for a crate of another repository**, so that a shared library has one owner and no copies. `deps` then takes its name like that of any crate:

```toml
[external.rbsp]
git = "https://github.com/moq-dev/kodecs"
rev = "17f1035e79815a7bc54e1acd9493c00362af6ce7" # All 40 digits: no branch, tag or shorter hash.
path = "rattle/rbsp"
```

- **It brings what it uses**: the crates beside it in that commit, and those that the `[external]` of that commit's root pins. Two crates of one name are refused, unless both are the same folder of the same commit.
- **`~/.cache/snek/git/COMMIT` has all files of a commit**, read-only. Only what proves or asks what is proven (`just prove`, `just mir`, `just status`) gets it. `just fetch` and a build of the Rust don't: they need the hash in `mir/rpkg.sha256`, and `just fetch` only checks that the MIR is of the pinned commits.
- **Each file is checked against the hash that the commit has for it whenever it is read**, and an edited one is refused. Rattle's sandbox has them as it has ours, by their contents, which are in the key of each step. `sources.sha256` lists them as `COMMIT:PATH`, which `git show` takes, with each `snek.toml` that decided what they use.
- **Proven or tested**: with the [pinned Rattle](snek.toml) of this repository, each of these crates is proven here again, for 64 bits, and no verdict of its owner counts. What reads the pins and gets the commits is Rust, which is only **tested**, [without Rattle](snek/src/external/test.rs) and [with it](rattle/test_external.sh) by `just test-external`.

**`snek rs` is the Rust/LLVM backend for bootstrapping**, beside Rattle's own compiler, whose binaries `just prove --executable` makes. `snek rs emit` writes the Rust that a build makes, which only tests check. Both call the [`mir2rs`](mir2rs/src/lib.rs) library, and nothing that proves does. So an edit to the translator makes tests run again, and never a proof. Another translator starts from [`rattle-ir`](rattle-ir/src/lib.rs), the library that reads [a crate's package](#the-package-of-a-crate) for `mir2rs`: it gives the syntax, the types with nothing generic left, their layouts, and the types in each signature. It writes no code.

**[`rattle_lower::mono`](rattle-lower/src/mono.rs) lowers a whole program once, and `mir2llvm` writes what it has.** It fills in every generic argument, finds which functions each table of a `dyn` leads to, and says where each function comes from: its MIR, the target's heap, the backend's runtime, C or a stand-in. Beside that are [what each function may do](rattle-lower/src/mono/effects.rs), such as wait, allocate or loop, and [what the crate exports](rattle-lower/src/export.rs). `snek ffi` and `snek inspect wide` read the first of those. Only a backend whose callers prove nothing asks which exports are safe for them, and `mir2llvm` does not. `mir2rs` still has all of this on its own. Rattle proves only the MIR that this starts from, and the lowering is **tested**.

### The package of a crate

What Rattle proved of a crate leaves the sandbox as one file of JSON, `<hash>.rpkg.zst`, with:

- `program`: its MIR, with each function and type in the order that `mirtext` reached them.
- `interface`: what each public item asks of a caller, with every type as the compiler resolved it, so nothing has to find what a name in the source stands for.
- `targets`: the `#![targets]` of each crate that is in it.
- `schema_version`: [`rattle-ir`](rattle-ir/src/pkg.rs) reads one version, and refuses any other, a field that it doesn't know and one that isn't there.
- `metadata`, which may be left out: only for diagnostics. It is the one place whose keys a reader doesn't have to know, so nothing that a proof or a safe caller relies on may be there. `mirtext` doesn't write it yet.

The same crate always gives the same bytes. The hash is of the JSON and not of the compressed file, so another zstd changes nothing. `snek inspect mir spike` prints the MIR as text, which [`mir2wasm`](#straight-to-webassembly) reads and [`shown.mir`](rattle/spike/mir/shown.mir) has some of. Rattle's own MIR is what is **proven**. `mirtext`, the package, its reader and that text are only **tested**: all that we translate from it answers as Rattle's interpreter does on the crate's inputs.

### A proven crate on crates.io

A crate of Rattle can be a package of Rust in the same folder: a `Cargo.toml` beside its `snek.toml`. Copy [`snek/tests/consumer`](snek/tests/consumer), whose [`build.rs`](snek/tests/consumer/build.rs) uses only `std` and needs no `[build-dependencies]`, and set the name. Have Git ignore `target/` and the Rust, with `**/src/generated/`, as `src/generated/` in the root's `.gitignore` would match only there.

| Where | What `build.rs` does | What it needs |
|---|---|---|
| A Git checkout | runs `snek rs emit`, with `--size` at `opt-level` `s` or `z` | `snek` on `PATH`, and the MIR from `snek fetch` |
| A published package | takes `src/generated`, which it has, and fails if that isn't of the `mir/rpkg.sha256` and `snek.toml` beside it | nothing: no `snek`, no `mir2rs` and no network |
| A checkout with `src/generated` | the same, and fails if the `snek` on `PATH` has another translator | a `snek` only for that last check |

**Rattle proved the MIR, for a 64-bit `core` and `alloc`.** `mir2rs`, `rustc` and the package are only **tested**, which the crate's docs and what is generated say too.

`snek rs emit` keeps the Rust in `~/.cache/snek/rs`, by the hash of the MIR, the crate's `snek.toml`, the translator, `--size` and each `--export`. So the same again needs no MIR, also after an edit of the rest of `snek`. `snek rs translator-digest` prints the hash of that translator, which is of the sources of `mir2rs` and `rattle-ir`. That may have a tenth of `--cache-gb`, and `snek cache prune` tidies it too. Cargo runs `build.rs` again once the `snek` that it found on `PATH` changes. With a `build.rs` from before it did that, or another `PATH`, run `cargo clean -p CRATE`.

A release takes three steps:

```bash
snek rs materialize CRATE     # writes src/generated
snek rs verify-package CRATE  # packs it, then checks and tests that offline, with no snek on PATH and an empty cache
cargo publish --allow-dirty   # or `release-plz release`, with `publish_allow_dirty = true`
```

- **Delete `src/generated` after a local try.** While it is there, a build takes it. It fails once `mir/rpkg.sha256`, `snek.toml` or the translator of the `snek` on `PATH` is another one, but an edit of a `.rt` alone changes none of these.
- **A published package never asks the `snek` on `PATH`**, as whoever builds it can't write its Rust again. Its `build.rs` knows it by the `Cargo.toml.orig` that Cargo adds, so `cargo publish` doesn't check the translator either: `verify-package` does.
- **`verify-package` refuses** Rust that isn't of the committed MIR, a package that lacks the Rust or what was proven (`.rt`, `specs/`, `proofs/`, `mir/rpkg.sha256`), any other file of `mir/`, and more than the 10 MiB that crates.io takes. `--offline` binds only Cargo: nothing stops a build script from using the network.
- **The published Rust is always the one for speed**, as a package can't have both. `opt-level = "s"` still works there, and gives a larger program than in a checkout.
- **release-plz** needs `materialize` only before `release-plz release`. `release-plz update` and `release-pr` copy the repository without what Git ignores, so to them each package differs from the published one. They then take only the commits since the release's tag, so keep `git_tag_enable` on. We read that in [its source](https://github.com/release-plz/release-plz/blob/d83d34eb6021baaffb11851f20b1a1ad244f39b6/crates/release_plz_core/src/command/update/updater.rs#L734), and didn't run it.
- **A new version makes no MIR stale.** `sources.sha256` has no `Cargo.toml`, `Cargo.lock` or `.rs` of a crate. It has all else that Git knows there, such as data in `tests/`.

[A test](snek/tests/consumer.rs) does all but publish, with a package of each of these. In the checkout and in the package, it gives the answers of Rattle's interpreter on all recorded inputs:

| Package | `.crate` |
|---|---:|
| `kodecs_h265` | 321 KiB |
| `moq_auth` | 294 KiB |

### MIR for hosts without Rattle

Git has the SHA-256 hash of [each crate's package](#the-package-of-a-crate), and `~/.cache/snek/mir` has the package itself. [Beside it](rattle/spike/mir/rpkg.sha256) are the hashes of the answers and the sources that came with that MIR, so files of two proofs, which a merge can leave side by side, are refused on every host and by every build. On x86-64 Linux, `just ci` proves what changed and fails if a hash or an answer differs from what Git has. `just mir` writes these files, for a named crate also those of each program that uses it and has the MIR of other sources, and `just upload` or `just mir --upload` uploads the package to `https://mir.moq.dev` (`SNEK_R2_ENDPOINT`, `SNEK_R2_BUCKET`, `SNEK_R2_ACCESS_KEY_ID`, and `SNEK_R2_SECRET_ACCESS_KEY`), where nothing is ever replaced. That is a normal part of a push, and as public as the branch: only a maintainer can delete it. `just ci` there also fails if the store lacks it. [The lines of a crate for a debugger](#lines-for-a-debugger) go the same way.

Any other host gets the MIR with `just fetch`, which `just ci` runs, and refuses bytes with another hash and sources that changed since. It can then test the Rust, but nothing is `proven` there. A plain `cargo build` never uses the network: without the MIR, it fails and names these commands. Comparing against a pre-cutover commit (`--base`) reuses the current checkout's `mir_url`, so packages older than the backfilled set must be cached locally.

**It is quick enough to run before every push.** What `snek prove --check` of 30 programs costs, in seconds of CPU time, once each on an x86-64 host with other work:

| What changed | CPU time | Steps that ran, of 669 |
|---|---:|---:|
| nothing | 9 s | 0 |
| a comment in `kio` | 17 s | 12 |
| a comment at the top of two files of `moq_wire` | 54 s | 5 |
| one line of `moq_wire` | 198 s | 3 |

With an empty cache, all 415 steps of 27 programs once took 4 min 21 s on `azure-x64`, with 64 cores and a load of 100 to 160 from other work.

The interpreter costs the most, so each function that it runs is a step of its own, which sees only [the MIR that the function reaches](rattle/interpret.sh). It answers again only when that, its inputs or the interpreter changes.

`just migrate` does the mechanical part of turning Rust into native Rattle. It resolves each `cfg`, drops tests, lints, debug assertions and `?Sized`, derives `Drop`, and then follows Rattle's errors to add `Drop` bounds and to write out what a lossy `as` does. A bound goes to a type parameter, its associated type or an `impl Trait`, and only where one place can be meant. The rest it leaves to you, and names, with each file that only tests used. Those tests still check the original Rust, not what it writes. For a stack of crates, migrate the lowest first, and pass those that a crate uses with `--dep`, in that order. [Its test](rattle/test_migrate.sh) does so with two small ones. Nothing it writes is proven until `just prove` passes. We compare its integer casts with Rust's, but not those from or to floats. 

**With `--rust`, it only strips the crate, and keeps the rest in Rattle's dialect of Rust.** That is [the way to start a port](rattle/GUIDE.md#port-in-the-dialect-of-rust-first): most files are proven memory-safe as they are, and may still panic. [moq-net's priority queue](#priority-queue) started that way, and now never panics. [`thiserror`](rattle/thiserror/src/lib.rt) takes the attributes of the crate of that name, and [its tests](rattle/thiserror/src/test.rt) are what that shows.

`just migrate` is adapted from [ts-rattle](https://github.com/pingdotgg/ts-rattle) ([MIT](migrate/LICENSE)).

### In another repository

`snek` is one executable with all of our scripts and programs in it, so a repository needs only crates and a `snek.toml` at its root:

```toml
repository = "moq-dev/kodecs"
mir_url = "https://mir.moq.dev" # public MIR, line maps and stdlib
# crates_dir = "rattle"         # the folder with the crates, each with a snek.toml of its own
# skipped = ["old"]             # folders in that with proofs that `snek` leaves alone, without which it refuses proofs with no snek.toml
```

- **Public downloads** use `curl` over HTTPS from `mir_url`. `snek fetch`, `snek toolchain` and `snek upload --check` need no GitHub login. Each MIR and line map is named by its SHA-256 before compression. The stdlib pin hashes the compressed archive.
- **Publishing** checks public availability at `mir_url` with HEAD and creates missing keys in Cloudflare R2 using curl's `--aws-sigv4`. Set `SNEK_R2_ENDPOINT` to the HTTPS S3 endpoint, `SNEK_R2_BUCKET` to the bucket behind the public URL, and supply `SNEK_R2_ACCESS_KEY_ID` and `SNEK_R2_SECRET_ACCESS_KEY` only for writing.
- **The pinned Rattle** is the one of this `snek`, as `mirtext` compiles with no other. `snek toolchain` gets `stdlib-<sha256>.tar.zst` from `mir_url` and checks each hash. A `[rattle]` in that file takes its place. Either way it is in each `sources.sha256`, so with a `snek` of another pin the MIR that Git has is of other sources, and `prove --check` and `fetch` say so.
- **`record`** comes with `snek`, for each crate that has it in its `deps`. So do `ffi_runtime` and the `ffi_free`, `ffi_parked` and `history` around it for `snek ffi`, with `cpython`, `cpython_glue`, `cpython_raw` and `cpython_values` for Python, which go to `.tmp/snek/runtime`. A repository's own goes first, and so does an `[external.record]`. A crate that you pin by `[external]` and whose repository has no `record` shares yours, or else the one of `snek`. If its repository has one, and yours use that of `snek`, `snek` says what to pin. Those of `snek` for `snek ffi` refuse one of the others that isn't.
- **`snek ffi CRATE --lang c`** writes the C functions as Rattle to `rattle/CRATE_c`, as here. `snek prove --write CRATE_c` proves them, with the runtime, and `snek c CRATE_c` makes the library. That needs LLVM's `clang`, `opt` and their like on `PATH`, which no `snek` brings: `nix develop github:kixel-ai/rattle2#llvm` has them.
- **`snek ffi CRATE --lang python`** writes the extension as Rattle to `rattle/CRATE_py` and `rattle/CRATE_pyraw`, and the package to `.tmp/ffi/CRATE/python`. `snek prove --write CRATE_py` proves it, and `snek c CRATE_py --python abi3` makes the extension.
- **`mir/cases.txt`** has the inputs that the interpreter runs, with a line `FUNCTION INPUT` for each. `snek record` picks them only in this repository, so write them by hand: `snek prove --write` adds the answers.
- **Git should ignore `.tmp/`**, where `snek` writes.
- **`rattle/** -text` in `.gitattributes`** keeps Git for Windows from changing line endings, as `snek` hashes the files as they are. Without it, `fetch` there takes all MIR for that of other sources.

| Where | How to get it | What it does |
| --- | --- | --- |
| x86-64 Linux with Nix | `packages.x86_64-linux.snek` of this flake, which has the /usr that Rattle runs on and `bubblewrap` | All |
| Other hosts with Nix | the same package for them | `fetch`, `rs`, `ffi`, `drift` and `status`. It refuses `prove` and `check` |
| Without Nix | `snek-PLATFORM.tar.gz` of a [release](https://github.com/kixel-ai/rattle2/releases) `snek-v*`, for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin` and `x86_64-windows` | The same. On x86-64 Linux it also proves if there is Nix to build that /usr, or if `SNEK_RATTLE_ROOT` says where Nix's store has it |

What it bundles is an input of each step that sees it, so another `snek` proves a crate again only if that changed. [`standalone.sh`](snek/tests/standalone.sh) tests all this in a new repository, and `just ci` runs it. [`release.yml`](.github/workflows/release.yml) runs it with each archive on its own platform before it publishes any.

### Why we don't fork Rattle

We tried a [fork](https://github.com/kixel-ai/rattle/compare/main...perf) with the performance fixes of 13 pull requests that Anthropic hasn't merged. It proved the same crates and gave the same MIR, but took 1 to 9% more CPU time, on a host busy with other work, so some of that may be noise:

| CPU time | Anthropic's | Fork |
|---|---|---|
| `spike` | 11.6 s | 12.6 s |
| `wait` and `wait_race` | 40.1 s | 40.5 s |
| `paths` | 9.7 s | 10.1 s |
| `kongest` | 76.2 s | 77.1 s |
| The standard library | 2139 s | 2187 s |

These are medians of 5 rounds with nothing proven yet, but one run for the standard library. After an edit of the last crate, it took 3 to 5% more. Most of the time goes to AnTT, which none of the 13 changes. So we dropped it, and trust one compiler instead of two. A faster `just prove` has to come from AnTT, or from giving it less to check.

## Development

```bash
nix develop --command just ci   # every check, which on x86-64 Linux proves with Rattle what changed
just toolchain                  # download the pinned Rattle and its proven standard library, 450 MB
just wait                       # prove rattle/wait, and run it
just hls                        # prove rattle/hls, and run it
just ffi-measure                # measure what TypeScript and Python cost: the .wasm's size, calls, copies and times
just ffi-bench                  # time the same calls from Rust
just snek-ffi-python            # test the Python that `snek ffi` writes, or name some crates and tests
just snek-ffi-python-measure    # time the same calls through that and through rust2's Python, and count copies
just ffi-js                     # compare the same calls with moq's own TypeScript, and list how that differs (needs the network)
just fanout                     # prove rattle/fanout, and run it
just native-ffi                 # prove rattle/native_ffi, given its axioms, and run it
just native-ffi-bench bench     # time calls between Rattle and foreign code beside Rust alone, or count instructions (sim)
just lockdown                   # prove rattle/lockdown, and let Linux refuse what its probe tries after it
just native-relay               # prove rattle/native_relay, compile it at -O3, and test it over loopback
just native-relay-bench         # compare its instructions and time for each frame with the same cores through mir2rs and rustc
just cancellation-sim           # prove rattle/cancellation, compare its two receivers, and count the instructions of each
just relay-test                 # test groups of many frames in moq's relay with either design in it
just relay-process              # count a real moq-relay's instructions for each frame with each, over QUIC, 20 minutes
just snek-bench                 # time what snek's kernel in Rattle decides of 500 crates
just thread-costs               # count what it costs to wake, to reply, to share and to keep something for each thread
just worker-measure heap 2048   # print what an engine per worker and moq's shared track hold, or how old messages get (latency 50 1 2048)
just kongest                    # prove rattle/kongest, and compare it with moq's
just flate-native               # count the DEFLATE codec's instructions and cycles through mir2rs and as Rattle compiles it at -O3
just drift                      # list what changed in moq and kodecs since we ported it, or since we ported some crates
just mir                        # prove what we ship as Rust again, keep its MIR, and rewrite the MIR's hashes and the answers (or name a crate, to do that for it and for each program on it whose MIR is older: just mir kio. `--upload` uploads it too)
just upload                     # upload the MIR that this host proved, for hosts without Rattle
just fetch                      # get the MIR that this host lacks
just parity moq_wire            # compare a port with what it was ported from, on random inputs, or all of them without a name
just record moq_wire            # pick a crate's cases again, and record what the original answers to them, for `just mir` and `just ci` to compare with
just size                       # compare how many bytes the translated crates and those they port add to a wasm32 program
just msf-js                     # list where moq's own Rust and TypeScript differ on random MSF catalogs (needs the network)
just track-js                   # give moq's own TypeScript the scripts of a track, beside moq-net (needs the network)
just json-js                    # list where moq's own Rust and TypeScript send other frames of the same values (needs the network)
just kodecs-syntax-streams      # compare the H.264 parser with kodecs' own on ITU-T's conformance streams
just h264-cabac release         # test the CABAC engine inside kodecs-h264, with all conformance streams (debug, release or asan)
just opus-range release         # test the range decoder inside kodecs-opus (debug, release or asan), or count its instructions (sim)
just route-algebra              # translate the rule and cases of kixel-net's Agda proof again, which `just prove` checks
just mux-tests                  # run moq-mux's own jitter tests with the port beside the real buffer
just webrtc-lockstep            # run moq-webrtc's own tests with the port beside it, handshakes included
just hls-export-tests           # run moq-hls's own tests and random broadcasts with the port beside each rendition
just moq lockstep debug         # run moq's own tests on the translated kongest, or compare its instructions (just moq count kuic)
just comb release               # test the comb filter inside kodecs-opus (debug, release or asan), or time it (sim or bench)
just rs spike                   # write the Rust that a crate's build makes to .tmp/generated/spike, to read it
just js moq_auth moq_route      # compile one web package in .tmp/js
just gc-bench                   # compare the WebAssembly GC of mir2wasmgc with mir2rs's and with moq/js (web: MoQ's loops through streams and WebCodecs)
just mir2wasm                   # prove the compiler to WebAssembly, and rewrite and test its modules
just mir2wasm-bench             # compare it with mir2rs, rustc and LLVM
just llvm                       # compare the objects of mir2llvm with Rattle's interpreter
nix develop .#tv --command cargo run -p mir2llvm-tv # check each function that mir2llvm writes against its MIR, with Z3 and Bitwuzla
just c c_abi_models             # make a shared and a static library that C calls, of proven MIR and with no Rust. `--target all` makes it for each platform, and `--debug` writes what debuggers need
just lines c_abi_models         # write where each statement of its MIR is in the source, for `--debug`. Only on x86-64 Linux
just platforms                  # run C programs with it on each platform that this host has
just android                    # run them on Android in the SDK's emulator, a download of some GB
just c cpython_models           # do that for a library that CPython loads
just llvm-bench run             # compare its code with mir2rs's and Rattle's, or with `compile`, its builds
just first-programs             # translate Rattle's first programs, and compare what they print
just mir2rs-corpus              # run Rattle's own tests and random programs through mir2rs, and compare them with its interpreter
just mir2rs-third-party         # do the same with programs that others wrote, from GitHub
just third-party-prove          # prove those programs, with no axiom
just third-party-tests          # run their own tests on the proven executables
just crypto-check               # compare their cryptography with Wycheproof, rind, aws-lc and rustls
just crypto-bench               # time it against rind and aws-lc
just test                       # test the Rust of all crates on each target that this host runs
just test slab --target asan    # do that for one crate on one target
just miri                       # look for undefined behavior and leaks with Miri, in each crate that didn't pass before
just miri -E 'package(slab)'    # do that for one crate or for tests by name, whatever passed before
just test-prove                 # test `snek` on true and false contracts, and with a damaged cache
just test-external              # test it on a crate that uses those of other repositories
just stdlib                     # prove the standard library from source instead, which takes minutes
just stdlib32                   # see what fails of it for pointers of 32 bits
just stdlib32-programs spike    # print which functions of a program are proved only for 64 bits
just bootstrap                  # build the compiler from source instead, which takes hours
just on azure-x64 bootstrap     # run one on a copy on another host, where its results stay
```

Rattle is [pinned](snek.toml) to one commit, and only ever runs in a sandbox that can't see your home directory: [`snek`'s](snek/src/sandbox.rs) for each step of a proof, and [our scripts'](rattle/sandbox.sh) for the rest. It stays in `~/.cache/rattle2`.
