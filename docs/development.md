# Developing snek

## Toolchain and staging

- **Pinned compiler and stdlib:** Rattle is [pinned](../snek.toml) to one commit. `just toolchain` downloads the prebuilt compiler and proven standard library bundle into `~/.cache/snek/rattle` (building from source took 2h 10m on 24 cores; [others reproduced it byte for byte](https://github.com/anthropics/rattle/issues/13)). On ARM64 Linux and ARM64 macOS, [`mir2llvm` builds the compiler](proving.md#the-arm64-bundle).
- **Staging:** For trusted proof steps, [`snek`](../snek/src/sandbox.rs) runs the pinned compiler in a fresh relative staging directory with read-only declared inputs and a cleared environment. This catches missing relative dependencies and prevents store mutation; it is not an OS mount namespace (deliberate absolute host reads and network access stay outside this boundary). [`rattle/sandbox.sh`](../rattle/sandbox.sh) keeps networkless `bwrap` for untrusted third-party corpora and a separate Nix root for compiler/stdlib builds.
- **Lowering:** `mirtext` extracts MIR plus compiler-resolved signatures into a `.rpkg.zst` package, [`rattle-lower`](../rattle-lower) monomorphizes generics and tables once, and `mir2rs`, `mir2llvm`, and `snek ffi` emit target code from that lowered IR.

## Development

Run `just` with no arguments to list all recipes with full descriptions (defined in [`just/`](../just)).

### Core and proving

```bash
nix develop --command just ci   # run diff-scoped gate checks (proves changed crates on x86-64/ARM64 Linux and ARM64 macOS)
nix develop --command just ci --all # run the full gate sweep
nix develop --command just ci-release # run the gate and nightly checks on this host
just fix                        # update quest paths, then format all files checked by `just ci`
just fmt-check                  # check formatting without modifying files
just quest-paths                # regenerate quest.toml paths and inputs
scripts/quest_paths.py --check  # verify committed quest paths without writing
just fmt-rattle [--check] [PATH...] # format the .rt and .antt files changed since origin/main, or named files, folders, and crates (opt-in; no gate)
just docs                       # regenerate docs/catalog.md and root README index, check all links; `just ci` also compares proven rows with `snek status`
just site                       # serve the website in site/public, which has no build step
just deploy-site                # check its links, and publish it to snek.kixel.me (needs CLOUDFLARE_API_TOKEN). site.yml does this when site/ changes on `main`
just toolchain                  # download pinned Rattle + stdlib and bootstrap the runner on each proving host
just check moq_wire             # fast trial of proofs in seconds (`--only fn1,fn2` for specific functions; proves nothing)
just check-changed              # trial crates changed relative to origin/main
just lookup length append       # find lemmas, specs, and contracts in pinned Rattle libraries
just prove moq_wire             # prove a crate and its dependencies (writes .tmp/proofs/NAME.mir for programs)
just prove-changed              # prove crates changed relative to origin/main
just status                     # report crate standings after toolchain setup without running proofs
just explain moq_wire           # explain why each step of a crate ran or was reused
just prune --dry-run            # inspect or prune old entries in ~/.cache/snek
just migrate FROM TO            # mechanically migrate Rust crate FROM to native Rattle TO (`--rust` for Rust dialect)
just mir                        # prove the translated programs whose mir/ is stale, missing or in conflict, and write it again (`--upload` also uploads)
just mir CRATE                  # prove CRATE and the stale programs that use it, and write their mir/ again
just lines c_abi_models         # generate source line maps for `just c --debug` (x86-64/ARM64 Linux and ARM64 macOS)
just upload [CRATE]             # upload proved MIR and line maps to mir-url (`SNEK_R2_*`)
just fetch [CRATE]              # download missing MIR for hosts without Rattle (proves nothing)
just on azure-x64 bootstrap     # run any recipe on a synced copy on another host
```

The merge queue runs its gate on the ARM64 `public-linux-arm64` runner. The scheduled
[`x86-64 nightly`](../.github/workflows/x86-nightly.yml) runs proofs, native runner regressions, proof status checks,
standalone tests, mir2llvm translation and fuzzing, C, Python, Kotlin and JavaScript bindings,
mir2rs code generation and instruction counts, and AVX2 fallback tests on `public-async`.
It also runs the [nightly validation matrix](testing.md#validation-tiers), including all-target SMT validation
and two fresh package builds. ARM64 package replay, live FFI fuzzing and proof stress tests still block the queue.

Before publishing, run `gh workflow run x86-nightly.yml --ref main` if the scheduled run has not tested the
release commit. Wait for it to pass and dispatch [release.yml](../.github/workflows/release.yml) on that
same main commit. If main advances, test the new commit first. The publisher checks GitHub Actions for
the exact SHA and rejects skipped jobs. Branch builds only test packaging. A local `just ci-release`
does not satisfy the publisher.

The [hygiene gate](../scripts/hygiene.py) compares additions against the merge base with `origin/main`
(or Quest’s `QUEST_BASE`). New handwritten Rattle crates must declare their permanent role in their `snek.toml`
with a comment of the form `# permanent: toolchain`, `# permanent: runtime` or `# permanent: fixture`.
When adding generated bindings, tag the source crate or each member of the source library, even for existing crates.
Leave the generated files untouched. Remove graduated crates and their exemptions together. No separate list needs updating.

### Translation validation

Build the optional CLI in this checkout. The default Cargo, release and Nix packages omit `tv`. The solvers are separate executables. Install Z3 and Bitwuzla on `PATH`, or use the `tv` shell from this checkout.

```bash
nix develop --command cargo build -p snek --features tv
nix develop .#tv --command target/debug/snek tv spike --target linux-x64,wasm32 --report report.tsv
just snek-tv spike --target linux-arm64
just tv --fast
just tv --check-coverage --all-targets
```

In a downstream checkout, run that binary from within the repository that owns `snek.toml`. Use `snek fetch CRATE` to populate the package cache, then `snek tv CRATE`. This checks the recorded package hashes and validates the pre-optimization LLVM for the `[rs]` exports. `--coverage FILE` enforces [exact per-target exceptions](mir2llvm.md#each-function-against-its-mir). `--dump-smt DIR` saves unsolved and refuted questions in a new or empty directory.

Rattle **proves** its 64-bit MIR. Fetching and validating a package adds no proof. The gate **SMT-validates** pre-optimization LLVM IR for [representative configurations](mir2llvm.md#each-function-against-its-mir) and checks coverage completeness. The nightly extends validation to all covered configurations for 60 crates and four MIR fixtures on native targets and for 39 of those crates and the same fixtures on wasm32. LLVM optimizations, machine code and runtime behavior are **tested** only.

### Rust and LLVM backends

```bash
just rs spike                   # write generated Rust for a crate to .tmp/generated/spike
just emit [CRATE...]            # verify mir2rs emits all [rs] crates (or named ones) to .tmp/generated
just js moq_auth moq_route      # compile proven crates into one wasm32 web package in .tmp/js
just c c_abi_models             # build C shared + static libraries via mir2llvm (`--target all`, `--debug`)
just llvm [PART] [CRATE]        # compare mir2llvm objects against Rattle's interpreter (`just llvm gate` matches CI)
just llvm-web [FILTER]          # test mir2llvm wasm32 packages in Node, Bun, and headless Chromium (`just web-test` alias)
just hosted [--check]           # regenerate or check mir2llvm/tests/shims from rattle/hosted/example (x86-64 Linux)
just tv [rattle/CRATE...]       # SMT-validate mir2llvm IR against MIR with Z3 and Bitwuzla (mir2llvm-tv/coverage.toml)
just tv-unit [FILTER]           # run mir2llvm-tv's own unit and control tests
just platforms [TARGET...]      # build and run C platform test suites (`ios-arm64@device`, `windows-x64@HOST:/dir`)
just android                    # run Android 16 KiB-page tests in the Android SDK emulator (downloads SDK)
```

### Tests and sanitizers

```bash
just test [CRATE...]            # test generated Rust on all runnable host targets (`--target asan,wasm32,armv7,...`)
just test-fast [CRATE...]       # test generated Rust in debug on this host only
just miri [-E 'package(slab)']  # run Miri on uncached crates or filtered tests
just clippy [PACKAGE...]        # run Clippy with warnings denied on changed or named packages
just test-prove                 # test snek against true/false contracts and damaged caches, as `just ci` does on Linux
just test-runner                # test the native Rattle runner plus test-external and, on Linux, test-prove
just test-fmt                   # test `snek fmt` with the pinned bundle's formatters
just test-standalone [SNEK]     # test snek in an isolated repository with none of our scripts
just test-external              # test snek on crates using [external] pinned repositories
just test-migrate               # test `just migrate` and rattle/thiserror
just first-programs             # translate Rattle's 26 first programs and compare output
just mir2rs-corpus              # run Rattle's language/library/program tests and random programs through mir2rs
just mir2rs-third-party         # run third-party GitHub Rattle programs through mir2rs (inside bwrap)
just third-party-prove          # prove those third-party programs with no axioms
just third-party-tests          # run the third-party programs' own test suites on proven binaries
```

### Foreign bindings (`snek ffi` and `snek-moq`)

```bash
just snek-ffi-c [NAME...]       # test C, C++, Go, and Swift bindings (`boundary`, `moq_wire`, `slab`, `go`, `swift`, ...)
just snek-ffi-libraries [NAME]  # test multi-crate libraries (`moq`, `sessions`)
just snek-ffi-python [NAME...]  # test generated CPython abi3/abi3t extensions
just snek-ffi-python-tsan [NAME...] # race their asynchronous calls under ThreadSanitizer
just snek-ffi-kotlin [NAME...]  # test direct JNI bindings on HotSpot
just snek-ffi-kotlin-android    # run JNI tests on Android API 36 emulator with KVM
just snek-ffi-javascript [PART] # test Node, Bun, and Deno bindings (`replay`, `misuse`, `kept`, `consumer`)
just ffi-release [CRATE]        # run `snek ffi pack` in two fresh checkouts and verify byte reproducibility
just ffi-release-consume [LANG] # install packed moq_wire packages outside this checkout and replay recorded calls
just ffi-test [typescript|python] # compare snek-moq TypeScript and Python bindings with generated Rust answers
just ffi-js                     # compare auth, mux, wire, route, and track against moq/js (needs network)
just native-ffi                 # prove rattle/native_ffi under committed axioms and run it
just native-moq                 # prove rattle/native_ffi and test interoperability with moq's stock client
```

### Parity and drift

```bash
just parity [CRATE...]          # compare ports against upstream originals on random inputs
just record [CRATE...]          # re-select coverage-minimal cases in mir/cases.txt with oracle answers (x86-64 Linux)
just drift [CRATE...]           # check whether ported files changed or moved in upstream moq/kodecs main
just stand-ins                  # regenerate and differentially test kio and rand_pcg stand-ins
just kuic-packets [ARGS]        # run kuic_conn packet scripts in unproved binary and Rattle's interpreter
just crypto-check               # compare proven third-party crypto with Wycheproof, rind, aws-lc, and rustls
just relay-test                 # test multi-frame groups in moq-relay with worker/fanout designs
just web-cores                  # run full differential web corpus across Node, Bun, and Chromium
just track-js [COUNT]           # compare track scripts against moq's TypeScript (needs network)
just msf-js [COUNT]             # compare Rust and TypeScript MSF catalog parsing (needs network)
just json-js [COUNT]            # compare Rust and TypeScript JSON track framing (needs network)
just mux-tests                  # run moq-mux jitter tests in lockstep with rattle/moq_jitter
just webrtc-lockstep            # run moq-webrtc WHIP/WHEP tests in lockstep with rattle/moq_webrtc
just kodecs-syntax-streams      # compare rattle/kodecs_h264 against kodecs-h264 on ITU-T H.264.1 streams
```

### Benchmarks

```bash
just bench [CRATE] [--hosted] [--base REV] [--compare-rs] [--wall] [--notes] [--no-fallback]  # measure Rattle native x86-64 binaries, or mir2llvm's for hosted crates
just rs-bench [CRATE] [--base REV] [--wall]              # compare generated Rust with the original and optionally a commit
just rs-bench --permanent --base REV --max-regression 0  # gate instruction counts as in the x86-64 nightly
# Admit a new port with --allow-new BENCH or a reviewed regression with --allow-regression BENCH=PCT.
just rs-inspect CRATE [--bench NAME] [--base REV]        # attribute generated Rust instructions back to .rt lines
just llvm-bench run|compile     # compare mir2llvm runtime or compile time against mir2rs and Rattle
just web-bench [web]            # compare mir2llvm wasm32 against mir2rs and moq/js (`web` for streams/WebCodecs)
just size                       # compare wasm32 size contribution of ports vs. upstreams
just ffi-bench                  # time snek-moq calls from Rust
just snek-ffi-python-measure    # measure generated Python calls and copies
just snek-ffi-kotlin-measure [hotspot|android]           # time direct JNI workloads on HotSpot or ART
just snek-ffi-javascript-measure # measure native and wasm32 JavaScript times, copies, and sizes
just crypto-bench               # benchmark proven third-party crypto against rind and aws-lc
just flate-native [TRACK...]    # compare DEFLATE instructions/cycles across zlib-rs, mir2rs, and native Rattle
just native-ffi-bench sim|bench # compare native Rattle <-> foreign call overhead vs. Rust
just native-relay-bench         # compare native_relay vs. mir2rs/rustc shard per frame
just relay-process              # measure real moq-relay instructions per frame over QUIC (~20 min)
just snek-bench                 # benchmark Rattle runner schedule/ledger/plan on 500 synthetic crates
just thread-costs               # measure wake, reply, sharing, and thread-local costs
just worker-measure heap 2048   # measure worker heap or latency (`latency 50 1 2048`) vs. moq-net and ring
```

### Toolchain bootstrap and experiments

```bash
just bootstrap                  # rebuild pinned Rattle compiler from source (hours, 32 GiB RAM)
just stdlib [PACKAGES]          # rebuild this host's stdlib bundle from source with the pinned compiler (~5 min; ARM64 needs `just packages` first)
just packages                   # export compiler + helper MIR on x86-64 Linux for ARM64 bootstrap
just stdlib-arm64               # also compile a new ARM64 Rattle binary via mir2llvm, and prove the bundle with that
just paths                      # prove rattle/kixel_net contracts and agreement theorems
just wait                       # prove rattle/wait and run its two-thread program
just fanout                     # prove rattle/fanout and run its tests and two-thread program
just lockdown                   # prove rattle/lockdown and verify Linux denies probed syscalls
just native-relay               # prove rattle/native_relay, compile at -O3, and test over loopback
just cancellation-sim           # prove rattle/cancellation and compare step vs. async receivers
just route-algebra              # re-translate kixel-net's Agda routing rule for `just prove`
```
