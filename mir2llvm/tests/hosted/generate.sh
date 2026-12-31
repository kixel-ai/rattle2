#!/usr/bin/env bash
# Run from the repository root on x86-64 Linux.
set -euo pipefail
fixture=mir2llvm/tests/hosted
rattle/snek.sh prove --unproved "$fixture"
rattle/sandbox.sh --offline --read-proofs bash -ec 'cd /tmp && HOSTED=a=b /proofs/hosted-unproved "two words"' >.tmp/hosted.native
diff -u "$fixture/expected.txt" .tmp/hosted.native
for tool in mirtext corpus interpret; do
	rattle/sandbox.sh --offline --proofs python3 -I /ours/steps.py "$tool"
done
# shellcheck disable=SC2016 # The sandbox script expands its own paths.
rattle/sandbox.sh --offline --read-proofs --ro-bind "$PWD/$fixture" /fixture bash -euc '
	/stdlib/rattle bodies --output /tmp/hosted.rtb --crate-name hosted --library-crates core,os,access,global,alloc,heap,std,arena \
		--interface /stdlib/crates/core.rti --interface /stdlib/crates/std.rti --interface /stdlib/crates/arena.rti \
		--codegen-interface /stdlib/crates/core.rtc --codegen-interface /stdlib/crates/std.rtc --codegen-interface /stdlib/crates/arena.rtc /fixture/src/main.rt
	/proofs/join /tmp/all hosted /stdlib/crates/{core,os,access,global,alloc,heap,std,arena}.rtb /tmp/hosted.rtb
	/proofs/mirtext slice /tmp/all hosted::threaded /tmp/slice
	printed=$(/proofs/interpret /tmp/slice hosted::threaded)
	[[ $printed == "$(< /fixture/expected.txt)" ]] || { echo "interpreter printed: $printed" >&2; exit 1; }
	/proofs/mirtext program /tmp/all hosted::main os::thread_local::destroy_all
' >.tmp/hosted.json
