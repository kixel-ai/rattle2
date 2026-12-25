//! Compares the reader of `snek.toml` in Rattle with Rust's: with the `toml` crate on what a text says, and with `snek` on what a
//! manifest does.

extern crate alloc;

#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;

mod answer;
mod every;
mod files;
mod sources;
mod text;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How often each thing was seen.
type Seen = BTreeMap<&'static str, usize>;

fn check(seen: &Seen, wanted: &[(&str, usize)]) {
    for (name, least) in wanted {
        assert!(
            seen.get(name).is_some_and(|it| it >= least),
            "{name}: {seen:?}"
        );
    }
}

/// The checkout, wherever it was built.
fn root() -> PathBuf {
    let here = std::env::var_os("CARGO_MANIFEST_DIR").expect("a test that Cargo runs");
    Path::new(&here).parent().expect("above parity/").to_owned()
}

/// Every `snek.toml` in rattle/, with its folder there.
fn manifests() -> Vec<(String, String)> {
    fn find(folder: &Path, name: &str, found: &mut Vec<(String, String)>) {
        if let Ok(text) = std::fs::read_to_string(folder.join("snek.toml")) {
            found.push((name.to_owned(), text));
        }
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let entry = entry.expect("an entry");
            let part = entry.file_name().into_string().expect("UTF-8");
            if entry.file_type().expect("a kind").is_dir() && part != "mir" {
                let name = if name.is_empty() {
                    part
                } else {
                    format!("{name}/{part}")
                };
                find(&entry.path(), &name, found);
            }
        }
    }
    let mut found = Vec::new();
    find(&root().join("rattle"), "", &mut found);
    found.sort();
    found
}
