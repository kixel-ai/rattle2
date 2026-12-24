#!/usr/bin/env bash
# planted.sh [NAME...]
#
# Breaks a copy of the translator in one place at a time, and checks that the crates' tests see it. `mir2rs` has no other
# proof that those tests would find a mistake in it.
set -euo pipefail

cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# name | the crates that are tested | their test, and which of its functions if they fail differently | how the tests are built | file | what is there | what replaces it | what the failure says
planted='
arithmetic|spike boundary|interpreter|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some(">")|left == right
precondition|spike boundary|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
field-offset|spike boundary|interpreter|debug|emit.rs|"rt::put(start, {offset}, f{index}); "|"rt::put(start, {offset} + 1, f{index}); "|misaligned pointer
bounds|spike boundary|interpreter|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
leak|spike boundary|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
rangemap-remainder|rangemap|cases|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
rangemap-precondition|rangemap|cases|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
rangemap-leak|rangemap|cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
wait-order|wait|interpreter|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some(">")|left == right
wait-precondition|wait|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
wait-leak|wait|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
hls-order|hls|interpreter|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some(">")|left == right
hls-leak|hls|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
hls-race|hls|threads|tsan|body.rs|Order::AcquireRelease => weakest|Order::AcquireRelease => "Relaxed"|data race
fanout-saturating|fanout|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
fanout-leak|fanout|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
fanout-race|fanout|threads|tsan|body.rs|Order::AcquireRelease => weakest|Order::AcquireRelease => "Relaxed"|data race
slab-saturating|slab|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
slab-precondition|slab|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
slab-bounds|slab|interpreter|debug|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|unsafe precondition
slab-leak|slab|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
worker-saturating|worker|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
comb-float|comb|interpreter|debug|ops.rs|format!("{a} - {b}")|format!("{b} - {a}")|left == right
comb-precondition|comb|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
comb-bounds|comb|interpreter|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|heap-buffer-overflow
kongest-float|kongest|interpreter|debug|ops.rs|format!("{a} - {b}")|format!("{b} - {a}")|left == right
kongest-precondition|kongest|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
kongest-less|kongest|interpreter|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|left == right
kongest-leak|kongest|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
wire-saturating|moq_wire|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|SIGABRT
wire-precondition|moq_wire|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
wire-bounds|moq_wire|interpreter paths_cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|heap-buffer-overflow
wire-leak|moq_wire|moq|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
archive-remainder|moq_archive|interpreter writes_cases|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
archive-precondition|moq_archive|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
archive-bounds|moq_archive|interpreter keys_cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|heap-buffer-overflow
archive-leak|moq_archive|moq|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
auth-saturating|moq_auth|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
auth-precondition|moq_auth|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
auth-leak|moq_auth|moq|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
route-less|moq_route|interpreter tree_cases|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|unsafe precondition
model-select|moq_model|interpreter hashed_cases|debug|body.rs|simd::select({chosen}.0, {a}.0, {b}.0,|simd::select({chosen}.0, {b}.0, {a}.0,|unsafe precondition
model-saturating|moq_model|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
model-precondition|moq_model|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
model-bounds|moq_model|interpreter flate_cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
model-leak|moq_model|moq|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
track-saturating|moq_track|interpreter|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
track-precondition|moq_track|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
track-bounds|moq_track|interpreter|debug|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|left == right
track-leak|moq_track|moq|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
route-leak|moq_route|interpreter tree_cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
kuic-remainder|kuic_base|cases|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
kuic-less|kuic_base|cases|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|left == right
kuic-precondition|kuic_base|cases|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
kuic-bounds|kuic_base|cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
kuic-leak|kuic_base|cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
buffer-saturating|kuic_buffer|cases|debug|ops.rs|format!("{a}.saturating_{name}({b})")|format!("{a}.wrapping_{name}({b})")|left == right
buffer-less|kuic_buffer|cases|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|unchecked_sub cannot overflow
buffer-precondition|kuic_buffer|cases|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
buffer-bounds|kuic_buffer|cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
buffer-leak|kuic_buffer|cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
quic-less|kuic_wire|cases|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|unsafe precondition
quic-bounds|kuic_wire|cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
quic-leak|kuic_wire|cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
ids-remainder|kuic_ids|cases generator_cases|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|unsafe precondition
ids-less|kuic_ids|cases queue_cases|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|left == right
ids-bounds|kuic_ids|cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
ids-leak|kuic_ids|cases|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
rtmp-remainder|kodecs_rtmp_wire|interpreter|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
rtmp-bounds|kodecs_rtmp_wire|interpreter|debug|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|left == right
rtmp-leak|kodecs_rtmp_wire|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
h265-remainder|kodecs_h265|interpreter|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
h265-precondition|kodecs_h265|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
h265-leak|kodecs_h265|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
mux-remainder|moq_mux_core|interpreter|debug|ops.rs|Binary::Rem(mode) => divided("rem", mode)?|Binary::Rem(mode) => divided("div", mode)?|left == right
mux-less|moq_mux_core|interpreter|debug|ops.rs|Binary::Lt => Some("<")|Binary::Lt => Some("<=")|unsafe precondition
mux-precondition|moq_mux_core|interpreter|debug|rt.rs|self.unchecked_sub(other)|other.unchecked_sub(self)|unsafe precondition
mux-bounds|moq_mux_core|interpreter|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
mux-leak|moq_mux_core|interpreter|asan|rt.rs|std::alloc::dealloc(block, layout)|let _ = (block, layout);|LeakSanitizer
owned-leak|boundary|owned|asan|boundary.rs|mir::{function}(self.0.get().cast())|let _ = self.0.get();|LeakSanitizer
owned-twice|boundary|owned|asan|surface.rs|"core::mem::ManuallyDrop::new({place}).0.get().read()"|"{place}.0.get().read()"|freed by thread
owned-send|boundary|owned|debug|boundary.rs|("Send", shape.is_send)|("Send", true)|as Rattle has them
owned-sync|boundary|owned|debug|boundary.rs|("Sync", shape.is_sync)|("Sync", true)|as Rattle has them
enum-variant|boundary|crossing|debug|boundary.rs|{index} => {},", whole(&rust, outgoing)|{} => {},", index ^ 1, whole(&rust, outgoing)|unreachable_unchecked
wire-variant|moq_wire|moq values_cross|debug|boundary.rs|{index} => {},", whole(&rust, outgoing)|{} => {},", index ^ 1, whole(&rust, outgoing)|unreachable_unchecked
auth-variant|rattle2-moq|recorded|debug|boundary.rs|{index} => {},", whole(&rust, outgoing)|{} => {},", if index ^ 1 < value.variants.len() { index ^ 1 } else { index }, whole(&rust, outgoing)|left == right
enum-number|boundary|crossing|debug|boundary.rs|" = {}", numbers[index]|" = {}", numbers[index] + 1|left == right
enum-field|boundary|crossing a_vec_crosses|debug|surface.rs|number(narrow.offsets[variant][field], wide.offsets[variant][field])|number(narrow.offsets[variant][0], wide.offsets[variant][0])|misaligned pointer
enum-invariant|mir2rs|refuse|debug|boundary.rs|variant.ghosts.first()|variant.ghosts.get(1)|real_types_that_safe_rust_cannot_have
enum-drop|mir2rs|refuse|debug|boundary.rs|if *it == format!("{path}::impl-Drop::drop")|if !it.is_empty()|real_types_that_safe_rust_cannot_have
slice-length|boundary|crossing|asan|surface.rs|(it.f0.cast::<{element}>(), it.f1)|(it.f0.cast::<{element}>(), it.f1 + 1)|buffer-overflow
vec-order|boundary|crossing a_vec_crosses|debug|surface.rs|f1: capacity, f2: len|f1: len, f2: capacity|unsafe precondition
vec-twice|boundary|crossing|asan|rt.rs|core::mem::ManuallyDrop::new(items)|items|heap-use-after-free
vec-lost|boundary|crossing|asan|boundary.rs|Some(format!("core::ptr::write({place}, {value}); "))|None|heap-use-after-free
vec-kept|mir2rs|refuse|debug|boundary.rs|if !before.is_empty() {|if false {|references_to_what_rust_lays_out_itself
initialized|mir2rs|runs|debug|body.rs|left.intersection(&right)|left.union(&right)|only_a_local_that_may_be_read_early
tag-alignment|mir2rs|runs|debug|emit.rs|(start % size == 0 && layout.align >= size)|start % size == 0|misaligned pointer
place-alignment|mir2rs|runs|debug|body.rs|place.pointer, !place.is_unaligned|place.pointer, true|misaligned pointer
pointer-units|mir2rs|runs|debug|emit.rs|if self.has_pointer(ty)? {|if false {|an_enum_with_a_pointer
wake-count|mir2rs|runs|debug|body.rs|"rt::wake({word}, {count})"|"rt::wake({word}, {count} + 1)"|a_wake_has_its_count
non-null|mir2rs|runs|debug|body.rs|Type::NonNull => format!("rt::non_null({value})")|it if Scalar::of(it) == Some(Scalar::Pointer) => format!("rt::non_null({value})")|unsafe precondition
field-alignment|spike boundary|interpreter|debug|emit.rs|rt::Blob<{{ {align} }}, {{ {count} }}, {has_pointer}>|[u8; {align} * {count}]|another alignment
bitmask|boundary|interpreter|debug|simd.rs|<< (at / size_of::<T>())|<< (at / size_of::<T>() / 2)|left == right
lane-order|h264_transform|interpreter|debug|body.rs|format!("{value}.0[{it}]")|format!("{value}.0[{}]", it ^ 1)|left == right
lane-choice|h264_transform|interpreter|debug|body.rs|simd::select({chosen}.0, {a}.0, {b}.0,|simd::select({chosen}.0, {b}.0, {a}.0,|left == right
lane-fold|h264_transform|interpreter|debug|simd.rs|bytes[(i + FROM) % 16]|bytes[(i + FROM + 1) % 16]|unsafe precondition
lane-width|wire_simd|interpreter|debug|simd.rs|within = within % 8 * 2|within = 0|left == right
lane-bounds|wire_simd|interpreter xor_cases|asan|body.rs|"{start}.{method}({count}){back}"|"{start}.{method}({count} + 1){back}"|-buffer-overflow
select|kongest|interpreter|debug|body.rs|({condition}, {a}, {b})|({condition}, {b}, {a})|left == right
wide|boundary kongest|interpreter|armv7|emit.rs|int.bits() == 128|int.bits() == 256|another alignment
wide-slice|mir2rs|refuse|debug|surface.rs|if name.ends_with("128")|if name.ends_with("256")|it has another alignment
value-order|boundary|values|debug|boundary.rs|Some(it) => it.clone(),|Some(it) => (0..it.len()).collect::<Vec<usize>>(),|a type has another size in Rust
value-drops|mir2rs|refuse|debug|boundary.rs|owners < 2|owners < 3|a_struct_drops_its_fields_in_order
callback-refused|mir2rs|refuse|debug|boundary.rs|let found = self.is_same(surface, id);|let found: Result<bool> = Ok(self.is_same(surface, id).unwrap_or(false));|callbacks_with_types_that_rust_cannot_have
value-layout|mir2rs|refuse|debug|boundary.rs|order.is_sorted()|true|structs_with_nothing_to_hide
value-hidden|mir2rs|refuse|debug|boundary.rs|!it.is_public|it.name.is_empty()|structs_with_nothing_to_hide
value-ghost|mir2rs|refuse|debug|boundary.rs|ghosts: shape.ghosts.clone()|ghosts: Vec::new()|structs_with_nothing_to_hide
value-equal|mir2rs|refuse|debug|boundary.rs|(traits.partial_eq, traits.eq) = (false, false)|traits.eq = false|what_a_type_derives
value-shared|mir2rs|refuse|debug|surface.rs|return Ok(!is_shared|return Ok(is_shared == is_shared|references_to_structs_that_rust_lays_out_itself
tuple-field|boundary|values|debug|surface.rs|"all.f{index}"|"all.f{}", index ^ 1|mismatched types
vec-elements|boundary|values|asan|surface.rs|let (item, items) = match self.is_exact(element, own)? {|let (item, items) = match true {|AddressSanitizer
vec-named|mir2rs|refuse other_crates|debug|surface.rs|rt::vec_parts::<{item}>({items})|rt::vec_parts({items})|assertion failed: given
vec-room|mir2rs|refuse|debug|surface.rs|it.size == 0|it.size == 1|elements_without_room
callback-field|boundary|values|debug|boundary.rs|"a1.f{at}"|"a1.f0"|mismatched types
stand-in-slice|mir2rs|refuse|debug|boundary.rs|Surface::Slice { .. } => Err("nothing says how long its slice lives".into()),||other_crates
stand-in-room|boundary|values|debug|surface.rs|(it.f0.cast::<{element}>(), it.f1)|(it.f0.cast::<{element}>(), it.f1 - 1)|left == right
own-allocator|mir2rs|runs|debug|emit.rs|path.strip_prefix(HEAP)|path.strip_prefix("global::extern-")|a_program_can_have_its_own_allocator
other-allocator|mir2rs|refuse|debug|surface.rs|if !self.types.has_own_heap() {|if false {|references_to_what_rust_lays_out_itself
other-trait|mir2rs|runs|debug|arms.rs|!= trait_name => return false|!= trait_name => return true|is of another trait
name-order|mir2rs|names|debug|boundary.rs|names.push(parameter.name.clone());|names.insert(0, parameter.name.clone());|parameters_have_their_names
name-plain|mir2rs|names|debug|boundary.rs|&& name.contains(|&& "a".contains(|parameters_have_their_names
doc-code|mir2rs|names|debug|boundary.rs|format!("{spaces}{it}text")|format!("{spaces}{it}")|docs_go_with_their_items
crate-stand-in|mir2rs|names|debug|boundary.rs|if self.stand_ins.contains_key(name) {|if false {|types_of_other_crates_without_a_rule
crate-alias|mir2rs|names|debug|surface.rs|.next() != Some(name))|.next().is_none())|types_of_other_crates_without_a_rule
crate-names|mir2rs|names|debug|boundary.rs|self.wrapped[..done - 1].iter()|self.wrapped[..0].iter()|two_types_of_one_name
crate-derives|mir2rs|refuse|debug|boundary.rs|for name in &shape.implements {|for name in &Vec::<String>::new() {|what_a_type_derives
long-name|mir2rs|runs|debug|types.rs|const MAX_NAME: usize = 2000|const MAX_NAME: usize = 200_000_000|the names are too long
fold-names|mir2rs|runs|debug|fold.rs|classes[it]|classes[it] * 0|only_what_does_the_same_is_there_once
fold-callees|boundary|interpreter|debug|fold.rs|classes[it]|if items[it].text.starts_with("pub unsafe fn") { 0 } else { classes[it] }|SIGABRT
owned-linear|mir2rs|refuse|debug|boundary.rs|match (self.is_copy(id)?, &shape.drop)|match ([self.is_copy(id)?, shape.drop.is_none()].contains(&true), &shape.drop)|pub struct T
'

plant() {
	IFS='|' read -r name crates test build file rule mistake message <<<"$1"
	copy=$work/$name
	mkdir -p "$copy"
	git ls-files -z -co --exclude-standard | xargs -0 cp --parents -t "$copy" 2>"$work/$name.missing" || true
	RULE=$rule MISTAKE=$mistake python3 -I - "$copy/mir2rs/src/$file" <<-'PY'
		import os, sys
		path, rule = sys.argv[1], os.environ["RULE"]
		text = open(path).read()
		assert text.count(rule) == 1, f"{path} has {text.count(rule)} of {rule}"
		open(path, "w").write(text.replace(rule, os.environ["MISTAKE"]))
	PY
	cd "$copy"
	export CARGO_TARGET_DIR=$copy/target
	# With more threads, chance decides which of two crashes is the one that is reported.
	export RUST_TEST_THREADS=1
	arguments=(test --no-fail-fast)
	read -ra selected <<<"$test"
	arguments+=(--test "${selected[@]}")
	for crate in $crates; do
		# Rust's `rangemap`, which ours is compared with, has the same name.
		if [ "$crate" = rangemap ]; then arguments+=(-p rangemap@0.0.0); else arguments+=(-p "$crate"); fi
	done
	case $build in
	asan | tsan | armv7) cargo=mir2rs/tests/$build.sh ;;
	*) cargo=cargo ;;
	esac
	# rustc refuses some of them, so the message has to say why this fails.
	# `bounds` overflows on the heap in one test and on the stack in another, and they race.
	if "$cargo" "${arguments[@]}" >"$work/$name.log" 2>&1; then
		echo "$name: no test saw it"
		return 1
	fi
	if ! grep -qF -- "$message" "$work/$name.log"; then
		echo "$name: the tests failed for another reason"
		# The build cache's warnings can be longer than the error.
		grep -v '^\[WARN \]\|^mbx\[' "$work/$name.log" | tail -n 40
		return 1
	fi
	echo "$name: seen, as '$message'"
}

names=" $* "
jobs=()
while IFS= read -r line; do
	if [ -z "$line" ] || { [ $# -gt 0 ] && [[ $names != *" ${line%%|*} "* ]]; }; then continue; fi
	(
		# These add up to gigabytes, so none outlives its test.
		trap 'rm -rf "$work/${line%%|*}"' EXIT
		plant "$line"
	) >"$work/${line%%|*}.out" 2>&1 &
	jobs+=("$!:${line%%|*}")
done <<<"$planted"
failed=0
for job in "${jobs[@]}"; do
	wait "${job%%:*}" || {
		failed=1
		tail -n 60 "$work/${job#*:}.out"
	}
	grep ": seen" "$work/${job#*:}.out" || true
done
exit "$failed"
