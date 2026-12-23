//! The scripts that `rattle/moq_route` runs on its port, here on kixel-net's own code. `../fetch.sh` makes this a module of
//! it, and puts the scripts in `.tmp/wire/scripts`, without what Rust doesn't know.

#[path = "../../../.tmp/wire/scripts/drain.rs"]
pub mod drain;
#[path = "../../../.tmp/wire/scripts/hub.rs"]
pub mod hub;
#[path = "../../../.tmp/wire/scripts/mesh.rs"]
pub mod mesh;
#[path = "../../../.tmp/wire/scripts/tree.rs"]
pub mod tree;
