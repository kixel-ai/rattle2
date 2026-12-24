//! The scripts that `rattle/moq_route` runs on its port, here on kixel-net's own code. `../patch.sh` makes this a module of
//! it, and puts the scripts in `.tmp/net/scripts`, without what Rust doesn't know.

#[path = "../../../.tmp/net/scripts/drain.rs"]
pub mod drain;
#[path = "../../../.tmp/net/scripts/hub.rs"]
pub mod hub;
#[path = "../../../.tmp/net/scripts/mesh.rs"]
pub mod mesh;
#[path = "../../../.tmp/net/scripts/tree.rs"]
pub mod tree;
