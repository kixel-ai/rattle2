#[path = "src/wasm.rs"]
mod wasm;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/wasm.rs");
    wasm::check_wasm();
}
