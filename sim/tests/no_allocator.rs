//! That nobody believes to test without memory while Rust's own allocator still gives some.

#[test]
#[should_panic(expected = "FaultAlloc isn't the global allocator")]
fn it_has_to_be_installed() {
    sim::starved(|| ());
}
