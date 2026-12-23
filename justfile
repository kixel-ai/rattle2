set shell := ["bash", "-euo", "pipefail", "-c"]

# List the available development commands.
default:
    @just --list

# Run every gate test in quest.toml, each skipped when a pass for the same files is cached.
ci *args:
    quest test --tier gate --all {{ args }}

# Apply formatters without changing program behavior.
fix:
    # `mir2rs --check` compares its files byte for byte.
    quest fmt --excludes 'generated/*/src/*'

# Download the pinned Rattle and its proven standard library to ~/.cache/rattle2, or reuse them. `just ci` needs neither.
toolchain:
    rattle/toolchain.sh

# Prove crates of Rattle, each a folder. The last one can be a program, whose MIR goes to .tmp/proofs/NAME.mir.
prove +folders: toolchain
    quest gate rattle/prove.sh {{ folders }}

# Turn the Rust crate FROM into the new crate TO of native Rattle, as far as that is mechanical.
migrate from to *conditions: toolchain
    quest gate rattle/migrate.sh {{ from }} {{ to }} {{ conditions }}

# Test `just prove` on crates that hold and crates that don't.
test-prove: toolchain
    quest gate rattle/test.sh

# Build the pinned Rattle from source instead, and check that it is the file we download. Takes hours and 32 GiB.
bootstrap:
    quest gate --timeout 12h rattle/toolchain.sh --build

# Prove the programs we translate with the pinned Rattle, or only these, and rewrite their MIR, the interpreter's answers and our Rust.
mir *programs: toolchain
    quest gate rattle/mir.sh {{ programs }}

# Write only our Rust again, from the MIR we have.
mir2rs:
    cargo run -q -p mir2rs -- generated/*/mir2rs.toml

# Translate Rattle's own first programs, and compare what they print with its answers.
first-programs *names: toolchain
    quest gate rattle/first_programs.sh {{ names }}

# Look for undefined behavior and leaks in the generated crates with Miri, which needs a nightly Rust.
miri *args:
    nix develop .#nightly --command quest gate mir2rs/tests/miri.sh {{ args }}

# Build the bundle that `just toolchain` downloads from source, as .tmp/stdlib.tar.zst. Takes about 5 minutes.
stdlib:
    mkdir -p .tmp
    quest gate rattle/stdlib.sh .tmp/stdlib.tar.zst

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}

# Prove rattle/wait with the pinned Rattle, run its tests and its two-thread program, and check that planted bugs are refused.
wait: toolchain
    quest gate rattle/wait.sh

# Prove rattle/hls with the pinned Rattle, run its two-thread program, and check that planted bugs are refused.
hls: toolchain
    quest gate rattle/prove.sh --executable rattle/hls rattle/hls/players
    rattle/sandbox.sh --offline --proofs bash -euc 'for _ in {1..20}; do /proofs/players; done'
    quest gate python3 -I rattle/hls/bugs.py

# Compare the translated wait core with kio (sim, bench or counts), or its lock with a weaker one (order).
wait-bench mode *args:
    nix develop .#bench --command quest gate wait/bench.sh {{ mode }} {{ args }}

# Check that Rattle refuses planted bugs in rattle/slab, and that a run without proofs notices each. `just mir` proves it.
slab-bugs: toolchain
    quest gate python3 -I rattle/slab/bugs.py

# Compare the translated slabs with moq's frame storage (sim or bench).
slab-bench mode *args:
    nix develop .#bench --command quest gate slab/bench.sh {{ mode }} {{ args }}

# Check that Rattle refuses planted bugs in rattle/rangemap. `just mir rangemap` proves it.
rangemap-bugs: toolchain
    quest gate python3 -I rattle/rangemap/bugs.py

# Check that Rattle refuses planted bugs in rattle/comb. `just mir` proves it.
comb-bugs: toolchain
    quest gate python3 -I rattle/comb/bugs.py

# Test the translated comb filter inside kodecs-opus (debug, release or asan), or compare their speed (sim or bench).
comb mode:
    quest gate generated/comb/kodecs.sh {{ mode }}

# Run moq's own tests on the translated kongest (replace or lockstep; debug, release, asan, sims or cc-sim), or compare its instructions (count; controllers, kuic or kuic-kbr).
moq patch what:
    quest gate generated/kongest/moq.sh {{ patch }} {{ what }}

# Compare the ported sources with one snapshot each of moq's and kodecs' main (commit, blob ID, path).
drift:
    #!/usr/bin/env bash
    set -euo pipefail
    changed=0
    for repo in moq kodecs; do
        head=$(gh api "repos/moq-dev/$repo/commits/main" --jq .sha)
        while read -r base blob path; do
            if ! current=$(gh api "repos/moq-dev/$repo/contents/$path?ref=$head" --jq .sha); then
                echo "$repo's $path is gone in $head, or GitHub didn't answer" >&2
                changed=1
            elif [[ "$current" != "$blob" ]]; then
                echo "$repo's $path changed between $base and $head" >&2
                changed=1
            fi
        done <"rattle/$repo.tsv"
    done
    exit "$changed"

# Check the native path contracts and theorems with the pinned Rattle.
paths: toolchain
    quest gate rattle/prove.sh rattle/paths

# Prove rattle/kongest and its stand-ins with the pinned Rattle, and compare them with moq's kongest and the real crates.
kongest: toolchain
    quest gate rattle/kongest.sh

# Compare rattle/moq_wire with moq's own crates, on this many random inputs of each kind. It gets moq from GitHub.
wire count="4000000":
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- {{ count }}

# Record what moq's own crates answer, which `just ci` compares with rattle/moq_wire. Then run `just mir moq_wire`.
wire-record:
    parity/wire/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/wire/Cargo.toml -- record >.tmp/wire/moq.txt
    mv .tmp/wire/moq.txt rattle/moq_wire/moq.txt

# Compare how many instructions rattle/moq_wire and moq's own crates take, with swole.
wire-sim:
    parity/wire/fetch.sh
    cd parity/wire && nix develop ../..#bench --command quest gate swole sim -- --bench wire

# Check that Rattle and its interpreter see planted bugs in the crates below rattle/moq_wire. `just mir moq_wire` proves them.
wire-bugs: toolchain
    quest gate python3 -I rattle/moq_wire/bugs.py

# Compare rattle/kodecs_h265 and rattle/kodecs_rtmp_wire with kodecs' own crates, on random inputs for this many seconds. It gets kodecs from GitHub.
kodecs seconds="20":
    parity/kodecs/fetch.sh
    quest gate cargo run --profile fuzz --manifest-path parity/kodecs/Cargo.toml -- {{ seconds }}

# Record what kodecs' own crates answer, which `just ci` compares with ours. Then run `just mir kodecs_h265 kodecs_rtmp_wire`.
kodecs-record:
    #!/usr/bin/env bash
    set -euo pipefail
    parity/kodecs/fetch.sh
    for crate in kodecs_h265 kodecs_rtmp_wire; do
        quest gate cargo run --profile fuzz --manifest-path parity/kodecs/Cargo.toml -- record "$crate" >".tmp/$crate.txt"
        mv ".tmp/$crate.txt" "rattle/$crate/kodecs.txt"
    done

# Check that Rattle refuses planted bugs in rattle/kodecs_h265 and rattle/kodecs_rtmp_wire. `just mir` proves them.
kodecs-bugs *crates: toolchain
    quest gate python3 -I rattle/kodecs_bugs.py {{ crates }}
