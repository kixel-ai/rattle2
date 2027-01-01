#[path = "src/wasm.rs"]
mod wasm;

fn main() {
    wasm::check_wasm();
}
