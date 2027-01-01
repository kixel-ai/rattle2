//! Heap constructors for a type larger than the wasm stack can hold twice.

#[path = "../../oom.rs"]
mod oom;

use mir2rs_portability::Bulk;

#[test]
fn fallible_zeroed_blocks() {
    let mut one = oom::sweep(Bulk::try_zeroed_box, 1);
    assert_eq!(one.swap(7), 0);
    assert_eq!(one.mark(1, 2), (false, false));
    for len in [0, 1, 4] {
        let mut many = oom::sweep(|| Bulk::try_zeroed_vec(len), usize::from(len != 0));
        assert_eq!(many.len(), len);
        for item in &mut many {
            assert_eq!(item.swap(7), 0);
            assert_eq!(item.mark(1, 2), (false, false));
        }
    }
    assert!(Bulk::try_zeroed_vec(usize::MAX).is_err());
}
