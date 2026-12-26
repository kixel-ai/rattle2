//! The foreign code that a native Rattle program calls: [`tls`] is `rustls` and `rind`, and [`udp`] is C.
//!
//! Rattle proves nothing here. It takes each function's contract, in `rattle/native_crypto` and `rattle/native_udp`, as an
//! axiom, and `tests/` tries those on the real functions.

pub mod provider;
pub mod tls;
#[cfg(target_os = "linux")]
pub mod udp;
