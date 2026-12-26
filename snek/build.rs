//! Tells `snek rs` which translator it has, so that only an edit of that makes the Rust that it keeps stale.

#[path = "build/translator.rs"]
mod translator;

use std::{env, path::Path};

fn main() {
    let here = env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let root = Path::new(&here).parent().expect("the checkout");
    let (digest, read) = translator::digest(root).expect("the sources of mir2rs");
    for path in read {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build");
    println!("cargo::rustc-env=SNEK_TRANSLATOR_DIGEST={digest}");
}
