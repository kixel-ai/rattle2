# Checks, proves and translates crates of Rattle.

# Download the pinned Rattle and its proven standard library to ~/.cache/rattle2, or reuse them. Only x86-64 Linux runs them.
[group('core')]
toolchain:
    rattle/toolchain.sh

# Try the proofs of a crate in seconds, or with `--only NAME,NAME` those of some functions. It proves nothing.
[group('core')]
check *arguments: toolchain
    quest gate rattle/snek.sh check {{ arguments }}

# Try the proofs of each crate with a file that isn't as on origin/main, but not of those that use one. It proves nothing.
[group('core')]
check-changed: toolchain
    @crates=$(just/changed.sh crates); if [ -n "$crates" ]; then quest gate rattle/snek.sh check $crates; else echo "no crate changed"; fi

# Find lemmas, specs and contracts of the pinned Rattle's libraries whose names have all these words, each with the line that imports it.
[group('core')]
[positional-arguments]
lookup +words: toolchain
    rattle/snek.sh lookup "$@"

# Prove crates of Rattle, by name or folder. A program's MIR goes to .tmp/proofs/NAME.mir.
[group('core')]
prove +arguments: toolchain
    quest gate rattle/snek.sh prove {{ arguments }}

# Prove each crate with a file that isn't as on origin/main, but not those that use one, as `just ci` does.
[group('core')]
prove-changed: toolchain
    @crates=$(just/changed.sh crates); if [ -n "$crates" ]; then quest gate rattle/snek.sh prove $crates; else echo "no crate changed"; fi

# Say which crates are proven, tested, only tried or stale, without running a proof.
[group('core')]
status *arguments: toolchain
    rattle/snek.sh status {{ arguments }}

# Say why each step of a crate ran the last time, or didn't.
[group('core')]
explain *arguments:
    rattle/snek.sh explain {{ arguments }}

# Delete what no run used for a while from the cache of proofs that all checkouts of this host share, as `just prove` does too.
[group('core')]
prune *arguments:
    rattle/snek.sh cache prune {{ arguments }}

# Turn the Rust crate FROM into the new crate TO of native Rattle, as far as that is mechanical. Each `--dep CRATE` is one of native Rattle that it uses. With `--rust`, keep it in Rattle's dialect of Rust, and prove only that it is memory-safe.
[group('core')]
migrate from to *options: toolchain
    quest gate rattle/migrate.sh {{ from }} {{ to }} {{ options }}

# Prove the programs we translate with the pinned Rattle, keep their MIR, and rewrite its hash and the interpreter's answers. With crates, do so for these and each program that uses one and has the MIR of other sources. `--upload` then uploads that MIR.
[group('core')]
mir *arguments: toolchain
    quest gate rattle/snek.sh prove --write --affected {{ arguments }}

# Find where each statement of these programs is written, which `just c --debug` needs on any host, and write the hash of that to their lines.sha256. Rattle compiles them again for that, so it needs x86-64 Linux. `just mir` does it again for those that have one, and `just upload` uploads the lines too.
[group('core')]
lines +programs: toolchain
    quest gate rattle/snek.sh lines {{ programs }}

# Upload the MIR that this host proved, for hosts that can't run Rattle. `just ci` on x86-64 Linux fails if a release lacks some.
[group('core')]
upload *programs: toolchain
    quest gate rattle/snek.sh upload {{ programs }}

# Get the MIR that this host lacks, to build and test the Rust. It proves nothing.
[group('core')]
fetch *programs:
    rattle/snek.sh fetch {{ programs }}

# Write the TypeScript that `mir2js` makes of a program's MIR to .tmp/typescript/PROGRAM, with the js_std that it imports beside it.
[group('core')]
js program *options:
    rattle/snek.sh js {{ program }} {{ options }}

# Write the Rust that a program's build makes of its MIR to .tmp/generated/PROGRAM, to read it.
[group('core')]
rs program:
    rattle/snek.sh rs emit {{ program }}

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
[group('core')]
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}
