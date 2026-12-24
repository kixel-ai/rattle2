#!/usr/bin/env bash
# bench.sh sim | bench | counts | order
#
# Compares the translated wait core with kio. `sim` counts instructions, which swole does only on x86-64, and `bench`
# times. `counts` counts instructions with Callgrind alone, on any Linux, each benchmark once and all its sizes together.
# `order` times the core beside a copy whose lock has only the memory order that a lock needs: what Rattle's memory model
# costs.
set -euo pipefail

cd "$(dirname "$0")/.."
bench=(-p rattle-wait --bench wait)
case ${1:-} in
sim | bench)
	exec swole "$@" -- "${bench[@]}"
	;;
counts)
	built=$(cargo bench "${bench[@]}" --no-run --message-format json |
		python3 -I -c 'import json, sys
found = [json.loads(line) for line in sys.stdin]
print(*[it["executable"] for it in found if it.get("executable") and it["target"]["kind"] == ["bench"]])')
	out=$(mktemp -d)
	trap 'rm -rf "$out"' EXIT
	for name in notify_{kio,channel,engine} repoll_{kio,channel} sparse_{kio,engine} queue_{kio,engine} scheduler_cycle; do
		# The end of a symbol is the length of its name, and the name.
		valgrind --tool=callgrind --callgrind-out-file="$out/$name.dump" --demangle=no --collect-atstart=no \
			--toggle-collect="*${#name}$name" "$built" >"$out/$name.log" 2>&1 || { cat "$out/$name.log" >&2 && exit 1; } &
	done
	for job in $(jobs -p); do wait "$job"; done
	for log in "$out"/*.log; do
		name=${log##*/}
		awk -v name="${name%.log}" '/Collected/ { count += $NF } END { if (!count) exit 1; print count, name }' "$log"
	done | column -t
	;;
order)
	copy=.tmp/wait-order
	rm -rf "$copy"
	mkdir -p "$copy"
	git ls-files -z -co --exclude-standard | xargs -0 cp -P --parents -t "$copy"
	cd "$copy"
	# The benchmark is of an edit to the translation, so here it is a source file.
	sed -i '/^build = /d; /^\[lib\]$/d; /^path = "\.\.\/lib\.rs"$/d' generated/wait/Cargo.toml
	rattle/snek.sh rs emit wait --out generated/wait/src
	# The commit stays in the copy.
	git init -q
	git add -A
	git -c user.name=rattle2 -c user.email=rattle2@localhost commit -q --no-verify -m "The translation"
	python3 -I - <<-'PY'
		path = "generated/wait/src/mir.rs"
		text = open(path).read()
		order = "core::sync::atomic::Ordering::"
		for name, needed, count in [("try_lock", "Acquire", 1), ("give", "Release", 2)]:
		    start = text.index(f"/// `os::lock::word::{name}`")
		    end = text.index("\n}\n", start)
		    old = f"{order}AcqRel, {order}Acquire)"
		    assert text.count(old, start, end) == count, name
		    text = text[:start] + text[start:end].replace(old, f"{order}{needed}, {order}Relaxed)") + text[end:]
		open(path, "w").write(text)
	PY
	printf 'wait/benches/wait.rs::%s\n' 'notify_engine[1]' 'notify_engine[8]' 'notify_engine[128]' queue_engine \
		scheduler_cycle sparse_engine >benchmarks
	swole bench HEAD --benchmarks benchmarks -- "${bench[@]}"
	;;
*)
	sed -n '2,7p' "$0" >&2
	exit 2
	;;
esac
