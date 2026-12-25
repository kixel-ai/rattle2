# Developing rattle2

## Was it painful?

Less than we expected. Proving `sum` and compiling our Rattle tools both worked on the first try, and MIR maps to Rust almost line by line. What it cost:

- **The toolchain.** Anthropic publishes no compiler, and building it took 2 hours and 10 minutes on 24 cores. [Others got the same file](https://github.com/anthropics/rattle/issues/13), byte for byte. Each user then has to prove the standard library too. We did both once, and `just toolchain` downloads the result.
- **The sandbox.** This took the most fixing. Rattle's build expects an ordinary Linux, and Ubuntu's AppArmor lets only its own `bwrap` make a sandbox.
- **Generics.** Even `bytes.len()` is a call to a generic function, so the translator has to make an instance for each type, and work out which `impl` it uses.
- **The boundary.** Most of what a proof takes for granted isn't in the MIR, so `mirtext` takes it from what the compiler resolved, and only what that leaves out, such as a parameter's name, from the source.

## Development

```bash
nix develop --command just ci   # every check, which on x86-64 Linux proves with Rattle what changed
just toolchain                  # download the pinned Rattle and its proven standard library, 450 MB (needs `gh auth login`)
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
just record moq_wire            # record what the original answers again, for `just ci` to compare with
just size                       # compare how many bytes the translated crates and those they port add to a wasm32 program
just msf-js                     # list where moq's own Rust and TypeScript differ on random MSF catalogs (needs the network)
just track-js                   # give moq's own TypeScript the scripts of a track, beside moq-net (needs the network)
just json-js                    # list where moq's own Rust and TypeScript send other frames of the same values (needs the network)
just kodecs-syntax-streams      # compare the H.264 parser with kodecs' own on ITU-T's conformance streams
just opus-range release         # test the range decoder inside kodecs-opus (debug, release or asan), or count its instructions (sim)
just route-algebra              # translate the rule and cases of kixel-net's Agda proof again, which `just prove` checks
just mux-tests                  # run moq-mux's own jitter tests with the port beside the real buffer
just webrtc-lockstep            # run moq-webrtc's own tests with the port beside it, handshakes included
just hls-export-tests           # run moq-hls's own tests and random broadcasts with the port beside each rendition
just moq lockstep debug         # run moq's own tests on the translated kongest, or compare its instructions (just moq count kuic)
just comb release               # test the comb filter inside kodecs-opus (debug, release or asan), or time it (sim or bench)
just docs                       # write what the root README.md has of the other pages, and check every link
just rs spike                   # write the Rust that a crate's build makes to .tmp/generated/spike, to read it
just js spike                   # write the TypeScript of a crate to .tmp/typescript/spike, with js_std beside it (--debug adds checks)
just js-bench                   # compare that with the WebAssembly of mir2rs and with moq's own JavaScript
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
just miri-cases kongest kongest_cases  # choose again which recorded cases Miri runs of a test, once its answers changed
just test-prove                 # test `snek` on true and false contracts, and with a damaged cache
just test-external              # test it on a crate that uses those of other repositories
just stdlib                     # prove the standard library from source instead, which takes minutes
just stdlib32                   # see what fails of it for pointers of 32 bits
just stdlib32-programs spike    # print which functions of a program are proved only for 64 bits
just bootstrap                  # build the compiler from source instead, which takes hours
just on azure-x64 bootstrap     # run one on a copy on another host, where its results stay
```

Rattle is [pinned](../snek.toml) to one commit, and only ever runs in a sandbox that can't see your home directory: [`snek`'s](../snek/src/sandbox.rs) for each step of a proof, and [our scripts'](../rattle/sandbox.sh) for the rest. It stays in `~/.cache/rattle2`.
