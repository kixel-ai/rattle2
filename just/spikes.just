# Experiments that nothing ships.

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
[group('spikes')]
bootstrap:
    quest gate --timeout 12h rattle/bootstrap.sh

# Prove rattle/mir2wasm with the pinned Rattle, and rewrite and test the modules that it makes of Rattle's MIR.
[group('spikes')]
mir2wasm: toolchain
    quest gate rattle/mir2wasm.sh

# Build the bundle that `just toolchain` downloads from source, as .tmp/stdlib.tar.zst. Takes about 5 minutes.
# To publish a new pin to mir.moq.dev (create-only), PUT `.tmp/stdlib.tar.zst` to
# `$SNEK_R2_ENDPOINT/$SNEK_R2_BUCKET/stdlib-$(sha256sum .tmp/stdlib.tar.zst | awk '{print $1}').tar.zst`
# with `curl --aws-sigv4 aws:amz:auto:s3 --header 'If-None-Match: *'`.
[group('spikes')]
stdlib:
    mkdir -p .tmp
    quest gate rattle/stdlib.sh .tmp/stdlib.tar.zst

# Try to prove the standard library for pointers of 32 bits, and rewrite rattle/stdlib32/catalog.txt with what fails. Takes 20 to 30 minutes.
[group('spikes')]
stdlib32: toolchain
    quest gate --timeout 2h rattle/stdlib32/run.sh

# Print which functions of these programs, or of all that we translate, are proved only for pointers of 64 bits.
[group('spikes')]
stdlib32-programs *programs:
    rattle/snek.sh fetch {{ programs }} >&2
    quest gate rattle/snek.sh inspect wide {{ programs }}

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
