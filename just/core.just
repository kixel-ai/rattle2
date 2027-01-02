# Checks, proves and translates crates of Rattle.

# Get the pinned Rattle and its proven standard library, and bootstrap the runner on each proving host.
[group('core')]
toolchain:
    quest gate rattle/snek.sh toolchain

# Try the proofs of a crate in seconds, or with `--only NAME,NAME` those of some functions. It proves nothing.
[group('core')]
check *arguments: toolchain
    quest gate rattle/snek.sh check {{ arguments }}

# Try the proofs of each crate with a file that isn't as on origin/main, but not of those that use one. It proves nothing.
[group('core')]
check-changed: toolchain
    @crates=$(just/changed.sh crates); if [ -n "$crates" ]; then quest gate rattle/snek.sh check $crates; else echo "no crate changed"; fi

# Format the .rt and .antt files that this branch changed, or these files, folders and crates. `--check` only prints what would change. `just ci` doesn't ask for it, and nobody should format a whole crate that they don't edit.
[group('core')]
[positional-arguments]
fmt-rattle *arguments:
    # Formatting must work while the runner's own proofs are open.
    quest gate rattle/snek.sh toolchain --unsafe-rust-runner
    rattle/snek.sh fmt "$@"

# Find lemmas, specs and contracts by word, or list public rulesets and their imports with --rulesets [WORD...].
[group('core')]
[positional-arguments]
lookup +words:
    # Looking up lemmas must still work while the runner's own proofs are open.
    quest gate rattle/snek.sh toolchain --unsafe-rust-runner
    rattle/snek.sh lookup "$@"

# Prove crates of Rattle, by name or folder. A program's MIR goes to .tmp/proofs/NAME.mir.
[group('core')]
prove +arguments: toolchain
    quest gate rattle/snek.sh prove {{ arguments }}

# Prove each crate with a file that isn't as on origin/main, but not those that use one, as `just ci` does.
[group('core')]
prove-changed: toolchain
    @crates=$(just/changed.sh crates); if [ -n "$crates" ]; then quest gate rattle/snek.sh prove $crates; else echo "no crate changed"; fi

# After toolchain setup (which may prove the runner), report crate status without running their proofs.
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

# Prove the programs we translate whose MIR in Git is missing, in conflict or of other sources, such as after a rebase, keep their MIR, and rewrite its hash and the interpreter's answers. With crates, do so for these and only such programs that use one. `--upload` then uploads that MIR.
[group('core')]
mir *arguments: toolchain
    quest gate rattle/snek.sh prove --write --affected {{ arguments }}

# Find where each statement of these programs is written, which `just c --debug` needs on any host, and write the hash of that to their lines.sha256. Rattle compiles them again for that, so it needs x86-64 Linux, ARM64 Linux or ARM64 macOS. `just mir` does it again for those that have one, and `just upload` uploads the lines too.
[group('core')]
lines +programs: toolchain
    quest gate rattle/snek.sh lines {{ programs }}

# Upload the MIR that this host proved to mir-url (`SNEK_R2_*`), for hosts that can't run Rattle. `just ci` on x86-64 Linux, ARM64 Linux or ARM64 macOS fails if the store lacks some.
[group('core')]
upload *programs: toolchain
    quest gate rattle/snek.sh upload {{ programs }}

# Get the MIR that this host lacks, to build and test the Rust. It proves nothing.
[group('core')]
fetch *programs:
    rattle/snek.sh fetch {{ programs }}

# Compile one or more proven crates to one wasm32 web package in .tmp/js, or --out FOLDER.
[group('core')]
js +arguments:
    quest gate rattle/snek.sh js {{ arguments }}

# Write the Rust that a program's build makes of its MIR to .tmp/generated/PROGRAM, to read it.
[group('core')]
rs program:
    rattle/snek.sh rs emit {{ program }}

# Run another recipe on another host, with our files as they are now, such as `just on azure-x64 bootstrap`.
[group('core')]
on host +recipe:
    rattle/on.sh {{ host }} just {{ recipe }}
