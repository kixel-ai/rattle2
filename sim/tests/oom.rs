//! That a thread without memory is told so, and gets its memory back.

use sim::{FaultAlloc, held, starved};

#[global_allocator]
static HEAP: FaultAlloc = FaultAlloc;

#[test]
fn allocations_fail_until_there_is_memory() {
    let mut bytes: Vec<u8> = Vec::with_capacity(8);
    let (results, refused) = starved(|| {
        [
            Vec::<u8>::new().try_reserve_exact(9),
            bytes.try_reserve_exact(100),
            // It has room for these.
            bytes.try_reserve_exact(8),
        ]
    });
    assert_eq!(results.map(|it| it.is_ok()), [false, false, true]);
    assert_eq!(refused, 2);
    bytes.try_reserve_exact(100).expect("there is memory again");
}

#[test]
fn what_is_held_is_counted() {
    let before = held();
    let mut bytes = vec![0u8; 100];
    assert_eq!(held() - before, 100);
    bytes.reserve_exact(200);
    assert_eq!(held() - before, 300);
    drop(bytes);
    assert_eq!(held(), before);
}
