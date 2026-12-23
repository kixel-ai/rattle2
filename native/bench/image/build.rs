//! Links the names that the library imports, and those that it exports.

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let imports = format!("{root}/../../../.tmp/proofs/native_bench-unproved.foreign/imports.o");
    println!("cargo::rerun-if-changed={imports}");
    println!("cargo::rustc-link-arg-cdylib={imports}");
    // Rattle's libraries have to stay loaded.
    println!("cargo::rustc-link-arg-cdylib=-Wl,-z,nodelete");
}
