# [S] Track emitted per-language escaped parameter names in snek-ffi api.json locks

## Goal

Record and compare emitted per-language parameter spellings (from a single shared helper with `kotlin::parameter` and `python::parameter`) inside [`snek-ffi/src/lock.rs`](/snek-ffi/src/lock.rs)'s `callers` section without changing `Lock::new`, `contract_hash`, `native_contract_hash`, or `RULES = 4` (avoiding MIR invalidation across ~37 generated glue crates), using an explicit versioned `callers` schema and migration rule that prevents false breaking-change diffs against pre-existing tagged `api.json` release locks while catching future generator-only escape transitions in `snek ffi pack`, `snek ffi publish`, and `snek ffi --lock`, plus committed `api.json` refreshes and regression tests.

Non-goals: bumping `RULES = 4` or modifying `Lock::new` / glue `contract_hash` digests, changing C/C++/Go/Swift header ABI or Node/Web `Surface::Declares`, or modifying Kotlin/Python runtime semantics.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1039`](https://github.com/kixel-ai/snek/issues/1039)):
- ✅ Plan as an `[S]` quest in `m13` sequenced behind [`fix-ffi-cpp-and-kotlin-hygiene.md`](/quest/m9/fix-ffi-cpp-and-kotlin-hygiene.md) ([PR #1016](https://github.com/kixel-ai/snek/pull/1016)), rather than an immediate `[XS]` fix or folding into PR `#1016`: PR `#1016` actively edits `snek-ffi/src/kotlin.rs` (`fn parameter` and reserved names), `api.json` is a persisted release-gating schema with `#[serde(deny_unknown_fields)]` that must not break pre-existing `<name>-ffi-v*` tags or invalidate glue MIR, and capturing sibling Kotlin/Python escaped names in the same `callers` schema addition avoids migrating committed `api.json` locks twice (rejected: immediate `[XS]` fix colliding with PR `#1016` before settling the persisted schema/migration contract; bloating reviewed `m9` PR `#1016`; closing a real semver-gating soundness gap).

Verified baseline on `main`:
- [`snek-ffi/src/lock.rs:21`](/snek-ffi/src/lock.rs#L21), [`snek-ffi/src/lock.rs:54-78`](/snek-ffi/src/lock.rs#L54-L78), [`snek-ffi/src/lock.rs:88-131`](/snek-ffi/src/lock.rs#L88-L131), [`snek-ffi/src/lock.rs:179-243`](/snek-ffi/src/lock.rs#L179-L243), [`snek-ffi/src/lock.rs:344-377`](/snek-ffi/src/lock.rs#L344-L377), and [`snek-ffi/src/lock.rs:446-539`](/snek-ffi/src/lock.rs#L446-L539): `Lock` (`RULES = 4`) and `Surface` both use `#[serde(deny_unknown_fields)]`. `Lock::of` builds `base = items(&lock.api, None)` and `native()` diffs `Surface::AsC { lacks, has }` against `items()` using raw Rattle IR `&it.name` parameters (`lock.rs:449`) and fields (`lock.rs:463`) for both `Language::Python` and `Language::Kotlin`.
- [`snek-ffi/src/header.rs:158-176`](/snek-ffi/src/header.rs#L158-L176) and [`snek-ffi/src/lock/test.rs:317-322`](/snek-ffi/src/lock/test.rs#L317-L322): `contract_hash` and `native_contract_hash` hash `Lock::new(abi.api, &abi.prefix)` (where `callers` is omitted via `skip_serializing_if = "BTreeMap::is_empty"`), explicitly guarded by `the_contract_of_c_says_nothing_of_the_others` because changing `Lock::new` invalidates committed MIR across ~37 generated glue crates.
- [`snek-ffi/src/kotlin.rs:37-51`](/snek-ffi/src/kotlin.rs#L37-L51), [`snek-ffi/src/kotlin.rs:361-372`](/snek-ffi/src/kotlin.rs#L361-L372), [`snek-ffi/src/kotlin.rs:520`](/snek-ffi/src/kotlin.rs#L520), [`snek-ffi/src/kotlin.rs:613`](/snek-ffi/src/kotlin.rs#L613), [`snek-ffi/src/kotlin/values.rs:118`](/snek-ffi/src/kotlin/values.rs#L118), [`snek-ffi/src/kotlin/values.rs:193`](/snek-ffi/src/kotlin/values.rs#L193), and [`snek-ffi/src/name.rs:128-144`](/snek-ffi/src/name.rs#L128-L144): Kotlin emits escaped parameter names (`kotlin::parameter`, returning backtick-quoted `` `{name}` ``), escaped fields (`kotlin::field`), and `Snek*` class renames (`kotlin::named`).
- [`snek-ffi/src/python.rs:186`](/snek-ffi/src/python.rs#L186), [`snek-ffi/src/python.rs:238`](/snek-ffi/src/python.rs#L238), [`snek-ffi/src/python.rs:244`](/snek-ffi/src/python.rs#L244), [`snek-ffi/src/python.rs:818-819`](/snek-ffi/src/python.rs#L818-L819), [`snek-ffi/src/python.rs:957-972`](/snek-ffi/src/python.rs#L957-L972), [`snek-ffi/src/rattle/python.rs:683`](/snek-ffi/src/rattle/python.rs#L683), [`snek-ffi/src/rattle/python.rs:708`](/snek-ffi/src/rattle/python.rs#L708), and [`mir2llvm/src/python.rs:234-255`](/mir2llvm/src/python.rs#L234-L255): Python exposes `python::parameter` as both `.pyi`/`async def` parameter names and runtime `METH_FASTCALL | METH_KEYWORDS` (`Passes::Fast`, `0x82`) keyword-argument names, and `python::escape` for class/method/function names. (By contrast, C/C++/Go/Swift share `Language::C` where `changes_of_c` already diffs `outline(&Abi)` with `name::escape`/`name::parameter`, and Swift function parameters use unnamed `_ {v}` labels at [`snek-ffi/src/swift.rs:689`](/snek-ffi/src/swift.rs#L689) except record `init` fields at [`snek-ffi/src/swift.rs:239-243`](/snek-ffi/src/swift.rs#L239-L243).)
- Committed locks and consumers: [`rattle/moq_wire/api.json:130`](/rattle/moq_wire/api.json#L130) (`FetchType::new_filtered` `"namespace"`), [`rattle/moq_wire/api.json:167-168`](/rattle/moq_wire/api.json#L167-L168) (`resolve_path`/`relative_path` `"base"`), [`rattle/moq_wire/api.json:198-319`](/rattle/moq_wire/api.json#L198-L319), [`ffi/api.json:88`](/ffi/api.json#L88) (`Splitter::push` `"data"`), [`ffi/api.json:109`](/ffi/api.json#L109) (`PathRef::from_fields` `"base"`), and [`ffi/api.json:162-264`](/ffi/api.json#L162-L264) all record `"has":{}` for both `"python"` and `"kotlin"`. Consumers enforcing `api.json`: [`snek-ffi/tests/committed.rs:33-50`](/snek-ffi/tests/committed.rs#L33-L50) (`locks`), [`snek/src/ffi.rs:217-237`](/snek/src/ffi.rs#L217-L237) / [`564`](/snek/src/ffi.rs#L564), [`snek/src/ffi/pack.rs:314-368`](/snek/src/ffi/pack.rs#L314-L368) (`check_release`), and [`snek/src/ffi_publish.rs:1061-1097`](/snek/src/ffi_publish.rs#L1061-L1097).

Implementation steps:

1. **Preserve `Lock::new`, `RULES = 4`, and glue `contract_hash` (`snek-ffi/src/lock.rs`, `snek-ffi/src/header.rs`):**
   - Do not modify `Lock::new` fields/serialization or bump `RULES = 4`. Keep all emitted per-language spelling data strictly inside `callers` (which remains omitted by `skip_serializing_if = "BTreeMap::is_empty"` in `Lock::new`), preserving `the_contract_of_c_says_nothing_of_the_others` ([`snek-ffi/src/lock/test.rs:317-322`](/snek-ffi/src/lock/test.rs#L317-L322)) and zero MIR churn across the ~37 generated glue crates.
2. **Share one escaping source of truth and settle Kotlin backticks + sibling escaped names (`snek-ffi/src/kotlin.rs`, `snek-ffi/src/python.rs`, `snek-ffi/src/lock.rs`):**
   - Expose `pub(crate)` escaping helper(s) from `snek-ffi/src/kotlin.rs` and `snek-ffi/src/python.rs` reused directly by `snek-ffi/src/lock.rs` (zero duplicate keyword/collision tables).
   - Store bare Kotlin identifiers (e.g. `base_`, from a shared helper that `kotlin::parameter` wraps in backticks `` `{name}` ``) rather than raw backtick-quoted source tokens, because Kotlin named-argument source compatibility depends on the identifier itself rather than lexical backtick quoting (avoiding false breaks if non-keyword backtick quoting ever changes).
   - In the same `callers` schema addition, evaluate and include sibling per-language escaped identifiers that diverge from raw IR — Kotlin/Python escaped fields (`kotlin::field`, `python::escape` on methods/classes) and Kotlin `Snek*` class renames (`kotlin::named`, expanded in PR `#1016`) — so committed `api.json` locks migrate once rather than twice.
3. **Version `Surface` inside `callers` with explicit legacy-baseline compatibility and fail-closed validation (`snek-ffi/src/lock.rs`):**
   - Keep legacy `Surface::AsC { lacks, has }` deserializable under `#[serde(deny_unknown_fields)]` for pre-existing release tags, and introduce an explicit versioned `Surface` variant (or explicitly schema-marked field inside `callers.{python,kotlin}`, still under `#[serde(deny_unknown_fields)]`) that records emitted per-language spellings alongside the raw C `api`.
   - Define exact comparison semantics in `Lock::changes` / `Lock::breaks` (`snek-ffi/src/lock.rs:179-243,506-539`) for `snek ffi pack`, `snek ffi publish`, and `snek ffi --lock`:
     - **New vs New:** Compare emitted spellings against emitted spellings, flagging any generator-only escape transition under unchanged MIR as a breaking change.
     - **Legacy baseline (`old` without emitted spellings) vs New (`now` with emitted spellings):** Fall back to raw-vs-raw comparison ONLY on this legacy-baseline edge so pre-existing `<name>-ffi-v*` release tags do not trigger false breaking diffs while real MIR/API changes are still caught.
     - **Fail closed:** Reject unknown fields, malformed new-format surfaces, omitted requested languages, or schema downgrades (`old` carrying emitted spellings compared against `now` lacking them).
4. **Refresh committed `api.json` locks and add regression tests:**
   - Refresh all committed locks (`ffi/api.json`, `rattle/moq_wire/api.json`, `rattle/courier/api.json`, `rattle/slab/api.json`) via `snek ffi ... --lang c --lock` so `snek-ffi/tests/committed.rs:33-50` (`locks`) passes.
   - Add unit and negative-control tests in `snek-ffi/src/lock/test.rs` (and `snek/src/ffi/pack` / `snek/src/ffi_publish.rs` as applicable) covering: (a) a generator-only Kotlin or Python parameter-escape transition under unchanged MIR caught as a break, (b) legacy pre-upgrade `api.json` baseline compared against a new-format lock producing zero false breaks on unchanged items while still catching real API breaks, (c) fail-closed refusal on malformed/unknown-field/missing-language/downgraded new-format locks, (d) deterministic ordering in `Lock::text()`, and (e) byte-identical `Lock::new` / `contract_hash` / `native_contract_hash`.
5. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (`Lock::new`, `RULES = 4`, `contract_hash`, and generated glue crates are untouched).
   - **Tested only:** `cargo test -p snek-ffi -p snek` (including `snek-ffi/tests/committed.rs` `locks` and `glue`), `just fix`, and `nix develop --command quest gate just ci`.

## Required

- [Harden C++ callback fallback exhaustiveness and Kotlin reserved/pack checks](/quest/m9/fix-ffi-cpp-and-kotlin-hygiene.md) - PR #1016 modifies `snek-ffi/src/kotlin.rs` parameter escaping and reserved names; sequence lock-schema tracking after it lands

## Closes

- [Track emitted per-language escaped parameter names in snek-ffi api.json locks](https://github.com/kixel-ai/snek/issues/1039)

## Related

- [Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - Wave 4 native-Rattle port carries forward the updated lock format and shared per-language escaping helpers
- [Port snek-ffi core and C/C++/Go/Swift generators to proven native Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) - Wave 3 native-Rattle `api.json` lock/diff port carries forward the updated `callers` surface schema

## Hosts

- linux - runs `snek-ffi`/`snek` unit and committed-lock tests and `just ci`
- x86_64
- aarch64
