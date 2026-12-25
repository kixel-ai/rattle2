//! Runs several sans-IO endpoints together, over a network, clocks, memory and processes that fail. One adapter, a [`Node`], is
//! enough for both engines, which take the same steps of the same [`World`] and check the same rules:
//!
//! - **Every schedule of a few steps**, with [`klaw`](https://docs.rs/klaw): [`World`] is a `klaw::Machine` if its nodes can be
//!   cloned, compared and hashed. [`Replayed`] makes such a node of one that can't, as what `mir2rs` writes can't.
//! - **Random schedules of many steps**, with [`Seeded`]. It makes the trace of a failure short, for a test to [`replay`].
//!
//! All of this tests, and proves nothing beyond its bounds: `klaw` visits every state of the world that it is given, with that
//! many streams, bytes and faults, and a seed is one schedule.
//!
//! What a world assumes:
//!
//! - An endpoint only acts when it is called, and is told each time. Time stands still during a call.
//! - Unless a fault says otherwise, the network and the applications are faster than any timer: one only fires once nothing is on
//!   its way and nobody has something to do. [`Faults::early`] is how often one fires before.
//! - What is on its way arrives in the end, if it isn't lost. With [`Budget::Unlimited`] losses, whatever is sent again and again
//!   arrives again and again.
//! - A link that is cut heals, memory comes back, and a killed process has a successor, all at some time.

mod alloc;
mod clock;
mod fabric;
mod faults;
mod lane;
#[cfg(target_pointer_width = "64")]
mod model;
mod node;
mod process;
mod random;
mod replayed;
mod seeded;
mod world;

pub use alloc::{FaultAlloc, held, starved};
pub use clock::RelativeClock;
pub use fabric::{Order, PacketFabric};
pub use faults::{Budget, Faults};
pub use lane::Lane;
#[cfg(target_pointer_width = "64")]
pub use model::{Class, check_keys};
pub use node::{Env, Input, Node, Packet, Refused, Sent};
pub use process::{CrashRestart, Life};
pub use random::Random;
pub use replayed::{Recipe, Replayed, Told};
pub use seeded::{Failure, Schedule, Seeded, replay};
pub use world::{Event, World};
