# mir2llvm-ir spike report

**Revert status (2026-12-31).** The spike implementation introduced by [#694](https://github.com/kixel-ai/snek/pull/694) and [#807](https://github.com/kixel-ai/snek/pull/807) was removed after the **Full migration: NO-GO** verdict. This report preserves its measurements and validation boundary. The final spike implementation is available at commit `ae5a4411d` for historical comparison.

This is a tested implementation spike. Rattle's proof boundary is unchanged. The
new AST printer, typed adapter, runtime bitcode cache, LLVM verifier runs and
timings below are tested artifacts. They are not proof of LLVM lowering or of
the cache's performance on every crate.

## Delivered slice (historical)

- 'mir2llvm-ir' is a dependency-free Rust crate with typed LLVM scalar,
  aggregate and pointer types, values, linkage, function parameters, basic
  blocks, allocation/gep/compare/binary/load/store/call/control-flow
  instructions, module flags and module attributes.
- 'AttributeSet::parse_line' rejects malformed quoted values. Its canonical
  printer removes only 'target-cpu', 'target-features' and 'tune-cpu'.
  Allocator 'no-builtin-*' attributes remain present.
- 'mir2llvm/src/whole.rs' now uses that typed attribute path for
  'without_processor'. 'emit.rs' constructs the function attribute set through
  the same API. A direct MIR-to-AST constructor emits the one-load production
  function 'spike::impl-Rect::width' from its `Rvalue::Load` place and return
  operand. Return-only bodies such as 'moq_coding::hop::impl-Hop::id' are also
  accepted when their MIR operands have a one-register scalar ABI. Node callback
  wrappers use the typed AST for their alloca, load, comparison, branch and call
  instructions, including pointer-array allocation and element GEPs.
- 'mir2llvm-tv::llvm::from_ir' converts the typed AST directly to the existing
  validator representation. It does not call the text parser. The validator's
  target semantics and lockstep checker remain separate.
- Hosted builds create a per-target 'runtime.bc' in a private per-user cache
  beside the checked 'runtime.ll'. The runtime C source is target-neutral, while the bitcode is
  necessarily target-specific because its syscall and pointer ABI branches are
  selected by clang. A SHA-256 key includes the runtime source, target triple,
  CPU/features, sanitization, image kind and clang identity. The stamp binds that
  key to the checked text and bitcode hashes, and same-directory renames publish
  completed entries. Cache hits still run 'check_opaque' on the textual witness
  and verify both artifact hashes before use. ThinLTO derives its required
  pre-link summary from the cached bitcode.

The current AST deliberately covers a vertical slice. One real load-and-return
MIR function and the Node callback wrapper family are emitted through it. Globals,
metadata, atomics, and the Python/web helper templates remain represented by the
existing emitter.
Unsupported typed constructs fail with their type or construct named.
The text parser remains in place in full, so this spike retires zero parser
lines. The adapter is additive until every instruction family has parity.

## Verifier and adapter checks

The typed load modules were formatted to canonical '.ll', accepted by
'opt -passes=verify', and converted to bitcode. Production tests compare the direct adapter representation with the independent
text parser representation for 'spike::impl-Rect::width' and the real
'moq_coding::hop::impl-Hop::id' fixture. The production tests are named
'typed_adapter_matches_text_parser_for_production_spike_width',
'typed_adapter_matches_text_parser_for_moq_wire_return_slice', and
'typed_adapter_matches_text_parser_for_moq_wire_nonzero_field_slice'. Each
parity test runs the independent checker and solver on both modules, compares
the internal instruction lines and verdict lists, and requires validation of
the accepted function. Replacing the spike return type with an unsupported one
is rejected by the direct adapter. Each production test also sends a well-typed
wrong module through the adapter, using the other field's load for 'width', a
constant return for 'id', and the wrong nonzero field for the synthetic fixture.
The checker refutes each on that function.

The adapter holds a typed module to the text parser's module contract: the same
attribute set, processor features, target-gated intrinsics and declared calls.
The pointer-array Node wrapper remains outside the direct adapter slice because
the independent parser still refuses pointer steps. A test breaks each module
contract rule and requires both paths to refuse it.

The focused checks were:

- 'cargo test -p mir2llvm-ir'
- 'cargo test -p mir2llvm --lib'
- 'cargo test -p mir2llvm --test translate'
- 'cargo check -p mir2llvm-tv'
- the direct-adapter parity tests in 'mir2llvm-tv/src/llvm.rs', including
  checker verdict comparisons and wrong-operand refutations
- 'opt -passes=verify -disable-output' on the typed vertical slice and linked
  artifacts
- 'just tv rattle/mir2llvm_wide' (73 x86-64 and 74 wasm32 functions validated)
- 'just tv rattle/spike rattle/moq_wire' (11/12 and 7,259/7,260 functions
  validated on x86-64/wasm32, with four unreachable functions in each
  'moq_wire' target)
- 'just tv-unit' (12 unit tests and 68 integration tests, including both
  direct-adapter tests and solver tests)

The crate-level TV subjects use the existing independent text parser. The direct
AST adapter remains a vertical-slice test, so the real-subject runs establish
current SMT validation but do not claim that those subjects have migrated to
the adapter. The adapter accepts the typed 'alloca', 'getelementptr' and load
instructions exercised by its parity fixtures, including a nonzero-offset GEP. The independent
text parser remains the source of existing subject coverage. Its instruction arms
exercised by these comparisons are the load, getelementptr and return readers
plus the function-header and attribute readers. None can be retired while the
handoff is additive. Unsupported target semantics still fail by construct name.

## Build measurements

The existing 'just llvm-bench compile --runs 1 --cgus 1,64 moq_wire' lane was
attempted through 'nix develop --command quest gate'. It stopped before printing
rows because this host reports '<not supported>' for the requested perf
instruction/cycle counters. The stage table below uses '/usr/bin/time' and the
same release examples instead. It records wall time, user CPU, system CPU and
peak RSS, so it does not claim the unavailable instruction/cycle counters.

The available wall/user/system/peak-RSS measurements were collected with
'/usr/bin/time' on the same x86-64 host and LLVM 23.1.6. They are single-run
smoke measurements.

| operation | wall | user | sys | peak RSS |
| --- | ---: | ---: | ---: | ---: |
| MIR decode/lower + emit to discard | 0.50 s | 0.42 s | 0.07 s | 100,764 KiB |
| MIR decode/lower + emit and write 9.9 MB '.ll' | 0.53 s | 0.44 s | 0.07 s | 100,772 KiB |
| hosted 'moq_wire', 1 unit, '-O3' | 21.05 s | 19.79 s | 0.90 s | 174,608 KiB |
| hosted 'moq_wire', 64 units, '-O3' | 5.52 s | 57.74 s | 8.14 s | 401,768 KiB |
| runtime 'clang -S -emit-llvm' | 0.23 s | 0.15 s | 0.09 s | 115,108 KiB |
| full program '.ll' parse to bitcode | 0.93 s | 0.79 s | 0.12 s | 133,508 KiB |
| full program 'llvm-link' with textual runtime | 1.03 s | 0.93 s | 0.08 s | 115,852 KiB |
| full program 'llvm-link' with bitcode runtime | 0.77 s | 0.68 s | 0.07 s | 117,508 KiB |
| full program 'opt default<O3>' after text link | 11.36 s | 11.07 s | 0.10 s | 159,936 KiB |
| full program 'opt default<O3>' after bitcode link | 11.57 s | 11.21 s | 0.17 s | 157,412 KiB |
| full program 'llc -O3' after text link | 4.25 s | 4.12 s | 0.05 s | 126,748 KiB |
| full program 'llc -O3' after bitcode link | 4.57 s | 4.37 s | 0.11 s | 124,580 KiB |
| hosted 1-unit subprocesses, summed | 19.33 s | 19.10 s | 0.69 s | 174,608 KiB |
| hosted 64-unit subprocesses, summed | 34.90 s | 55.68 s | 6.25 s | 401,768 KiB |

The optimized bitcode and objects from the text and bitcode link paths were
byte-identical in this sample. The hosted rows are one run each. The 64-unit
subprocess sum includes 67 parallel 'opt' invocations and two linker invocations,
so summed CPU exceeds wall time. The full program parse-only run is 0.93 s of a
21.05 s one-unit wall build, and runtime compilation is 0.23 s. This bounds the
direct parse and runtime-compile share below 6% in the one-unit sample. The
remaining 'opt' and 'llc' rows are optimization and code generation, not text
parsing alone. The 20% threshold for all subprocess and text-I/O work is therefore
not exceeded by the measured parse/runtime portion, while a perfect split of
parallel process startup from optimization is unavailable on this host.

## Decisions

1. **Full 'mir2llvm' plus 'mir2llvm-tv' migration: NO-GO for this PR.**
   The typed syntax boundary now emits the selected production slice and Node
   callback wrappers, while the direct adapter and text parser have parity tests
   for the accepted instruction families. The remaining globals, metadata,
   atomics, aggregate operations, Python and web helper templates remain raw.
   Retiring the text parser now would widen the unvalidated surface. Continue with incremental
   instruction-family migrations after each family has direct-adapter parity and
   an LLVM verifier check.
2. **In-process 'libLLVM': NO-GO for this PR.** The direct parse/runtime portion
   is below the 20% threshold in the measured one-unit build, and optimization and
   code generation dominate the subprocess rows. Keep subprocess boundaries.

## Claim boundary

- **Proven by Rattle:** the pinned 64-bit Rattle MIR and its existing AnTT
  contracts. This spike changes no Rattle proof.
- **SMT-validated by 'mir2llvm-tv':** only the crates and instruction families
  covered by the existing checker. The direct adapter test checks syntax
  conversion parity, not a new SMT proof.
- **Tested only:** typed AST construction and printing, direct adapter
  conversion, LLVM verifier acceptance, runtime bitcode caching and the
  measurements above.

## Revert

The spike reached a **Full migration: NO-GO** verdict and its implementation was removed from the toolchain. The empirical measurements and verification boundary above remain the record for future work. The reverted implementation is available in commit `ae5a4411d` (the final spike update). No typed AST, direct `mir2llvm-tv::llvm::from_ir` adapter, or `runtime.bc` cache remains in the build path.
