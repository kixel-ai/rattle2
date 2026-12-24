//! moq-net's own priority queue, which `rattle/moq_priority` ports, under the cases that the port has.

/// With the `kio` and `slab` that moq-net has.
#[path = "real.rs"]
pub mod real;
/// With our stand-ins for those two, so that what they cost is told from what the translation costs.
#[path = "stand_ins.rs"]
pub mod stand_ins;
