# [S] Retire kodecs_h264 and h264_transform shadow ports after kodecs graduation

## Goal

Delete the graduated H.264 shadow ports (`rattle/kodecs_h264`, `rattle/h264_transform`), their materialized crates (`generated/kodecs_h264`, `generated/h264_transform`), `parity/kodecs_syntax`, `mir2llvm/bench/bench_h264_transform`, and the `[upstream.kodecs]` pins in [`snek.toml`](/snek.toml) now that [`moq-dev/kodecs#899`](https://github.com/moq-dev/kodecs/pull/899) and [`moq-dev/kodecs#900`](https://github.com/moq-dev/kodecs/pull/900) have both merged on `moq-dev/kodecs` `main` (2026-12-30), repointing `rattle/mux_size` onto `[external.kodecs_h264]` and migrating test/bench fixtures onto permanent crates.

Non-goals: modifying `moq-dev/kodecs` itself, retiring `av1_sequence` or `moq_mux_*` shadow ports (tracked separately), or weakening `mir2llvm-tv` or `mir2rs` test coverage.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Retire `rattle/kodecs_h264`, `rattle/h264_transform`, `generated/{kodecs_h264,h264_transform}`, `parity/kodecs_syntax`, and `[upstream.kodecs]` pins (~8.6k LOC) once [`multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md) allows `[external.kodecs_h264]` to point at `path = "kodecs-h264"`, now that `moq-dev/kodecs#899` and `#900` both landed (rejected: leaving graduated H.264 shadow ports frozen in `snek`).

Verified baseline on `main`:
- Only one in-tree Rattle crate depends on `kodecs_h264`: [`rattle/mux_size/snek.toml`](/rattle/mux_size/snek.toml) (`use kodecs_h264::sps::SpsMetadata;` at [`rattle/mux_size/src/size.rt:7`](/rattle/mux_size/src/size.rt#L7)). No in-tree Rattle crate depends on `h264_transform`.
- `moq-dev/kodecs` `main` hosts `kodecs-h264/snek.toml` (crate name `kodecs_h264`, depending on `rbsp`) and `kodecs-h265/snek.toml` at top-level directories, with `rattle/rbsp` under `rattle/`.
- [`parity/kodecs_syntax/Cargo.toml`](/parity/kodecs_syntax/Cargo.toml) tests only `kodecs-h264`, so the entire `parity/kodecs_syntax` directory and all three `[upstream.kodecs.pins]` entries (`h264`, `h264-kernels`, `syntax`) in [`snek.toml`](/snek.toml) become dead once `kodecs_h264` and `h264_transform` are retired.
- Other in-repo references to migrate or remove:
  - [`mir2llvm/bench/bench_h264_transform`](/mir2llvm/bench/bench_h264_transform/snek.toml) and [`mir2llvm/bench/bench.py:48`](/mir2llvm/bench/bench.py#L48)
  - [`mir2llvm/tests/kit/replay.rs:39`](/mir2llvm/tests/kit/replay.rs#L39) (`h264_transform`)
  - [`mir2rs/tests/sets.rs:152`](/mir2rs/tests/sets.rs#L152) (`kodecs_h264::nal::split_annex_b` / `Nalu::next`) and [`mir2rs/Cargo.toml`](/mir2rs/Cargo.toml)
  - [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) (`["rattle/h264_transform"]` and `["rattle/kodecs_h264"]`), [`just/parity.just`](/just/parity.just), [`nix/fmt.nix`](/nix/fmt.nix), `.gitattributes`, `COPYRIGHT`, [`Cargo.toml`](/Cargo.toml), [`Cargo.lock`](/Cargo.lock), [`quest.toml`](/quest.toml), and [`README.md`](/README.md) / [`docs/`](/docs/catalog.md).

Implementation steps:

1. **Repoint `rattle/mux_size` onto `moq-dev/kodecs` via `[external.kodecs_h264]`:**
   - Advance `[external.rbsp]`, `[external.kodecs_h265]` (updating its `path` to `"kodecs-h265"` if moved on the chosen commit), and add `[external.kodecs_h264]` (`path = "kodecs-h264"`) in root [`snek.toml`](/snek.toml) all to one shared landed `moq-dev/kodecs` commit SHA so `snek` never sees duplicate `rbsp` crates across commits.
   - Verify `rattle/mux_size` still compiles and proves against `kodecs_h264::sps::SpsMetadata` (if `moq-dev/kodecs` changed the `SpsMetadata` path or signature, update `rattle/mux_size/src/size.rt` accordingly), then re-prove and upload `mux_size` (and any affected dependents) with `just mir --upload`.
2. **Migrate unique `mir2llvm` and `mir2rs` fixture coverage onto permanent crates:**
   - In [`mir2llvm/tests/kit/replay.rs`](/mir2llvm/tests/kit/replay.rs) and [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs), replace the `h264_transform` / `kodecs_h264` entries with permanent SIMD/slice fixtures (`wire_simd`, `fir`, or `slab`) that exercise the same SIMD / borrowed-iterator lowering shapes without depending on a shadow port.
   - Remove `mir2llvm/bench/bench_h264_transform` and its entry in [`mir2llvm/bench/bench.py`](/mir2llvm/bench/bench.py) (keeping permanent SIMD benchmarks in `bench.py`).
3. **Delete the shadow ports, generated crates, and parity harness:**
   - Delete `rattle/kodecs_h264`, `rattle/h264_transform`, `generated/kodecs_h264`, `generated/h264_transform`, and `parity/kodecs_syntax`.
   - Remove `[upstream.kodecs]` from [`snek.toml`](/snek.toml), the `kodecs_h264`/`h264_transform` sections from [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml), the H.264 parity recipe from [`just/parity.just`](/just/parity.just), and dead references in [`Cargo.toml`](/Cargo.toml), [`mir2rs/Cargo.toml`](/mir2rs/Cargo.toml), [`nix/fmt.nix`](/nix/fmt.nix), `.gitattributes`, and `COPYRIGHT`.
   - Run `just quest-paths` and `just docs`.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `just prove --check` proves `mux_size` (and any dependents of external `kodecs_h264`/`kodecs_h265`/`rbsp`) against the pinned `moq-dev/kodecs` commit and uploads updated MIR.
   - **SMT-validated (`mir2llvm-tv`):** `just tv --fast` and `mir2llvm-tv --check-coverage` pass with zero stale entries.
   - **Tested only:** `cargo test -p mir2rs --test sets`, `cargo test -p mir2llvm`, `just quest-paths --check`, `just docs`, and `just ci`.

## Closes

- [Retire kodecs_h264 and h264_transform shadow ports after kodecs-h264 is fully native Rattle](https://github.com/kixel-ai/snek/issues/785)

## Required

- [Support multi-root crates patterns and hyphenated directories](/quest/m9/multi-root-and-hyphenated-crates.md) - lifts `External::check` (`snek/src/manifest.rs:46`) so `[external.kodecs_h264]` and `[external.kodecs_h265]` accept hyphenated paths (`path = "kodecs-h264"`, `path = "kodecs-h265"`)

## Hosts

- linux - proves updated `mux_size` against external `moq-dev/kodecs`, runs `mir2llvm-tv`, and runs `just ci`
