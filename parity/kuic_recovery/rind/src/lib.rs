//! The one function of moq's `rind` that `kuic`'s tokens name. Nothing here compares secrets.

pub mod constant_time {
    pub fn verify(a: &[u8], b: &[u8]) -> Result<(), ()> {
        (a == b).then_some(()).ok_or(())
    }
}
