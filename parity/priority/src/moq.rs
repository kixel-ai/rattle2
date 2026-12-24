//! The script on moq-net's file, which names `kio` and `track` as its own crate does.

#[path = "cases.rs"]
pub mod cases;
#[path = "../../../.tmp/priority/priority.rs"]
#[allow(clippy::all, dead_code, unfulfilled_lint_expectations)]
mod priority;

use super::track;
use ::kio;
