# [S] Upgrade just migrate to drop test modules, accept crate dependencies, and bound impl Trait

## Goal

Fix the `just migrate` gaps discovered in the `moq-auth` and `kuic` trials so migrating real multi-crate Rust modules to native Rattle stops tripping on `#[cfg(test)]` / `#[path]` / `cfg(not(test))` modules, supports local crate dependencies, and adds `+ Drop` / removes `?Sized` on `impl Trait` and associated iterator types automatically.

## Plan

- Update `migrate strip` to remove `#[cfg(test)]` modules (including ones holding custom test attribute macros like `#[kio::test]` or `#[path]` test fixtures) and handle `cfg(not(test))` / `cfg_attr(test, ...)` cleanly.
- Extend `rattle/migrate.sh` to accept dependency crate paths (`--dep` / workspace metadata) and pass them through to `rattle/prove.sh` so multi-crate stacks (`moq-auth`, `kuic`, `moq-archive`) migrate in one pass.
- Extend `migrate bounds` to strip `?Sized` from `impl Trait` arguments and add `+ Drop` bounds on returned `impl Trait` and `I::IntoIter` associated types where Rattle asks for them.
- Add regression tests covering each of the three fixes and verify `just ci` passes.

## Closes

- https://github.com/kixel-ai/rattle2/issues/29

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
