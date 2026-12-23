"""Bugs for `rattle/bugs.py` to plant below `moq_route`."""

# How many of the recorded scripts the interpreter runs, or it runs out of steps.
CASES = {"mesh": 120, "hub": 40, "drain": 6}

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal, or
# the file whose proof of it fails), and whose recorded inputs show it, if any do.
BUGS = {
    "kixel_route": [
        # Offers a relay a route that it is on already: a loop.
        ("offer.rt", "if names(&self.path, to.relay) || (self.marked && upstream) {", "if self.marked && upstream {",
         "offer-impl-Offer-onward", "returns", "mesh"),
        # Uses a route through the newest session that is known closed. The map of closed hops still refuses it as a rule.
        ("offer.rt", "if at <= *highest {", "if at < *highest {", "offer-impl-Here-is_closed", "hops-preserved", None),
        # Takes a route at the longest path.
        ("offer.rt", "if offer.path.len() >= MAX_HOPS || self", "if offer.path.len() > MAX_HOPS || self",
         "offer-impl-Here-arrive", "returns", None),
        # Sends the route to its marked identity over another marked link.
        ("offer.rt", "if origin.marked && upstream {", "if origin.marked && !upstream {", "offer-impl-Offer-own", "returns", "mesh"),
        # Uses the first route it heard among equals, and not the one in use.
        ("offer.rt", "current != Some(best.via)", "current == Some(best.via)", "offer-order", "proofs/Rule.antt", "mesh"),
        # Takes back a claim that it gave to another routing domain: a loop.
        ("claim.rt", "if *relay == me || has(&seen, *relay) {", "if has(&seen, *relay) {", "claim-takes", "relays-preserved", "mesh"),
        # Lets a claim's cost pass what a message can carry.
        ("claim.rt", "if sum <= MAX_COST { sum } else { MAX_COST }", "sum", "claim-added", "returns", "mesh"),
        # Finds a path below itself.
        ("prefix.rt", "if floor.is_empty() { Bound::Excluded(floor) } else { Bound::Included(floor) }", "Bound::Included(floor)",
         "prefix-start", "returns", "tree"),
        # Stops one entry early.
        ("prefix.rt", "        found.push((path, value));\n    }\n    found\n}\n\n/// Whether `map`",
         "        if found.len() < 3 {\n            found.push((path, value));\n        }\n    }\n    found\n}\n\n/// Whether `map`",
         "prefix-below", "proofs/Prefix.antt", "tree"),
    ],
    "kixel_relay": [
        # Takes a route that names this relay from a neighbour that is wrong or hostile.
        ("routes.rt", "if !offer.is_built(self.me.relay, origin, sender) {", "if offer.path.is_empty() {",
         "routes-impl-Router-route", "hear-requires", "mesh"),
        # Looks forever for a route that never settles.
        ("claims.rt", "for _ in 0..turns {\n            if pending.is_empty() {", "while turns > 0 {\n            if pending.is_empty() {",
         "claims-impl-Router-restate", "loop-turns-smaller", None),
    ],
    "kixel_node": [
        # Counts how far a session is behind until the count overflows.
        ("outbox.rt", "self.weight.saturating_add(weight(&queued.msg))", "self.weight + weight(&queued.msg)",
         "outbox-impl-Outbox-push", "overflow_add-weight", None),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Never names the session that closed.
    ("kixel_relay", "sessions.rt", "if !has_older {", "if has_older {", "mesh"),
    # Forgets the routes heard on a session that closed only once another route changes.
    ("kixel_relay", "sessions.rt", "        self.reselect_all(touched);\n        self.refresh();\n    }\n\n    /// `peer` sent GOAWAY",
     "        self.refresh();\n    }\n\n    /// `peer` sent GOAWAY", "mesh"),
    # Forgets that it is leaving a neighbour, so the routes through it keep their rank.
    ("kixel_relay", "sessions.rt", "state.leaving = true;", "state.leaving = false;", "mesh"),
    # Leaves a neighbour without telling it, so the neighbour's readers stay.
    ("kixel_relay", "routes.rt", "if to.leaving {", "if false {", "mesh"),
    # Names a neighbour as draining to every relay when only the session to it is left.
    ("kixel_node", "node.rt", "self.router.leave(key);", "self.router.goaway(key);", "hub"),
    # Leaves a session without demoting it.
    ("kixel_node", "goaway.rt", "self.leaving || self.sent.is_some()", "self.sent.is_some()", "drain"),
    # Sends coalesced claims as of no revision, so the peer drops them for the ones it has.
    ("kixel_node", "outbox.rt", "let floor = origin.floor.take().unwrap_or(0);", "let floor = 0;", "hub"),
    # Coalesces what a session that is hardly behind has yet to read.
    ("kixel_node", "outbox.rt", "pub const RAW: usize = 64;", "pub const RAW: usize = 0;", "hub"),
    # Sends another relay a GOAWAY when only the session to it is left.
    ("moq_net", "goaway.rt", "if relay {", "if !relay {", "moved"),
    # Accepts a second GOAWAY.
    ("kixel_node", "goaway.rt", "return Err(Error::Duplicate);", "self.sent = None;", "drain"),
]
