//! Puts all that `snek` needs of this repository into it, so that it runs in any other. `src/bundle.rs` says what each is for.
//!
//! It also tells `snek rs` which translator it has, so that only an edit of that makes the Rust that it keeps stale.

#[path = "build/translator.rs"]
mod translator;

use std::fmt::Write;
use std::path::Path;
use std::{env, fs, io};

/// Files and folders, by their paths in this repository.
const BUNDLED: &[&str] = &[
    // A step of a proof sees these, or what they compile.
    "rattle/corpus/join",
    "rattle/interpret",
    "rattle/interpret.sh",
    "rattle/lines",
    "rattle/mirtext",
    "rattle/print.sh",
    "rattle/steps.py",
    // Crates that those of any repository can use.
    "rattle/ffi_free",
    "rattle/ffi_parked",
    "rattle/ffi_runtime",
    "rattle/cpython",
    "rattle/cpython_glue",
    "rattle/cpython_raw",
    "rattle/cpython_values",
    "rattle/history",
    "rattle/record",
    // The native runner, including what links it. Setup proves this copy even in a repository with crates of the same names.
    "rattle/sha256",
    "rattle/snek_key",
    "rattle/snek_ledger",
    "rattle/snek_plan",
    "rattle/snek_builds",
    "rattle/snek_schedule",
    "rattle/snek_standing",
    "rattle/snek_runner",
    "rattle/sandbox.sh",
    "rattle/snek.sh",
    // The pins, and what Nix makes the sandbox's /usr of.
    "flake.lock",
    "flake.nix",
    "nix/rattle-root.nix",
    "nix/shells/default.nix",
    "snek.toml",
];

fn main() -> io::Result<()> {
    let own = env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let root = Path::new(&own).parent().expect("it is in the repository");
    let mut table = "&[\n".to_owned();
    for &path in BUNDLED {
        println!("cargo::rerun-if-changed={}", root.join(path).display());
        add(root, path, &mut table)?;
    }
    println!("cargo::rerun-if-env-changed=SNEK_VERSION");
    table.push_str("]\n");
    let out = env::var_os("OUT_DIR").expect("Cargo sets it");
    fs::write(Path::new(&out).join("bundle.rs"), table)?;

    let (digest, read) = translator::digest(root)?;
    for path in read {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build");
    println!("cargo::rustc-env=SNEK_TRANSLATOR_DIGEST={digest}");
    Ok(())
}

/// Adds this file, or all below this folder, in the order of their names.
fn add(root: &Path, path: &str, table: &mut String) -> io::Result<()> {
    let whole = root.join(path);
    if whole.is_dir() {
        let mut names = Vec::new();
        for entry in fs::read_dir(&whole)? {
            let name = entry?.file_name();
            names.push(name.into_string().expect("our names are UTF-8"));
        }
        names.sort();
        // Python's own and the results of a translation, which no step of a proof reads.
        names
            .retain(|it| it != "__pycache__" && !(it == "mir" && path.starts_with("rattle/snek_")));
        for name in names {
            add(root, &format!("{path}/{name}"), table)?;
        }
        return Ok(());
    }
    writeln!(table, "    ({path:?}, include_bytes!({whole:?})),").expect("a String takes any text");
    Ok(())
}
