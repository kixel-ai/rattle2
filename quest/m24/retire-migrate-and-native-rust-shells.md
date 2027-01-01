# [S] Retire migrate and native Rust shells after org-wide Rust exit

## Goal

Delete the last two non-fixture Rust crates in `kixel-ai/snek` once their external org-wide migration and graduation triggers clear:
1. Delete [`migrate/`](/migrate) (24 `.rs` files, 4,600 LOC, `ra_ap_syntax`) and [`rattle/migrate.sh`](/rattle/migrate.sh) / `just migrate` once `moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`, and `kixel-ai/snek` have finished exiting Rust.
2. Delete [`native/`](/native) (`rattle-native`, `native/bench`, `native/image`, 20 `.rs` files, 3,223 LOC) and [`rattle/native_ffi`](/rattle/native_ffi) once [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166) owns the native QUIC+TLS relay (using `kixel-ai/rind`, which stays Rust) and permanent [`rattle/courier`](/rattle/courier) covers `snek ffi` foreign Rust `staticlib` driver interop.

Non-goals: deleting minimal `crates.io` publication & FFI Rust-interop test assets (`mir2rs-rt`, `record`, `record/marks`, trimmed `stand-ins`, `rattle/courier`, `snek/tests/consumer`, and permanent `generated/*` fixtures), or retiring `kixel-ai/rind`.

## Plan

Verified baseline on `main`:
- `migrate/` is a standalone Cargo workspace (`exclude = [".tmp", "migrate"]`) used exclusively to mechanically convert Rust source files into `.rt` during migration.
- `native/` wraps `rind`/`rustls`/`rcgen` + C UDP glue solely for the `rattle/native_ffi` QUIC+TLS demo (`just native-ffi`, `just native-ffi-moq`), while `rattle/courier` (53 LOC) already serves as the permanent minimal foreign Rust `staticlib` driver fixture.

Implementation steps once `Waiting` clears:

1. **Retire `migrate/`:**
   - Remove `migrate/`, `rattle/migrate.sh`, `rattle/test_migrate.sh`, `just migrate` / `just test-migrate`, `[tests.migrate]` in `quest.toml`, and `migrate` sections in `docs/proving.md` and `docs/development.md`.
2. **Retire `native/` and `rattle/native_ffi`:**
   - Ensure `generated/kuic_connection` and `generated/kuic_endpoint` have either already retired under [`m14`](/quest/m14/README.md) or dropped their `rattle-native` dev-dependency so workspace `Cargo.toml` stays valid.
   - Confirm any unique `rind`/TLS foreign-axiom regression test is covered in `moq-dev/moq` (for [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166)) or `rattle/courier`, then remove `native/`, `rattle/native_ffi/`, `rattle/native_crypto/`, `rattle/native_udp/`, `rattle/native_kuic_provider/`, `rattle/native_moq/`, `parity/native_moq/`, `rattle/native_ffi.sh`, `just native-ffi*`, and stale `Cargo.toml`/`quest.toml` references.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unaffected.
   - **Tested only:** verify `just quest-paths`, `just docs`, `just fix`, and `nix develop --command quest gate just ci` pass cleanly, leaving zero non-fixture application or toolchain Rust anywhere in `kixel-ai/snek`.

## Required

- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - retires all 15 Rust toolchain crates first

## Waiting

- moq-dev/moq: org-wide Rust-to-Rattle migration across `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` no longer requires `migrate/`, and [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166) owns the native QUIC+TLS relay (using `kixel-ai/rind`). Check `gh issue view 15166 --repo moq-dev/moq --json state` and confirm no active Rust-to-Rattle port still depends on `just migrate`.

## Related

- [`moq-dev/moq#15166`](https://github.com/moq-dev/moq/issues/15166) - canonical home of the native QUIC+TLS relay using `kixel-ai/rind`

## Hosts

- linux - verifies workspace cleanup, `just quest-paths`, `just docs`, and `just ci`
