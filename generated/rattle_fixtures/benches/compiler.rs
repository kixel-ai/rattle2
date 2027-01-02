//! Read the same hosted compiler package including shims on both paths.
use std::hint::black_box;
use swole::bench;

fn input() -> Box<[u8]> {
    let file = std::env::var_os("SNEK_COMPILER_JSON")
        .expect("set SNEK_COMPILER_JSON to rattle.hosted.json from just packages");
    let bytes = std::fs::read(file).unwrap();
    let count = rattle_ir::pkg::hosted(&bytes).unwrap().functions.len();
    assert_ne!(count, 0);
    assert_eq!(rattle_fixtures::hosted(&bytes), count as u64);
    bytes.into_boxed_slice()
}

#[bench(setup = input)]
fn native_ir(bytes: &mut [u8]) -> u64 {
    rattle_fixtures::hosted(black_box(bytes))
}

#[bench(setup = input)]
fn rust_ir(bytes: &mut [u8]) -> usize {
    rattle_ir::pkg::hosted(black_box(bytes))
        .unwrap()
        .functions
        .len()
}

fn main() {
    swole::main();
}
