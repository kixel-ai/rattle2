#!/usr/bin/env bash
# build.sh compile | image | link
#
# Runs in the sandbox, and builds the compiler of this checkout as Rattle's bootstrap.sh does in its stage 2, with the
# pinned compiler at /stdlib in place of stage 1. Stages 3 to 5 would only make it faster.
set -euo pipefail

# shellcheck source=/dev/null
source bootstrap/steps.sh
: "${image:?}"
case $1 in
compile)
	mkdir -p build/stage2 build/compiler/{backend/abi/tables/listings,proving/logic-hashes,cli/source-hash}/src
	# As generate_sources does, but our bundle has what it would need AnTT for.
	cp /stdlib/listings.rt build/compiler/backend/abi/tables/listings/src/lib.rt
	hash_logic | compiler/proving/logic-hashes/quote.sh >build/compiler/proving/logic-hashes/src/lib.rt
	hash_compiler | compiler/cli/source-hash/quote.sh >build/compiler/cli/source-hash/src/lib.rt
	compile_with_prover /stdlib/rattle build/stage2 >/dev/null
	;;
image)
	# Optimizing AnTT fully takes 17 minutes.
	sed -i 's/^lto = "fat"$/lto = false/; s/^codegen-units = 1$/codegen-units = 16/' bootstrap/image/Cargo.toml
	build_image
	;;
link)
	# It may be another checkout's, if AnTT is linked to the same there.
	if [ -e /census ]; then
		for it in antt.shims rattle.imports; do cmp /census/rattle/build/stage2/$it build/stage2/$it; done
		install -D "/census/rattle/$image" "$image"
	fi
	link /stdlib/rattle build/stage2 rattle --image "$image"
	;;
esac
