#!/usr/bin/env bash
# third_party.sh prove PROGRAM... | tests [NAME...]
#
# Works on the programs that fetch.sh got, in the sandbox and with no network. `prove` proves these and all below them, as
# prove.py says. `tests` runs their own tests on what it made, as theirs.py says. Their proofs have a folder of their own,
# since a BUILD.bazel runs as a program there.
set -euo pipefail

cd "$(dirname "$0")/../.."
work=$PWD/.tmp/third-party
sandbox=(rattle/sandbox.sh --offline --proofs-in "$work/proofs" --ro-bind "$work/src" /third_party)
step=$1
shift
case $step in
prove) exec "${sandbox[@]}" python3 -I /ours/corpus/prove.py "$@" ;;
tests)
	rm -rf "$work/recorded"
	mkdir "$work/recorded"
	path=$(dirname "$(realpath "$(command -v openssl)")"):$(dirname "$(command -v python3)")
	exec "${sandbox[@]}" --bind "$work/recorded" /recorded /usr/bin/env PATH="$path:/usr/bin" OPENSSL_LIB="$OPENSSL_LIB" \
		python3 -I /ours/corpus/theirs.py $(($(nproc) / 2)) "$@"
	;;
esac
