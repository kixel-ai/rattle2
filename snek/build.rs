//! Puts all that `snek` needs of this repository into it, so that it runs in any other. `src/bundle.rs` says what each is for.
//!
//! It also tells `snek rs` which translator it has, so that only an edit of that makes the Rust that it keeps stale.

#[path = "build/translator.rs"]
mod translator;
#[path = "build/worker.rs"]
mod worker;

use sha2::Digest as _;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs, io};

/// Files and folders, by their paths in this repository.
const BUNDLED: &[&str] = &[
    // A step of a proof sees these, or what they compile.
    "rattle/corpus/join",
    "rattle/interpret",
    "rattle/lines/src",
    "rattle/mirtext",
    "rattle/hosted/pack.py",
    "rattle/hosted/compiler.py",
    "rattle/hosted/make.py",
    "rattle/hosted/src",
    "rattle/interpret.sh",
    "rattle/lines/make.py",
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
    "rattle/jni_raw",
    "rattle/napi_raw",
    "rattle/napi_values",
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
    // The pins.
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

    // Without this feature there is no `snek rs`, and such a build doesn't depend on its translator.
    if env::var_os("CARGO_FEATURE_RS").is_some() {
        let (digest, read) = translator::digest(root)?;
        for path in read {
            println!("cargo::rerun-if-changed={}", path.display());
        }
        println!("cargo::rustc-env=SNEK_TRANSLATOR_DIGEST={digest}");
    }
    let (hosted, read) = translator::hosted_digest(root)?;
    for path in read {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    println!("cargo::rustc-env=SNEK_HOSTED_DIGEST={hosted}");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build");
    let worker = worker::digest(root)?;
    for path in worker::SOURCES.iter().copied().chain(["Cargo.lock"]) {
        println!("cargo::rerun-if-changed={}", root.join(path).display());
    }
    println!("cargo::rustc-env=SNEK_WORKER_DIGEST={worker}");
    for (name, paths) in [
        (
            "SNEK_SANDBOX_DIGEST",
            &[
                "snek/src/sandbox.rs",
                "snek/src/sandbox/process.rs",
                "snek/src/sandbox/parent.rs",
                "snek/src/sandbox/stage.rs",
                "snek/src/sandbox/execute.rs",
                "snek/src/files.rs",
                "snek/src/sandbox/run.rs",
                "snek/src/image.rs",
                "snek/src/unix.rs",
                // The native runner stages proof steps itself.
                "rattle/snek_runner/process.c",
                "rattle/snek_runner/src/foreign.rt",
                "rattle/snek_runner/src/job.rt",
                "rattle/snek_runner/src/process.rt",
            ][..],
        ),
        ("SNEK_PRINT_DIGEST", worker::PRINT),
        ("SNEK_INTERPRET_DIGEST", worker::INTERPRET),
        ("SNEK_LINES_DIGEST", worker::LINES),
    ] {
        let digest = digest_files(root, paths)?;
        for path in paths {
            println!("cargo::rerun-if-changed={}", root.join(path).display());
        }
        println!("cargo::rustc-env={name}={digest}");
    }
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
        // Python's own, which no step reads.
        names.retain(|it| it != "__pycache__" && it != "mir");
        for name in names {
            add(root, &format!("{path}/{name}"), table)?;
        }
        return Ok(());
    }
    writeln!(table, "    ({path:?}, include_bytes!({whole:?})),").expect("a String takes any text");
    Ok(())
}

fn digest_files(root: &Path, paths: &[&str]) -> io::Result<String> {
    let mut hasher = sha2::Sha256::new();
    for path in paths {
        hasher.update(path.as_bytes());
        hasher.update(fs::read(root.join(path))?);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|it| format!("{it:02x}"))
        .collect())
}
