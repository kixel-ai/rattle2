//! What `rattle/moq_route/src/moved.rt` calls, by the names that its `moq.rt` has for the port.
#![allow(unreachable_pub, reason = "the port has the same names in public")]

use std::collections::BTreeSet;

use crate::auth::Delta;
use crate::route::Error;
use crate::stats::RouteClose;
use crate::{Prefix, Prefixes};

pub use crate::Path;
pub(crate) use crate::route::Moved;

/// How a session closed by the error of this number counts.
pub fn close(error: u8) -> u8 {
    let error = match error {
        0 => Error::ZeroCost,
        1 => Error::UnknownNeighbor,
        2 => Error::Nested,
        3 => Error::UnknownPrefix,
        4 => Error::Duplicate,
        5 => Error::Partial,
        6 => Error::Unasked,
        7 => Error::Unrouted,
        8 => Error::Malformed,
        _ => Error::Role,
    };
    match crate::route::close(error) {
        RouteClose::Malformed => 1,
        RouteClose::Role => 2,
        RouteClose::Unasked => 3,
        RouteClose::Other => 4,
        // No error of the rule closes a session so, and the port has neither.
        RouteClose::Stalled | RouteClose::Overrun => 0,
    }
}

fn reduced(paths: &BTreeSet<Path>) -> BTreeSet<Prefix> {
    let prefixes: Prefixes = (paths.iter())
        .filter_map(|it| it.as_str().parse().ok())
        .collect();
    prefixes.iter().cloned().collect()
}

pub(crate) fn scopes(root: &Path, before: &BTreeSet<Path>, after: &BTreeSet<Path>) -> Vec<Moved> {
    let (before, after) = (reduced(before), reduced(after));
    let delta = Delta {
        gone: before.difference(&after).cloned().collect(),
        came: after.difference(&before).cloned().collect(),
    };
    Moved::scopes(root, &delta)
}
