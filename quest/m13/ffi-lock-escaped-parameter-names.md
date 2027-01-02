# [S] Track emitted per-language escaped names in snek-ffi api.json locks

## Goal

Record and compare emitted per-language Python and Kotlin spellings inside [`snek-ffi/src/lock.rs`](/snek-ffi/src/lock.rs)'s existing `callers.{python,kotlin}` `Surface::AsC { lacks, has }` diff — using a single shared escaping helper with `snek-ffi/src/kotlin.rs` and `snek-ffi/src/python.rs` — without changing `Lock::new`, `contract_hash`, `native_contract_hash`, or `RULES = 4` (avoiding MIR invalidation across ~37 generated glue crates).

Specifically, record every emitted spelling that diverges from raw Rattle IR for `Language::Python` and `Language::Kotlin`:
1. **Emitted parameter names:** bare Kotlin identifiers from the shared `kotlin::parameter` helper (e.g. `base_`, `work_`, without lexical backticks) and `python::parameter` names.
2. **Emitted Kotlin record and enum-variant field names:** bare Kotlin identifiers from the shared `kotlin::field` helper.
3. **Emitted renamed type, method, and function names:** `kotlin::named` (`Snek*` class renames) and `python::escape` / `Python::segment` (escaped class, method, and free-function names), stored as an optional `"emitted_name"` field on the item entry only when it differs from the unescaped default.

Fail closed whenever a baseline `api.json` lacks those emitted spellings (matching [`docs/snek-ffi.md`](/docs/snek-ffi.md) lines 179 and 276 rather than falling back to raw-vs-raw), refresh all committed `api.json` locks once with `--lock --breaking`, update lock documentation, and add regression tests for each spelling kind and for generator-only escape transitions under unchanged MIR.

Non-goals: bumping `RULES = 4` or modifying `Lock::new` / glue `contract_hash` digests, adding a second `Surface` schema version or raw-vs-raw legacy fallback, tracking Swift-only spellings (`swift::named` `SnekString` at [`snek-ffi/src/swift.rs:66-71`](/snek-ffi/src/swift.rs#L66-L71) and record `init` field labels at [`snek-ffi/src/swift.rs:239-243`](/snek-ffi/src/swift.rs#L239-L243), which stay under `Language::C` unless Swift gets its own `Language` surface in a separate follow-up), changing C/C++/Go header ABI or Node/Web `Surface::Declares`, or modifying Kotlin/Python runtime semantics.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1039`](https://github.com/kixel-ai/snek/issues/1039)):
- ✅ Plan as an `[S]` quest in `m13` sequenced behind [`fix-ffi-cpp-and-kotlin-hygiene.md`](/quest/m9/fix-ffi-cpp-and-kotlin-hygiene.md) ([PR #1016](https://github.com/kixel-ai/snek/pull/1016)), reusing existing `Surface::AsC { lacks, has }` with fail-closed comparison and a one-time `--lock --breaking` refresh of committed `api.json` files: PR `#1016` actively edits `snek-ffi/src/kotlin.rs` (`fn parameter` and reserved names), `Surface::AsC.has` already stores per-language item overrides while keeping `Lock::new` / `RULES = 4` / `contract_hash` untouched, and zero `*-ffi-v*` release tags exist in `kixel-ai/snek` or `moq-dev/{moq,kodecs,metrics}` (and root `snek.toml` has no `[release.ffi]`). Capturing emitted parameter names, Kotlin record/variant fields, and renamed Kotlin/Python item names together migrates committed locks once (rejected: adding a versioned `Surface` variant with a raw-vs-raw legacy fallback, which fails open on generator-only breaks like PR `#1016` and adds speculative schema/migration machinery for nonexistent `*-ffi-v*` tags; immediate `[XS]` fix colliding with PR `#1016`; bloating reviewed `m9` PR `#1016`; closing a real semver-gating soundness gap).

Verified baseline on `main`:
- [`snek-ffi/src/lock.rs:1-9`](/snek-ffi/src/lock.rs#L1-L9), [`21`](/snek-ffi/src/lock.rs#L21), [`54-78`](/snek-ffi/src/lock.rs#L54-L78), [`88-131`](/snek-ffi/src/lock.rs#L88-L131), [`179-243`](/snek-ffi/src/lock.rs#L179-L243), [`344-377`](/snek-ffi/src/lock.rs#L344-L377), and [`446-539`](/snek-ffi/src/lock.rs#L446-L539): `Lock` (`RULES = 4`) and `Surface` both use `#[serde(deny_unknown_fields)]`. `Lock::of` builds `base = items(&lock.api, None)` and `native()` diffs `Surface::AsC { lacks, has }` against `items()` using raw Rattle IR `&it.name` parameters (`lock.rs:449`) and fields (`lock.rs:463`) for both `Language::Python` and `Language::Kotlin`.
- [`snek-ffi/src/header.rs:158-176`](/snek-ffi/src/header.rs#L158-L176) and [`snek-ffi/src/lock/test.rs:317-322`](/snek-ffi/src/lock/test.rs#L317-L322): `contract_hash` and `native_contract_hash` hash `Lock::new(abi.api, &abi.prefix)` (where `callers` is omitted via `skip_serializing_if = "BTreeMap::is_empty"`), explicitly guarded by `the_contract_of_c_says_nothing_of_the_others` because changing `Lock::new` invalidates committed MIR across ~37 generated glue crates.
- [`snek-ffi/src/kotlin.rs:37-51`](/snek-ffi/src/kotlin.rs#L37-L51), [`361-372`](/snek-ffi/src/kotlin.rs#L361-L372), [`520`](/snek-ffi/src/kotlin.rs#L520), [`613`](/snek-ffi/src/kotlin.rs#L613), [`snek-ffi/src/kotlin/values.rs:118`](/snek-ffi/src/kotlin/values.rs#L118), [`193`](/snek-ffi/src/kotlin/values.rs#L193), and [`snek-ffi/src/name.rs:128-144`](/snek-ffi/src/name.rs#L128-L144): Kotlin emits escaped parameter names (`kotlin::parameter`, returning backtick-quoted `` `{name}` ``), escaped record/variant fields (`kotlin::field`), and `Snek*` class renames (`kotlin::named`).
- [`snek-ffi/src/python.rs:178-187`](/snek-ffi/src/python.rs#L178-L187), [`238`](/snek-ffi/src/python.rs#L238), [`244`](/snek-ffi/src/python.rs#L244), [`818-819`](/snek-ffi/src/python.rs#L818-L819), [`957-972`](/snek-ffi/src/python.rs#L957-L972), [`snek-ffi/src/rattle/python.rs:683`](/snek-ffi/src/rattle/python.rs#L683), [`708`](/snek-ffi/src/rattle/python.rs#L708), and [`mir2llvm/src/python.rs:234-255`](/mir2llvm/src/python.rs#L234-L255): Python exposes `python::parameter` as both `.pyi`/`async def` parameter names and runtime `METH_FASTCALL | METH_KEYWORDS` (`Passes::Fast`, `0x82`) keyword-argument names, and `python::escape` / `Python::segment` for class, method, and free-function names.
- Committed locks, docs, and consumers: [`rattle/moq_wire/api.json:130`](/rattle/moq_wire/api.json#L130) (`FetchType::new_filtered` `"namespace"`), [`167-168`](/rattle/moq_wire/api.json#L167-L168) (`resolve_path`/`relative_path` `"base"`), [`198-319`](/rattle/moq_wire/api.json#L198-L319), [`ffi/api.json:88`](/ffi/api.json#L88) (`Splitter::push` `"data"`), [`109`](/ffi/api.json#L109) (`PathRef::from_fields` `"base"`), and [`162-264`](/ffi/api.json#L162-L264) all record `"has":{}` for both `"python"` and `"kotlin"`. Consumers and docs: [`docs/snek-ffi.md`](/docs/snek-ffi.md) (lines 172–180 and 276), [`snek-ffi/tests/committed.rs:33-50`](/snek-ffi/tests/committed.rs#L33-L50) (`locks`), [`snek/src/ffi.rs:217-237`](/snek/src/ffi.rs#L217-L237) / [`564`](/snek/src/ffi.rs#L564), [`snek/src/ffi/pack.rs:314-368`](/snek/src/ffi/pack.rs#L314-L368) (`check_release`), and [`snek/src/ffi_publish.rs:1061-1097`](/snek/src/ffi_publish.rs#L1061-L1097).

Implementation steps:

1. **Preserve `Lock::new`, `RULES = 4`, and glue `contract_hash` (`snek-ffi/src/lock.rs`, `snek-ffi/src/header.rs`):**
   - Do not modify `Lock::new` fields/serialization or bump `RULES = 4`. Keep all emitted per-language spelling overrides strictly inside `callers.{python,kotlin}` (`Surface::AsC { lacks, has }`, omitted by `skip_serializing_if = "BTreeMap::is_empty"` in `Lock::new`), preserving `the_contract_of_c_says_nothing_of_the_others` ([`snek-ffi/src/lock/test.rs:317-322`](/snek-ffi/src/lock/test.rs#L317-L322)) and zero MIR churn across the ~37 generated glue crates.
2. **Share one escaping source of truth (`snek-ffi/src/kotlin.rs`, `snek-ffi/src/python.rs`):**
   - Expose `pub(crate)` escaping helpers from `snek-ffi/src/kotlin.rs` (bare parameter identifier wrapped in backticks by `kotlin::parameter`, bare field identifier wrapped in backticks by `kotlin::field`, and `kotlin::named` type renaming) and `snek-ffi/src/python.rs` (`python::parameter`, `python::escape` / `Python::segment` for method/function/type names) so `lock.rs` and the code generators share the exact same tables with zero duplication.
   - Store bare Kotlin identifiers (e.g. `base_`) rather than backtick-quoted tokens (`` `base_` ``), because Kotlin named-argument and property source compatibility depends on the identifier rather than lexical backtick quoting.
3. **Project emitted Python and Kotlin spellings into `items()` and reuse `Surface::AsC.has` (`snek-ffi/src/lock.rs`):**
   - Thread an optional language spelling projection into `items()` (`snek-ffi/src/lock.rs:446-503`):
     - `base = items(&lock.api, None, None)` keeps raw C/IR spellings (so `Lock::items` reconstructs the exact C baseline before overlaying `has`).
     - In `native()` (`snek-ffi/src/lock.rs:344-368`), pass `Some(language)` into `items()` for `Language::Python` and `Language::Kotlin`:
       - Map every function and async-function parameter name through the language's shared parameter helper.
       - Map Kotlin record and enum-variant field names through the shared `kotlin::field` bare-identifier helper.
       - When an item's emitted Kotlin type name (`kotlin::named`) or Python class/method/free-function name (`python::escape` / `Python::segment`) differs from its unescaped default, attach `"emitted_name"` to that item's JSON object (and for a renamed opaque record, whose `base` entry is the bare string `"hidden"` at [`snek-ffi/src/lock.rs:477-483`](/snek-ffi/src/lock.rs#L477-L483), emit `{"hidden": true, "emitted_name": ...}` in the language's own items) so unrenamed items remain identical to `base` and stay out of `has`.
   - `as_c(base, &own)` (`snek-ffi/src/lock.rs:371-377`) then automatically records only the differing items in `Surface::AsC.has` with zero schema-version bloat, and `Lock::changes` / `Lock::breaks` (`snek-ffi/src/lock.rs:179-243,506-539`) fail closed both on future generator-only escape transitions and on any pre-upgrade lock whose items now emit a different spelling from their raw IR name.
4. **Refresh committed `api.json` locks, update docs, and add regression tests:**
   - Refresh all committed locks (`ffi/api.json`, `rattle/moq_wire/api.json`, `rattle/courier/api.json`, `rattle/slab/api.json`) via `snek ffi ... --lang c --lock --breaking` so `snek-ffi/tests/committed.rs:33-50` (`locks`) passes and the differing Kotlin/Python entries appear explicitly in `callers.{kotlin,python}.as_c.has`.
   - Update [`docs/snek-ffi.md`](/docs/snek-ffi.md) (lines 172–180 and 276) and the module comment in [`snek-ffi/src/lock.rs:1-9`](/snek-ffi/src/lock.rs#L1-L9) to state that `api.json` compares emitted Python and Kotlin parameter, field, and renamed item spellings (and fails closed when an older lock lacks those emitted overrides).
   - Add unit and negative-control tests in `snek-ffi/src/lock/test.rs` (and `snek/src/ffi/pack` / `snek/src/ffi_publish.rs` as applicable) covering: (a) a generator-only Kotlin or Python parameter-escape transition under unchanged MIR caught as a break, (b) Kotlin record/variant field-escape and Kotlin `Snek*` / Python `escape` item-rename transitions under unchanged MIR caught as breaks, (c) fail-closed refusal when comparing a pre-upgrade raw-name lock against a lock with emitted overrides (and on unknown fields or omitted languages), (d) deterministic ordering in `Lock::text()`, and (e) byte-identical `Lock::new` / `contract_hash` / `native_contract_hash`.
5. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (`Lock::new`, `RULES = 4`, `contract_hash`, and generated glue crates are untouched).
   - **Tested only:** `cargo test -p snek-ffi -p snek` (including `snek-ffi/tests/committed.rs` `locks` and `glue`), `just fix`, `python3 docs/catalog.py --check`, and `nix develop --command quest gate just ci`.

## Required

- [Harden C++ callback fallback exhaustiveness and Kotlin reserved/pack checks](/quest/m9/fix-ffi-cpp-and-kotlin-hygiene.md) - PR #1016 modifies `snek-ffi/src/kotlin.rs` parameter escaping and reserved names; sequence lock-schema tracking after it lands

## Closes

- [Track emitted per-language escaped parameter names in snek-ffi api.json locks](https://github.com/kixel-ai/snek/issues/1039)

## Related

- [Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - Wave 4 native-Rattle port carries forward the shared per-language escaping helpers in `lock.rs`
- [Port snek-ffi core and C/C++/Go/Swift generators to proven native Rattle](/quest/m24/rattle-snek-ffi-c-cpp-go-swift.md) - Wave 3 native-Rattle `api.json` lock/diff port carries forward emitted per-language spellings in `Surface::AsC.has`

## Hosts

- linux - runs `snek-ffi`/`snek` unit and committed-lock tests and `just ci`
- x86_64
- aarch64
