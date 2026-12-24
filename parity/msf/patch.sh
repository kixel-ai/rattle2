#!/usr/bin/env bash
# Adds our `moq-mux` folder to the crate of that name of the moq that `rattle/moq_msf` ports, so that our cases can call what is
# private to it. `snek` gets that moq into `.tmp/msf`.
set -euo pipefail

cd "$(dirname "$0")/../.."
moq=.tmp/msf/moq
mux=$moq/rs/moq-mux/src
if ! grep -q "mod msf_open;" "$mux/lib.rs"; then
	# Its tests alone use it from there.
	sed -i '/^#\[cfg(test)\]$/{N;s/^#\[cfg(test)\]\n\(pub(crate) use consumer::from_msf;\)$/\1/}' "$mux/catalog/msf/mod.rs"
	cat >>"$mux/lib.rs" <<-'RUST'

		#[path = "../../../../../../parity/msf/moq-mux/open.rs"]
		#[allow(missing_docs)]
		pub mod msf_open;
	RUST
fi
