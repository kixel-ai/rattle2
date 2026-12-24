//! The scripts that `rattle/moq_wire` and `rattle/moq_model`, and `moved` of `rattle/moq_route`, run on their ports, here on
//! moq-net's own code. `../patch.sh` makes this a module of it.

pub use crate::facade::{ahead, asked, cached, datagrams, deflated, heads, inflated, late, moves, wanted};

#[path = "../../../rattle/moq_wire/src/adverts.rt"]
pub mod adverts;
#[path = "again.rs"]
pub mod again;
#[path = "../../../rattle/moq_wire/src/clock.rt"]
pub mod clock;
#[path = "../../../rattle/moq_wire/src/codes.rt"]
pub mod codes;
#[path = "../../../rattle/moq_wire/src/ledger.rt"]
pub mod ledger;
#[path = "../../../.tmp/wire/scripts/moved.rs"]
pub mod moved;
#[path = "../../../rattle/moq_wire/src/objects.rt"]
pub mod objects;
#[path = "../../../rattle/moq_wire/src/options.rt"]
pub mod options;
#[path = "../../../rattle/moq_model/src/pacing.rt"]
pub mod pacing;
#[path = "../../../rattle/moq_wire/src/paths.rt"]
pub mod paths;
#[path = "../../../rattle/moq_wire/src/ranges.rt"]
pub mod ranges;
#[path = "../../../rattle/moq_model/src/reader.rt"]
pub mod reader;
#[path = "../../../rattle/moq_wire/src/requests.rt"]
pub mod requests;
#[path = "../../../rattle/moq_wire/src/sessions.rt"]
pub mod sessions;
#[path = "../../../rattle/moq_model/src/tables.rt"]
pub mod tables;
#[path = "../../../rattle/moq_wire/src/times.rt"]
pub mod times;
#[path = "../../../rattle/moq_model/src/waking.rt"]
pub mod waking;
