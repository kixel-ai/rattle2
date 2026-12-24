//! Checks rattle-cat's cryptography against others, as programs that Rattle proved: Wycheproof's vectors, random inputs
//! that `rind` and `aws-lc` get as well, and handshakes with `rustls` in both directions. Those programs are code that
//! nobody here trusts, so each runs in the sandbox, and this only reads and writes its text.
//!
//! `parity-crypto check COUNT SEED` runs them all, with COUNT random inputs of each kind. `parity-crypto bench` is the
//! part of rattle/corpus/bench.py that is Rust.

mod bench;
mod driver;
mod handshake;
mod libraries;
mod random;
mod wycheproof;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        ["check", count, seed] => {
            let (count, seed) = (count.parse().expect("COUNT"), seed.parse().expect("SEED"));
            wycheproof::check();
            random::check(count, seed);
            handshake::check();
        }
        ["bench", library, fixtures, operation, count] => bench::run(
            library,
            fixtures,
            operation.parse().expect("OPERATION"),
            count.parse().expect("COUNT"),
        ),
        _ => {
            panic!("usage: parity-crypto check COUNT SEED | bench LIBRARY FIXTURES OPERATION COUNT")
        }
    }
}
