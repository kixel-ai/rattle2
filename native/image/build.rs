//! Links the names that the program imports, one of which is `main`.

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let imports = format!("{root}/../../.tmp/proofs/native_ffi.foreign/imports.o");
    println!("cargo::rerun-if-changed={imports}");
    println!("cargo::rustc-link-arg-bins={imports}");
}
