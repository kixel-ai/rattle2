#!/usr/bin/env bash
# Downloads the files of Wycheproof that `parity/crypto` checks into .tmp/wycheproof, from C2SP's own repository.
set -euo pipefail

cd "$(dirname "$0")/../.."
commit=cb2308fa39a7451e03405ef4796d62dc9924d82d
mkdir -p .tmp/wycheproof
for name in x25519 aes_gcm hmac_sha384 hmac_sha512 mldsa_65_verify; do
	file=.tmp/wycheproof/$name-${commit:0:12}.json
	if [ -e "$file" ]; then continue; fi
	curl -fsSL --retry 3 -o "$file.new" "https://raw.githubusercontent.com/C2SP/wycheproof/$commit/testvectors_v1/${name}_test.json"
	mv "$file.new" "$file"
done
