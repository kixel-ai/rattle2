# Experiments that nothing ships.

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
[group('spikes')]
bootstrap:
    quest gate --timeout 12h rattle/bootstrap.sh

# Build the bundle that `just toolchain` downloads from source with the pinned compiler, as .tmp/stdlib.tar.zst. On ARM64 the tools come from what `just packages` wrote to `folder` from the same commit. Takes about 5 minutes.
# To publish a new pin to mir.moq.dev (create-only), PUT `.tmp/stdlib.tar.zst` to
# `$SNEK_R2_ENDPOINT/$SNEK_R2_BUCKET/stdlib-$(sha256sum .tmp/stdlib.tar.zst | awk '{print $1}').tar.zst`
# with `curl --aws-sigv4 aws:amz:auto:s3 --header 'If-None-Match: *'`.
[group('spikes')]
stdlib folder=".tmp/packages": toolchain
    mkdir -p .tmp
    SNEK_BOOTSTRAP={{ folder }} nix develop .#{{ if os() == "macos" { "llvm" } else { "bootstrap" } }} --command quest gate --timeout 2h rattle/stdlib.sh .tmp/stdlib.tar.zst

# On x86-64 Linux, write the MIR of the pinned compiler and our tools to `folder`, for `just stdlib-arm64` to compile from the same commit on an ARM64 host. Takes about 2 minutes.
[group('spikes')]
packages folder=".tmp/packages": toolchain
    quest gate rattle/packages.sh {{ folder }}

# On ARM64 Linux or ARM64 macOS, compile a new compiler from what `just packages` wrote, to .tmp/rattle-arm64, and build the bundle that `just toolchain` downloads there as .tmp/stdlib.tar.zst.
[group('spikes')]
stdlib-arm64 folder=".tmp/packages": toolchain
    if [ "$(uname -s)" = Darwin ]; then nix develop .#llvm --command quest gate --timeout 2h bash -euc 'rattle/bootstrap-arm64.sh "$1" .tmp/rattle-arm64; sum=$(sha256sum <.tmp/rattle-arm64); SNEK_BOOTSTRAP=$1 rattle/stdlib.sh .tmp/stdlib.tar.zst .tmp/rattle-arm64 "${sum%% *}"' - {{ folder }}; else nix develop .#bootstrap --command quest gate --timeout 2h bash -euc 'rattle/bootstrap-arm64.sh "$1" .tmp/rattle-arm64; sum=$(sha256sum <.tmp/rattle-arm64); SNEK_BOOTSTRAP=$1 rattle/stdlib.sh .tmp/stdlib.tar.zst .tmp/rattle-arm64 "${sum%% *}"' - {{ folder }}; fi

# On ARM64 Linux or ARM64 macOS, test that the compiler can be built again byte for byte. `reference` is the `packages.sha256` that this wrote on the other host. Takes about 15 minutes.
[group('spikes')]
self-host reference="": toolchain
    nix develop .#{{ if os() == "macos" { "llvm" } else { "bootstrap" } }} --command quest gate --timeout 2h rattle/self_host.sh .tmp/self-host {{ reference }}

# Prove rattle/wait with the pinned Rattle, and run its tests and its two-thread program.
[group('spikes')]
wait: toolchain
    quest gate rattle/wait.sh

# Prove rattle/hls with the pinned Rattle, and run its two-thread program.
[group('spikes')]
hls: toolchain
    quest gate rattle/snek.sh prove --executable rattle/hls rattle/hls/players
    rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/players; done'

# Prove rattle/fanout with the pinned Rattle, and run its tests and its two-thread program.
[group('spikes')]
fanout: toolchain
    quest gate rattle/fanout.sh

# Prove rattle/native_ffi, which calls rustls, rind and UDP in C, given just the committed axioms, as `just ci` does too. Then run it.
[group('ffi')]
native-ffi: toolchain
    quest gate rattle/native_ffi.sh

# Prove rattle/native_ffi and have moq's own client publish and subscribe through its server, over QUIC on loopback. It gets moq from GitHub.
[group('ffi')]
native-moq: toolchain
    quest gate rattle/native_moq/stock.sh

# Prove rattle/native_relay, a relay on epoll with no foreign code, compile it at -O3, and test it over loopback.
[group('spikes')]
native-relay: toolchain
    quest gate rattle/native_relay/run.sh

# Prove rattle/lockdown, by which a thread gives its rights up, and let Linux refuse what its probe then tries.
[group('spikes')]
lockdown: toolchain
    quest gate rattle/lockdown/test.sh

# Prove rattle/cancellation, compare its two receivers wherever they are stopped, and count what a frame costs each.
[group('spikes')]
cancellation-sim: toolchain
    quest gate rattle/snek.sh prove --o3 rattle/cancellation
    rattle/sandbox.sh --offline --read-proofs /proofs/cancellation
    nix develop .#bench --command quest gate python3 -I rattle/cancellation/sim.py

# Check the native path contracts and theorems with the pinned Rattle.
[group('spikes')]
paths: toolchain
    quest gate rattle/snek.sh prove rattle/paths

# Translate the rule of kixel-net's Agda proof, and write the cases that tie it to the router as proofs about that rule and ours. `just prove` checks them, and that the two rules are equal.
[group('spikes')]
route-algebra:
    rattle/snek.sh upstream parity/net
    python3 -I rattle/algebra.py .tmp/net/moq/rs/kixel-net/verify/route-algebra
